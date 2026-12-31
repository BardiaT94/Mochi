# Mochi on macOS

Mochi builds for macOS from the same code as Linux and Windows. The port was written on
Linux on 2026-12-10 and checked there with `cargo check` for both Mac processors. The same
day GitHub's Mac (macos-15-intel) built the Universal app, linked it for both processors,
signed it and ran `mochi --version`. Nobody has used its window yet: the "Still to check
on a Mac" list below is where that starts.

## How it is built

| What | Command |
| :--- | :--- |
| Check from Linux (no linker needed) | `cargo check --target aarch64-apple-darwin` and `--target x86_64-apple-darwin` |
| On a Mac, for this Mac only | `MAC_ARCH=native sh tools/mac-app.sh` |
| On a Mac, Universal (Apple silicon and Intel) | `sh tools/mac-app.sh` |
| On GitHub | `.github/workflows/release.yml`, job `macos` (a tag, or "Run workflow" for a test build) |

`tools/mac-app.sh` needs Rust (rustup) and Xcode's command line tools
(`xcode-select --install`). It leaves `dist-mac/`:

```text
Mochi.app                      the app: Contents/MacOS/mochi, Info.plist, Resources/mochi.icns
Mochi-macos.zip (+ .sha256)    the app zipped, which the in-app updater downloads
Mochi.dmg (+ .sha256)          the app and a link to Applications, to install by hand
```

`packaging/macos/Info.plist` is the app's description (`@VERSION@` becomes MOCHI_VERSION).
`assets/mochi.icns` is made from `assets/mochi.svg` by `tools/mac-icns.py` (rsvg-convert
and magick, on Linux).

The app is signed ad hoc (`codesign --sign -`), which Apple silicon needs to run it at
all. It is not notarized (that needs a paid Apple developer account), so the first start
of a downloaded copy is refused once: open it, then System Settings > Privacy & Security >
"Open Anyway". A copy built on the Mac itself is not refused.

### CI

`ci.yml`, job `macos` (macos-15-intel; GitHub's Apple silicon Macs often take no job for
lack of capacity): builds, checks the Apple silicon build, runs the
unit tests (many check Linux tools and paths, so their result is only reported), starts
the app for 15 seconds and takes a screenshot. `mac-tests.txt`, `mac-run.txt` and
`mac-window.png` are kept as the run's artifact `macos-check`.

## How the port is organised

- `src/mac/` has macOS versions of modules that are Linux-only as a whole, chosen in
  `main.rs` with `#[cfg_attr(target_os = "macos", path = "mac/…")]`:
  - `wlclip.rs`: the clipboard (`MacClip`, NSPasteboard through objc2). Copied files go on
    it as file URLs, one item each, as Finder puts them; text as public.utf8-plain-text;
    pictures are read as PNG, JPEG, GIF or TIFF. A cut is marked with Mochi's own type,
    which only Mochi reads.
  - `watch.rs`: live folder updates through kqueue (`EVFILT_VNODE` on each shown folder).
  - `tail.rs`: following a growing file by looking at it 4 times a second.
- `src/compat.rs`:
  - `lx`: the Linux calls macOS lacks (`copy_file_range`, `sync_file_range`,
    `posix_fadvise`, `syncfs`, `getrandom`, `pipe2`), with stand-ins that do the same job
    or report that they can't, so the caller takes its plain way.
  - `xattr`: extended attributes with Linux's arguments (folder looks, tags, origins).
  - `mount_table()`: the mounted file systems in /proc/self/mounts' format, from
    `getmntinfo`.
  - `mac::font_file`: a font by family name, read from the fonts' own name tables in
    ~/Library/Fonts, /Library/Fonts and /System/Library/Fonts.
  - `mac::fill_path`: PATH as a shell has it (Homebrew, /etc/paths.d) for an app started
    from Finder.
  - `sys::major`/`minor` take a u64 on every Unix.
- Elsewhere `#[cfg(target_os = "macos")]` or `cfg!(target_os = "macos")` sits where macOS
  differs; `#[cfg(target_os = "linux")]` marks what is Linux's only.
