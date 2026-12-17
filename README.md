# Ardoise Editor

[![CI](https://github.com/ardoise-editor/ardoise/actions/workflows/ci.yml/badge.svg)](https://github.com/ardoise-editor/ardoise/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

A fast, stable, cross-platform text editor for **macOS** and **Linux**. Built in Rust with [iced](https://github.com/iced-rs/iced).

**[Website & Downloads](https://ardoise-editor.github.io/ardoise/)**

---

## Features

- **Syntax highlighting** for 30+ languages (TextMate grammars)
- **Go to definition** — Ctrl+click (Cmd+click on macOS) on a function, variable, class or interface jumps to where it is defined; on the definition itself, it lists where it is used. It only answers when it is sure
- **Back / Forward** navigation (Alt+Left / Alt+Right, mouse buttons) across the places you jumped from, tabs included
- **Language servers, optional** — Preferences › Language servers installs (and removes) the one of a language without administrator rights; the status bar offers it when you open a file. Without one, definitions are found by a careful pattern search
- **Auto-save** — modified files are written to disk a moment after you stop typing (Preferences › Save files automatically)
- **Plugins** — a fresh install is a simple editor; Preferences › Plugins installs (and removes) what you need. The official plugins, each in its own repository of [ardoise-editor](https://github.com/ardoise-editor), are signed:
  - **Git** — changed files, diffs, commit and push, stash, log with its graph, blame in the gutter, change markers, conflicts settled in a three-column merge
  - **Database** — PostgreSQL, MySQL / MariaDB, SQLite and DuckDB: tree of data sources, editable tables in tabs, SQL console with completion, table designer, imports, exports, backups, diagram
  - **API** — HTTP requests and collections
  - **Lint** — the linters of a project, with their fixes
  - **Docker** — containers, images, volumes, networks and registries, Compose projects, Dockerfile and compose files with problems and completion, dev containers
  - **AI** — Claude Code (and other agents that speak the Agent Client Protocol) in a panel at the right of the editor
  - **GitHub** and **GitLab** — pull / merge requests, Actions / pipelines, tags and releases, in tabs of the Git panel
  - **Spell check**, **Local history**, **Tasks**, **Remote files** over SSH, **Terminal**

  The tools you used before plugins existed install themselves on the first launch. Anyone can write a plugin, in any language: see [Write a plugin](https://ardoise-editor.github.io/ardoise/plugins.html)
- **Scratch files** — a `Scratch` button at the bottom of the activity bar opens a panel to create notes and trials (name + extension); they are saved as you type, never close, and stay until you delete them. Their folder can be changed in the Preferences
- **Bookmarks panel** — a bookmark button there opens a panel listing every bookmarked file with its bookmarked lines (`58: some code`); double-click a file or a line to open it (at the line). Add a file from the right click menu of the file list, a line from the right click menu of the editor; delete from the panel with a right click. Bookmarks show as a yellow ribbon in the gutter and a yellow mark in the minimap
- **Code folding** — chevrons in the gutter fold blocks, comments and Markdown sections
- **File sidebar** — open and switch between multiple files
- **Search & Replace** with regex support
- **Dark / Light theme**
- **Internationalisation** — English and French, switchable in Preferences and remembered across launches
- Configurable: font size, tab width, word wrap, auto-indent, bracket/quote completion
- CamelHumps (off by default, two settings): a double click, and the moves and selections by word at the keyboard, stop at the changes of case and at `_` (`getHTMLParser` is `get`, `HTML`, `Parser`)
- Line editing: duplicate, move, comment/uncomment, indent/dedent
- **Code formatting** — pick a formatter per language (Prettier, Biome, dprint, Black, Ruff, rustfmt, gofmt, shfmt, clang-format, StyLua, Taplo, ktlint, xmllint, or the language server) in Preferences › Formatting, most installable in one click; what a project is set up for wins over your general choice
- **Panels on four sides** — left, right, top or bottom, moved or hidden from their own menu or View › Panel
- Native binaries — macOS (Apple Silicon) and Linux (x86_64)

---

## Installation

### One-liner (Linux & macOS)

```bash
curl -fsSL https://raw.githubusercontent.com/ardoise-editor/ardoise/main/install.sh | bash
```

Detects your OS automatically, downloads the latest release, and installs it.

**Uninstall:**
```bash
curl -fsSL https://raw.githubusercontent.com/ardoise-editor/ardoise/main/uninstall.sh | bash
```

Detects how Ardoise Editor was installed and removes it, with everything it kept: settings, session (the text of unsaved files), plugins and their data, language servers, and the passwords the plugins saved in the system keychain. A scratch folder you chose yourself is left alone. Close Ardoise Editor first. To keep your data for a reinstall, add `--keep-data` (`… | bash -s -- --keep-data`).

---

### macOS — Homebrew

Installs `Ardoise.app` into `/Applications` and puts `ardoise` on your `PATH`:

```bash
brew install --cask ardoise-editor/tap/ardoise
```

The app is signed ad-hoc, not notarised. If Gatekeeper blocks the first launch,
right-click the app and choose **Open**, or run:

```bash
xattr -dr com.apple.quarantine /Applications/Ardoise.app
```

**Uninstall completely** (close Ardoise Editor first). This also deletes the settings, session (**including the text of unsaved files**), plugins and their data, language servers and the plugins' passwords in the keychain. A scratch folder you chose yourself is left alone. To keep your data, only run the command that removes the application.
```bash
brew uninstall --zap --cask ardoise
rm -rf "$HOME/Library/Application Support/ardoise"
rm -rf "$HOME/Library/Caches/app.ardoise.Ardoise"
rm -rf "$HOME/Library/Saved Application State/app.ardoise.Ardoise.savedState"
rm -f "$HOME/Library/Preferences/app.ardoise.Ardoise.plist"
while security delete-generic-password -s "Ardoise data source" >/dev/null 2>&1; do :; done
```

---

### Ubuntu / Debian — .deb

Download and install the latest `.deb` package:

```bash
curl -fsSL https://api.github.com/repos/ardoise-editor/ardoise/releases/latest \
  | sed -n 's/.*"browser_download_url": *"\([^"]*\/ardoise_[^"]*\.deb\)".*/\1/p' \
  | xargs curl -fsSLO
sudo apt install ./ardoise_*.deb && rm ardoise_*.deb
```

This command does not verify the download. The [one-liner](#one-liner-linux--macos) does (Ed25519 signature on `SHA256SUMS`, then the file's checksum); to check by hand, download `SHA256SUMS` from the [Releases page](https://github.com/ardoise-editor/ardoise/releases/latest) next to the `.deb` and run `sha256sum -c --ignore-missing SHA256SUMS`.

**Uninstall completely** (close Ardoise Editor first). This also deletes the settings, session (**including the text of unsaved files**), plugins and their data, language servers and the plugins' passwords in the keychain. A scratch folder you chose yourself is left alone. To keep your data, only run the command that removes the application. `apt remove` alone leaves all that data on your machine.
```bash
sudo apt purge ardoise
rm -rf "${XDG_CONFIG_HOME:-$HOME/.config}/ardoise" "${XDG_DATA_HOME:-$HOME/.local/share}/ardoise"
secret-tool clear service "Ardoise data source"
```

`secret-tool` comes with the `libsecret-tools` package on Ubuntu / Debian (`sudo apt install libsecret-tools`).

---

### Linux — tar.gz (any distro)

```bash
VERSION=$(curl -fsSL https://api.github.com/repos/ardoise-editor/ardoise/releases/latest | grep '"tag_name"' | head -1 | sed 's/.*"\(.*\)".*/\1/')
curl -fsSL "https://github.com/ardoise-editor/ardoise/releases/download/${VERSION}/ardoise-${VERSION}-x86_64-linux.tar.gz" | tar xz
sudo mv ardoise /usr/local/bin/
```

**Uninstall completely** (close Ardoise Editor first). This also deletes the settings, session (**including the text of unsaved files**), plugins and their data, language servers and the plugins' passwords in the keychain. A scratch folder you chose yourself is left alone. To keep your data, only run the command that removes the application.
```bash
sudo rm /usr/local/bin/ardoise
rm -rf "${XDG_CONFIG_HOME:-$HOME/.config}/ardoise" "${XDG_DATA_HOME:-$HOME/.local/share}/ardoise"
secret-tool clear service "Ardoise data source"
```

`secret-tool` comes with the `libsecret-tools` package on Ubuntu / Debian (`sudo apt install libsecret-tools`).

---

### Build from source

```bash
# Prerequisites (Ubuntu/Debian)
sudo apt-get install libgtk-3-dev libxkbcommon-dev

# Build & run
cargo build --release
./target/release/ardoise
```

**Uninstall completely** (close Ardoise Editor first). This also deletes the settings, session (**including the text of unsaved files**), plugins and their data, language servers and the plugins' passwords in the keychain. A scratch folder you chose yourself is left alone. To keep your data, only run the command that removes the application. To remove the application, delete the cloned `ardoise` folder, after saving anything of yours in it.

Linux:
```bash
rm -rf "${XDG_CONFIG_HOME:-$HOME/.config}/ardoise" "${XDG_DATA_HOME:-$HOME/.local/share}/ardoise"
secret-tool clear service "Ardoise data source"
```

`secret-tool` comes with the `libsecret-tools` package on Ubuntu / Debian (`sudo apt install libsecret-tools`).

macOS:
```bash
rm -rf "$HOME/Library/Application Support/ardoise"
rm -rf "$HOME/Library/Caches/app.ardoise.Ardoise"
rm -rf "$HOME/Library/Saved Application State/app.ardoise.Ardoise.savedState"
rm -f "$HOME/Library/Preferences/app.ardoise.Ardoise.plist"
while security delete-generic-password -s "Ardoise data source" >/dev/null 2>&1; do :; done
```

---

## Usage

```bash
ardoise                  # open with last session
ardoise path/to/file     # open a specific file (several files: one tab each)
ardoise new-file.txt     # a file that doesn't exist yet opens empty; saving creates it
```

### Good to know

- Files up to **64 MB** open; larger ones are refused. Files must be **UTF-8** text. Line endings (LF / CRLF) and the presence of a final newline are kept as they were.
- **Unsaved text is kept between runs**: the session (including the content of untitled and modified buffers) is stored in `~/.local/share/ardoise/session.json` (`~/Library/Application Support/ardoise` on macOS), readable by you only. Delete that folder to forget it.
- **Language servers** installed from the Preferences live in `~/.local/share/ardoise/lsp` (`~/Library/Application Support/ardoise/lsp` on macOS). They need their installer tool on your machine: `npm` (Python, TypeScript / JavaScript, Shell, PHP), `rustup` (Rust), `go` (Go) or `dotnet` (C#). For the others (C / C++, Java, Lua, Ruby, Zig, Kotlin, Swift) the Preferences show the command to run.
- Formatters run in the folder of the file, so the project's own configuration applies (in a trusted folder). The program used is the project's, else the machine's, else the one installed from Preferences › Formatting (kept in `~/.local/share/ardoise/formatters`). Nothing is downloaded without a click on Install.

---

## Development

```bash
cargo run           # run in dev mode
cargo test          # run tests
cargo clippy        # lint
cargo fmt           # format source
```

---

## License

MIT — see [LICENSE](LICENSE).
