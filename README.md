<p align="center">
  <img src="assets/mochi.svg" alt="" width="112">
</p>

<h1 align="center">Mochi</h1>

<p align="center">
  A calm, good-looking file manager for Linux, Windows and macOS.<br>
  It searches inside your documents, previews most kinds of files, and is free.
</p>

<p align="center">
  <b>Install it on <a href="#windows-10-or-11">Windows</a>, <a href="#linux-x86_64">Linux</a> or <a href="#macos-11-or-newer">macOS</a></b>
  &nbsp;|&nbsp; <a href="https://github.com/BardiaT94/Mochi/releases/latest">All downloads</a>
</p>

<picture>
  <source media="(prefers-color-scheme: light)" srcset="assets/screenshots/photos-light.webp">
  <img src="assets/screenshots/photos-dark.webp" alt="A folder of mountain pictures in Mochi, with the chosen one shown large beside them" width="100%">
</picture>

Mochi is a small program written in Rust, not a web page in a window. It has no account, no
advertising and no tracking.

## Find it by what is written in it

<img src="assets/screenshots/search.webp" alt="A search for the words lake house, with the files that hold them listed by folder and the sentence shown beside each name" width="100%">

Type in the search bar and Mochi looks through the folder and everything below it. One
switch makes it read inside the files too: PDF, Word, PowerPoint, Excel, OpenDocument, EPUB
and plain text. Each find shows the sentence around your words.

## See it without opening it

<img src="assets/screenshots/document.webp" alt="A Word document shown beside the list of files, with its headings, a list and a table" width="100%">

The preview beside the list shows pictures, documents, Markdown, code, tables, fonts and
more. Word, Excel and PowerPoint files show their text and tables even on a computer
without an office program.

## A terminal that follows you

<img src="assets/screenshots/terminal.webp" alt="The source files of a small project with a code preview, and a terminal below them in the same folder" width="100%">

It opens under your files and goes to the folder you are in. For git there is the branch,
the history and the changed files, and you can commit, pull and push from the branch menu.

## Fifteen themes that really differ

<img src="assets/screenshots/themes.webp" alt="The same window in fifteen themes, ten dark and five light" width="100%">

Ten are dark and five are light. Each has its own accent, and fourteen more go with any of
them. Mochi can follow your system between light and dark.

## And also

- Two or more folders side by side, and tabs. Drag files from one to the other.
- Undo for copies, moves, renames and deletes, also after a restart. A file you have worked
  on since stays where it is.
- Folders with a color and a symbol of their own, bookmarks and tags.
- Persian and Arabic names that read right to left with their letters joined, in the list
  and in the terminal.
- Archives you can open like folders, batch renaming, duplicate search, and a map of what
  fills your disk.

## Install

Every file below is on the [latest release](https://github.com/BardiaT94/Mochi/releases/latest).

### Windows 10 or 11

Get [Mochi File Manager](https://apps.microsoft.com/detail/9NV0600NZ14X) from the
Microsoft Store, which also keeps it up to date.

Or run `MochiSetup.exe`. It installs for your user only and needs no admin rights. It is
not code-signed yet, so Windows may warn you the first time: choose **More info**, then
**Run anyway**. `mochi-windows.zip` is the same program without an installer.

### Linux (x86_64)

On Debian, Ubuntu, Mint, Fedora or Arch, this adds
[Mochi's package repository](https://github.com/BardiaT94/mochi-packages) and installs it:

```sh
curl -fsSL https://bardiat94.github.io/mochi-packages/install.sh | sh
```

From then on Mochi is a normal package (`mochi`) that `apt`, `dnf` or `pacman` keeps up to
date. To add the repository yourself, see
[the steps by hand](https://github.com/BardiaT94/mochi-packages#by-hand).

On any other distribution, download `mochi-linux-x86_64`, then:

```sh
chmod +x mochi-linux-x86_64 && ./mochi-linux-x86_64 --install
```

Mochi needs glibc 2.35 or newer (Ubuntu 22.04, Debian 12) and OpenGL. Some previews and
archive types use programs you may already have, such as `ffmpeg`, `poppler`, `7z` and
`git`. Without them the rest of Mochi works as usual.

### macOS 11 or newer

With [Homebrew](https://brew.sh):

```sh
brew install --cask bardiat94/mochi/mochi-file-manager
```

Or open `Mochi.dmg` and drag Mochi to Applications. It runs on Apple silicon and Intel.

Mochi is not notarized by Apple, so macOS stops it the first time: open it once, then go to
**System Settings > Privacy & Security** and click **Open Anyway**.

## Updates

Mochi looks for a new version once a day and offers it in the ⋮ menu. To look right away, open
**Options > Startup & system > Check for updates**. The Microsoft Store updates its own copy,
and a Linux package can also be updated by your package manager.

## Privacy

Mochi sends no data about you or your files. It uses the network only:

- once a day, to ask api.github.com whether there is a newer version (set
  `auto_update_check` to `false` in the settings file to stop this);
- when you ask it to, for example to connect to a server or open a web link.

## Build it yourself

You need Rust 1.88 or newer.

```sh
git clone https://github.com/BardiaT94/Mochi.git
cd Mochi
cargo build --release
./target/release/maia --install
```

The Rust package is still called `maia`, so the built file has that name; `--install`
installs it as `mochi`. [WINDOWS.md](WINDOWS.md) and [MACOS.md](MACOS.md) cover the other
two systems.

Found a bug or have an idea? Please [open an issue](https://github.com/BardiaT94/Mochi/issues).

## Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io),
certificate by [SignPath Foundation](https://signpath.org).

- Committers and reviewers: [BardiaT94](https://github.com/BardiaT94)
- Approvers: [BardiaT94](https://github.com/BardiaT94)

Only builds made by this repository's GitHub Actions workflow from a tagged release are
signed.

## Credits and license

Mochi began as a fork of [Maia](https://github.com/yappologistic/Maia) by yappologistic,
and Maia's code is still at its core. The interface, the search, and the Windows and macOS
versions are Mochi's own.

GPL-3.0-or-later, see [LICENSE](LICENSE). The default colors are
[Catppuccin](https://catppuccin.com)'s. The icons are the
[Solar](https://github.com/saoudi-h/solar-icons) set by 480 Design, under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Bundled fonts and Rust crates
keep their own licenses: [assets/THIRD-PARTY-NOTICES.txt](assets/THIRD-PARTY-NOTICES.txt).