- `Cargo.toml`: `objc2`, `objc2-foundation` and `objc2-app-kit` for macOS (the versions
  winit's dependencies already bring). glutin draws through CGL there with no feature.

## What works on macOS (by design; see the list to check)

| Feature | macOS behaviour |
| :--- | :--- |
| Window | The system's frame: traffic-light buttons at the top left, set in the middle of Mochi's 48-point top bar (`src/mac/lights.rs`, asked with each picture as the system puts them back); Mochi leaves `ui::MAC_LIGHTS`, 86 points, free there and has its menu button (≡) at the right end instead (`ui::system_buttons`; try the layout on Linux with a testkit build and `MAIA_AS_MAC=1`), see-through title bar with Mochi's own drawn under it, the system's resizing and shadow. No window buttons of Mochi's own |
| Drawing | OpenGL 4.1 core through CGL (glutin picks it) |
| Fonts | Exo 2 and Hurmit Nerd Font Mono built in, as on Windows; Persian in Digi Hamishe when installed, else the built-in Vazirmatn; the terminal in Vazuntu Mono (installed or built in); Apple Symbols, PingFang and the system's script fonts behind them |
| Text size | 14 points by default, as on Windows |
| Keys | Cmd is the main modifier (egui's `command`): every Ctrl shortcut works with Cmd. Cmd-click adds to a selection. Dropping files with Option copies them, with Option+Shift links them |
| Terminal pane | zsh (the user's shell) as a login shell, `LANG=en_US.UTF-8` when the app has no locale. Cmd+C copies the selection, Cmd+V pastes, Ctrl+C and Ctrl+V go to the shell (Claude Code reads a picture on Ctrl+V). Option composes letters and sends no Escape. Persian right to left as on Linux (Claude Code's Mac build orders nothing itself). The shell's folder comes from `proc_pidinfo`. macOS asks the microphone of Mochi, not of the program in the pane: Info.plist carries `NSMicrophoneUsageDescription`, without which Claude Code's `/voice` is refused silently and Mochi never shows under Privacy & Security → Microphone. The ad-hoc signature changes with every build, so macOS may ask again after an update |
| Opening files | Mochi's own viewers, else `open` (the app macOS has for the type). A `.app` starts (Cmd+double-click opens it as a folder). "Open with" lists every app in the Applications folders under "Other application…" |
| Terminal outside Mochi | "Open in Terminal" opens Terminal (or the app named in `$TERMINAL`); "run in terminal" goes through AppleScript |
| Sidebar | Home, Desktop, Downloads, Documents, Music, Pictures, Movies, Applications, Trash. Storage: Macintosh HD and the drives under /Volumes (network shares too), with an eject button (`diskutil eject`) |
| Hidden files | Dot files and what Finder hides (`UF_HIDDEN`: ~/Library, /usr, …) |
| Trash | Mochi's own trash in ~/Library/Application Support/mochi/Trash (the freedesktop layout), so Restore and Undo work. Finder's Trash does not show it |
| Thumbnails | Mochi's own decoders, then Quick Look (`qlmanage`) for PDF, video, Office, Pages/Numbers/Keynote, HEIC and raw photos |
| Archives | macOS's tar (bsdtar), or Homebrew's bsdtar when installed; gzip and bzip2 for lone compressed files |
| Install Font | Copies into ~/Library/Fonts |
| Wallpaper | System Events, every desktop (asks once to control it) |
| Updates | From BardiaT94/Mochi's releases: `Mochi-macos.zip`, checked against its SHA-256 (`shasum`), unpacked with `ditto` and put in place of the running Mochi.app; "Restart to use" opens it again |
| Quit | Cmd+Q in the app menu saves the session as closing the window does (`Runner::exiting`) |
| Settings | ~/Library/Application Support/mochi |

## Switched off on macOS

The Drives view's mount and format (udisks), Network places through GVFS, admin actions
(polkit), the Linux Open/Save dialog (portal), "Default file manager", "Install" (an app is
installed by dragging it to Applications), dragging files out of the window to other
apps, What's using this, and following a file's changes inside a folder (kqueue reports a
folder's entries, not a file's contents).

## Still to check on a Mac

1. The window: traffic lights in the right place, dragging and double-clicking the title
   area, full screen, the sidebar header not under the buttons.
2. Clipboard both ways with Finder: copy files in Mochi and paste in Finder, and the
   reverse (Finder's file URLs may be `file:///.file/id=…` references).
3. Terminal: zsh starts in the panel's folder, Persian text with and without Claude Code,
   Cmd+C/Cmd+V, Ctrl+C, the folder following.
4. Fonts look as on Windows; Digi Hamishe used when installed.
5. Storage shows Macintosh HD and USB drives; eject works.
6. Quick Look thumbnails appear; opening files and `.app`s.
7. Folder watching: a file made in Finder shows up in Mochi at once.
8. The in-app update, from one release to the next.
9. The privacy prompts (Desktop, Documents, Downloads, removable drives) appear once and
   say why.
