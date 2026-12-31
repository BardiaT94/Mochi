# Mochi

Mochi is a file manager for Linux, Windows and macOS. It has soft Catppuccin colours,
rounded shapes, two folders side by side when you want them, and a terminal under your
files that follows you from folder to folder.

![Two folders side by side in Mochi, each with its own preview](assets/screenshots/split.png)

## What it does

- **Search that looks everywhere.** Type in the search bar and Mochi searches the folder
  and everything below it. One switch makes it read inside files too, including PDF,
  Word, PowerPoint, Excel, OpenDocument and EPUB.
- **Split panels and tabs.** Open two folders next to each other and drag between them.
- **Previews.** Pictures, text, code, Markdown, PDF, fonts and more, beside the list.
- **A terminal in the window.** It opens under your files and goes to the folder you are in.
- **Git.** See the branch, the history and the changed files. Commit, pull and push from
  the branch menu.
- **Folders you can recognise.** Give a folder its own colour and symbol.
- **Persian and Arabic.** Names read right to left with their letters joined, in the list
  and in the terminal.
- **Your colours.** Fifteen themes that really differ, ten dark and five light, Catppuccin first, and 14 accents that go with every one of them.
- **Undo.** Copies and moves run in the background, and you can take them back.

![Photos as thumbnails in Mochi, with a preview](assets/screenshots/photos.png)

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

Mochi looks for a new version once a day and offers it in the ⋮ menu. The Microsoft Store
updates its own copy, and a Linux package can also be updated by your package manager.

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

Found a bug or have an idea? [Open an issue](https://github.com/BardiaT94/Mochi/issues).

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

GPL-3.0-or-later, see [LICENSE](LICENSE). The colours are
[Catppuccin](https://catppuccin.com)'s. The icons are the
[Solar](https://github.com/saoudi-h/solar-icons) set by 480 Design, under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Bundled fonts and Rust crates
keep their own licenses: [assets/THIRD-PARTY-NOTICES.txt](assets/THIRD-PARTY-NOTICES.txt).
