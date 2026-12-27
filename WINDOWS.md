# Mochi on Windows

Mochi builds for Windows from the same code as Linux (the Windows port lived in a separate
copy, MochiWin, until 2026-12). Linux builds are unchanged by it. This note says how the
Windows build is organised, what works on Windows and what is still switched off.

## How it is built

| Target | Command |
| :--- | :--- |
| Linux | `cargo build` |
| Windows check (no linker needed) | `cargo check --target x86_64-pc-windows-gnu` |
| Windows `.exe` (needs `mingw-w64-gcc`, `7z`) | `MESA_7Z=<path> tools/win-build.sh` |
| Installer as well | add `makensis` (AUR `nsis`), or `NSIS_DIR=<unzipped NSIS>` to run its `makensis.exe` under Wine |

The script leaves `dist-win/`. The Rust package is still named `maia`, as in Mochi, so Cargo
writes `maia.exe`; the script renames the copy to `mochi.exe`.

```text
MochiSetup.exe                 the installer (only when makensis was found)
dist-win/
  mochi.exe                    the app, with its icon and version (build.rs, windres)
  FONTS-LICENSE.txt            the OFL notice for the built-in fonts
mochi-software-gl.zip          Mesa's software OpenGL (llvmpipe), a download of its own
```

`MESA_7Z` is `mesa3d-<version>-release-mingw.7z` from
[mesa-dist-win](https://github.com/pal1000/mesa-dist-win/releases). The MSVC package has no
OpenGL driver. `tools/mesa-zip.sh` makes the zip from it, and its SHA-256 is built into the app
(`MOCHI_MESA_SHA256`). Without `MESA_7Z` the app never offers the download.

### Installer

`packaging/windows/mochi.nsi` makes `MochiSetup.exe` from `dist-win/`:

- Installs for the current user only, to `%LOCALAPPDATA%\Programs\Mochi`. No admin rights.
- Start menu shortcut; a desktop shortcut that can be unticked.
- Listed in Settings > Apps, with an uninstaller. Uninstalling removes only Mochi's own files
  and keeps the settings in `%APPDATA%\mochi`.
- Asks to close a running Mochi before it copies files.
- Offers to start Mochi at the end.

It is not code-signed, so SmartScreen warns on first run ("More info", then "Run anyway").

A quiet install (`/S`) is how Mochi updates itself: it waits up to 30 seconds for the running
Mochi to close instead of asking, keeps the desktop shortcut only if it is still there, and with
`/RUN` starts Mochi again at the end.

### Releases and updates

`overlay/mochi.sh release X.Y.Z "notes"` (in FileManager/) writes `MOCHI_VERSION` (one
number for every system; `build.rs` puts it in the exe), builds and publishes Linux, pushes
the tag vX.Y.Z and makes the release. GitHub Actions (`.github/workflows/release.yml`) builds on Ubuntu with
mingw and Ubuntu's NSIS, downloads Mesa, signs `mochi.exe` and then `MochiSetup.exe` through
SignPath (only once the repository variable `SIGNPATH_ORGANIZATION_ID` and secret
`SIGNPATH_API_TOKEN` exist; SignPath project `MochiWin`, policy `release-signing`, artifact
configurations `exe` and `installer`), and adds `MochiSetup.exe`, its `.sha256` and
`mochi-windows.zip` and `mochi-software-gl.zip` to that release. The script waits for that run, then sends the version to
winget (`tools/winget.sh`: a pull request on microsoft/winget-pkgs from BardiaT94's fork).
Started by hand (Actions, "Run workflow"), the workflow only builds and keeps the files as
artifacts. `tools/win-build.sh` still builds locally (`MESA_7Z`, `NSIS_DIR` in
`FileManager/wintools/`).

The app checks those releases once a day (as on Linux). When there is a newer one, the ⋮
button gets a dot and the ⋮ menu offers "Update to Mochi X.Y.Z". That downloads
`MochiSetup.exe` to `%LOCALAPPDATA%\maia\updates` (Maia's cache folder name), checks its SHA-256 with
`certutil`, and "Restart to use" runs it with `/S /RUN` and closes Mochi. A copy unzipped
from `mochi-windows.zip` is updated the same way, which installs it in the usual place.

### Microsoft Store

The Store copy is "Mochi File Manager" (Store ID 9NV0600NZ14X, publisher BardiaT94; the
name "Mochi" was taken). It is an MSIX package, which the Store signs for free, so it
installs without SmartScreen's warning; `MochiSetup.exe` on GitHub stays unsigned.

- `packaging/windows/msix/AppxManifest.xml`: the package. Its identity
  (`BardiaT94.MochiFileManager`, `CN=CEDD2F8C-0FF0-40FC-AB95-BBB2945ED936`) is the one
  Partner Center gave the reserved name; the version is MOCHI_VERSION with a `.0`.
- The program is built with the `store` feature (`mochi::STORE`): no own updater (the
  Store updates it), and no "Default file manager" or font install, which the package's
  sandbox would keep to itself (its registry and AppData writes are private).
- `release.yml`: the `release` job lays out the package folder (artifact `msix-folder`,
  with the software-OpenGL fallback and tile images from `assets/mochi.svg`); the `msix`
  job packs it with the Windows SDK's MakeAppx into `Mochi-store.msix` (artifact
  `Mochi-store-msix`). Each version is uploaded to Partner Center by hand as a new
  submission.

### Software OpenGL fallback

Mochi needs OpenGL 3. A PC without a GPU driver (a VM, Remote Desktop) only has OpenGL 1.1.
Mesa draws on the CPU instead, but it is 78 MB that few PCs need, so it is a separate download
(`src/win/softgl.rs`). When OpenGL fails, Mochi:

1. uses Mesa if it is there already: in `software-gl\` beside `mochi.exe`, or in
   `%LOCALAPPDATA%\maia\software-gl`, where a download is kept;
2. else takes `mochi-software-gl.zip` from beside `mochi.exe` or the Downloads folder, for a PC
   without a connection;
3. else asks, and downloads that zip from its own version's release with `curl`, in a console
   window that shows the progress. If that fails, it offers the download in the browser.

A zip is used only when its SHA-256 is the one built into the app. Mochi then copies itself
beside Mesa, starts that copy with the same arguments and exits. The copy is needed because
Windows loads `opengl32.dll` from the program's folder first, and a running process can't switch
to a different one; it is renewed after an update. If it also fails, a message box says why.

The Store's package still carries `software-gl\`: its files are all signed by the Store, and a
copy of `mochi.exe` outside the package would no longer be the Store's app.

To try the download before there is a release, build with `MOCHI_MESA_URL` set to another https
address of a zip with the two DLLs, and `MOCHI_MESA_SHA256` to its checksum.

### Testing under Wine

- Wine's own OpenGL with an NVIDIA GPU fails, so the fallback starts. To let Wine use the
  bundled Mesa, set `WINEDLLOVERRIDES="opengl32=n,b"`.
- In a normal Wine window on Niri the frame stays blank. Inside a Wine virtual desktop
  (`wine explorer /desktop=test,1280x800 mochi.exe`) Mochi draws fully.
- A new Wine prefix links its Desktop, Documents and so on to the real home folders, and
  winemenubuilder adds Linux menu entries for shortcuts. Before running an installer in a test
  prefix, replace those links in `drive_c/users/<user>/` with empty folders and set
  `WINEDLLOVERRIDES="winemenubuilder.exe=d"`.
- Wine has no PowerShell. For the terminal pane, unzip PowerShell 7's `win-x64` zip into the
  prefix (for example `C:\pwsh`) and start with `WINEPATH='C:\pwsh'`.

## How the port is organised

- `src/compat.rs` has the Unix calls the code uses (`fs`, `ffi`, `process`, `net`, `sys`,
  `time`). On Linux it re-exports the standard library and libc, so nothing changes there. On
  Windows it has stand-ins, plus a `win` section with real Windows calls.
- `src/win/` has Windows versions of modules that are Linux-only as a whole: folder watching,
  following a growing file, and the shared clipboard types.
- Everything else uses `#[cfg(unix)]` or `#[cfg(windows)]` right where the code differs.
- `Cargo.toml` puts the Wayland, X11 and EGL/GLX dependencies under Linux only. Windows gets
  WGL for OpenGL and `windows-sys` for system calls.

## Stage 1: what works on Windows

| Feature | Windows behaviour |
| :--- | :--- |
| Window, drawing, fonts | winit + OpenGL (WGL); Exo 2 and Hurmit Nerd Font Mono built in (a font chosen in Settings still wins); Persian in Digi Hamishe when installed, else the built-in Vazirmatn |
| Text size | Default 14 pt (Linux: 12), times Settings > Accessibility > Text size. Settings saved at the old 12 move to it once |
| Browse folders | Yes; Storage lists each drive letter, named as Explorer does ("Local Disk (C:)") |
| Search in subfolders, Expand | Yes; folders are told apart by volume serial and file index (`fsx::file_id`), as Unix uses device and inode |
| Bookmarks | Maia's Bookmarks section in the sidebar (pinned folders), as on Linux |
| Terminal pane | ConPTY with PowerShell 7 (`pwsh.exe`) when on PATH, else Windows PowerShell |
| Copy, move, rename | Yes, through a buffered copy; "rename only if free" uses `MoveFileExW` |
| Delete | Moves to Mochi's own trash folder, not the Recycle Bin yet |
| Free space | `GetDiskFreeSpaceExW` |
| Network drives | Detected (mapped letters and `\\server\share`) |
| Open a file | The default app for its type (`ShellExecuteW`) |
| Archives (browse inside, extract, compress, change) | Mochi is its own bsdtar: the archive code runs `mochi.exe --bsdtar ...` (`src/win/ziptool.rs`). Zip is read and written there (the `zip` crate; AES and ZipCrypto passwords; new ones locked with AES-256), with every name intact. Other kinds go to the `tar.exe` Windows 10 and 11 ship, which loses names outside the system's code page. `--bsdcat` opens a lone `.gz`. Progress comes from the helper's read bytes (`GetProcessIoCounters`) |
| Open with | The apps Windows has for the file's type (`SHAssocEnumHandlers`, `src/win/assoc.rs`), the default first; "Show all applications" lists every registered one; opening goes through the shell (`IAssocHandler::Invoke`), so Store apps work. "More apps…" opens Windows' own Open with window, the only way Windows allows to set a default |
| Open a terminal here | Windows Terminal, else PowerShell |
| Dates | Local time through the C runtime, English day and month names |
| Stop a running tool | `TerminateProcess` |
| Folder looks (colour and symbol) | Kept in the folder's NTFS stream `Folder:mochi.look`; drives without streams (FAT, exFAT) say they can't keep one. Plain folders are drawn in the same art, in its blue |
| Clipboard | The Windows clipboard (`WinClip` in `src/win/wlclip.rs`): copied or cut files as Explorer puts them (CF_HDROP and "Preferred DropEffect"), so browsers, Telegram and Explorer paste them; text as CF_UNICODETEXT; pasting a picture (PNG, JFIF, GIF or a bitmap) or text makes a file |
| Drag out | Past the window's edge, files go on as the shell's own drag (`SHCreateDataObject` + `SHDoDragDrop`), with Explorer's picture; the target picks copy, move or link |
| Default file manager | Options > System > Default file manager (or `mochi.exe --set-default` / `--unset-default`). Per-user keys in `src/win/shellfolder.rs`: a `mochi` verb made the default of `HKCU\Software\Classes\Directory\shell` and `Drive\shell`, and Win+E (`CLSID\{52205fd8-...}\shell\opennewwindow`, empty `DelegateExecute`). Off deletes them and puts back another program's default verb; the uninstaller turns it off. Still Explorer: "Show in folder" in browsers (`SHOpenFolderAndSelectItems`), apps that run `explorer.exe` or ask for the "open" verb by name, and the Open/Save dialogs (drawn inside each app) |
| Installing fonts | `src/win/fonts.rs`: for this user, as Explorer's Install does (no admin): the file into `%LOCALAPPDATA%\Microsoft\Windows\Fonts`, a value `"<Family Style> (TrueType|OpenType)" = path` under `HKCU\Software\Microsoft\Windows NT\CurrentVersion\Fonts`, `AddFontResourceW` and a `WM_FONTCHANGE` broadcast. WOFF goes in as the TTF/OTF inside it; WOFF2 is refused. Offered by the font preview's Install, the menu's Install Font(s) and by pasting or dropping fonts into either fonts folder (C:\Windows\Fonts itself takes only an admin's copy). No Undo (Windows holds an installed font open) |
| One window | `src/single.rs` on Windows: a named pipe `\\.\pipe\mochi-<domain>-<user>-<session>` (first instance with `FILE_FLAG_FIRST_PIPE_INSTANCE`; the next instance is made before a launch is answered). A launch with folders sends `len + message`, gets `ok`, and calls `AllowSetForegroundWindow(ASFW_ANY)` so the window may come forward; the window un-minimises before Focus. "Show in folder" in browsers (`SHOpenFolderAndSelectItems`) reaches Mochi as the folder alone, so `shellfolder::fresh_file` selects the newest file written there in the last 5 minutes (not hidden, not `.crdownload`/`.part`/`.tmp`). An older download is not selected; the full fix would be registering in `IShellWindows` so the shell calls `IShellView::SelectItem` |
| Updates | From Mochi's GitHub releases (BardiaT94/Mochi), through the installer (see "Releases and updates"). Copies older than 1.0.14 look at BardiaT94/MochiWin, whose last release moves them over |

## Switched off on Windows for now

| Feature | Planned replacement | Stage |
| :--- | :--- | :--- |
| Recycle Bin | Shell file operations | 2 |
| Drives view (mount, eject, format) | Windows drive APIs | 2 |
| Live folder refresh | `ReadDirectoryChangesW` | 2 |
| Admin actions | UAC prompt | 3 |
| One window for many launches | Named pipe | 3 |
| Tags, file origin | NTFS streams | 3 |
| Pause and resume a tool | Suspend and resume the process | 3 |

### How the terminal pane works on Windows

ConPTY can't say which program runs in the foreground or which folder the shell is in, so the
shell tells Mochi. PowerShell starts with `-EncodedCommand` (see `win_shell` in
`terminal.rs`), which wraps the user's own prompt. Each prompt then:

- writes a count and the folder to `%TEMP%\mochi-prompt-<pid>-<n>.txt`
  (`MOCHI_PROMPT_FILE`). A prompt counted since the last Enter means the shell is idle;
- prints OSC 7 (`file://localhost/C:/...`, ended with ESC \), for the tab's name and links.

Following the panel types Ctrl+Home, Ctrl+End (clears the line) and
` Set-Location -LiteralPath '<dir>'`. A PSReadLine history handler keeps those lines out
of the history. Other shells (cmd, Git Bash) are not set up for this.

Tested under Wine 11 with PowerShell 7.4: start, typing, output, idle and folder reports, and
following the panel all work. Wine's console garbles PowerShell's colour codes a little; real
Windows still needs a check.

Things with no Windows equivalent stay off: the desktop portal's Open/Save dialog, the D-Bus
"show in folder" service, Unix owners and modes (shown as read-only or writable only).

> [!WARNING]
> Moving files between drives does not force the copy onto the disk before the original is
> deleted. Windows writes it back on its own schedule, as Explorer does. A power cut right after
> a move could lose the file.
