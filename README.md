# Forma

> **AI assistance disclosure:** Forma's own code, documentation, and release materials were written with the help of artificial intelligence (AI).

**Build small Linux applications with connected blocks and a visual layout editor.**

Forma is a GTK4 application written in Rust. Connect events and data, arrange the resulting interface, preview it, and export an independent Rust project or build a native executable.

[Русское руководство](README.ru.md) · [Installation](docs/INSTALL.md) · [Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md)

![Forma 1.0 editor in English, with a Button–State–Text graph and the appearance inspector](editor.png)

## Features

- **Visual behavior:** twelve block types, branching connections and graph validation that rejects cycles.
- **Separate layout editing:** position visible widgets without changing the behavior graph. Preview changes before building.
- **Appearance controls:** colors, borders, button styles, embedded images, fonts, wrapping and minimum widget sizes. [Appearance preview](customization.png).
- **Python and Rust blocks:** send text through standard input and pass standard output to the next block.
- **English and Russian:** English is the default; project signal language is preserved independently of the editor language. Dark, Light and System themes are available.
- **Project protection:** atomic JSON saves, a previous-version `.bak`, recovery records and ten recent files.
- **Source export and diagnostics:** build independent applications, inspect environment problems, and open build logs.
- **Linux packaging:** Debian, Fedora and AppImage downloads, plus desktop-menu integration.

## Run a binary release

Choose a Linux x86-64 download from [Releases](https://github.com/Xy10rs/forma/releases):

| Format | Download | Use |
| --- | --- | --- |
| Debian | [forma_1.0.0-1_amd64.deb](https://github.com/Xy10rs/forma/releases/download/v1.0.0/forma_1.0.0-1_amd64.deb) | System package for Debian 13. |
| Fedora | [forma-1.0.0-1.x86_64.rpm](https://github.com/Xy10rs/forma/releases/download/v1.0.0/forma-1.0.0-1.x86_64.rpm) | System package targeting Fedora 44 and 45. |
| AppImage | [Forma-1.0.0-x86_64.AppImage](https://github.com/Xy10rs/forma/releases/download/v1.0.0/Forma-1.0.0-x86_64.AppImage) | Portable editor with bundled GTK/Libadwaita runtime libraries. |
| ZIP | [Forma-1.0.0-linux-x86_64.zip](https://github.com/Xy10rs/forma/releases/download/v1.0.0/Forma-1.0.0-linux-x86_64.zip) | Extractable editor, examples, source and notices; uses system GTK libraries. |
| Source | [Forma-1.0.0-source.zip](https://github.com/Xy10rs/forma/releases/download/v1.0.0/Forma-1.0.0-source.zip) | Build the application yourself. |

Each download has a matching `.sha256` file. [Package installation and compatibility](docs/PACKAGES.md) covers Debian/Fedora commands, AppImage requirements, the FUSE-free extraction fallback, removal and verification. The AppImage's native-library source companion is supplied in the same release.

For the ZIP, extract the whole archive into a permanent folder, open a terminal there, and run:

```sh
./forma --doctor
./forma
```

Keep `forma`, `bin/`, `scripts/` and `assets/` together. The archive contains the native editor at `bin/forma-studio`. GitHub's automatically generated **Source code** downloads and a source checkout do not contain that executable.

Compatible GTK4 and Libadwaita runtime libraries are required. Native compilers and development packages are needed when building applications; they are not bundled. `--doctor` reports the environment and missing build tools.

To select Russian or open the included example:

```sh
./forma --language ru
./forma example/project.json
```

## Build from source

Clone this repository using its **Code** button, or extract the prepared source archive. Open the folder containing `Cargo.toml` before running the commands below.

The source requires Rust **1.92 or newer**, a C compiler/linker available as `cc`, `pkg-config`, GTK4 development files with API **4.6 or newer**, and Libadwaita development files. Development and CI are pinned to **Rust 1.100.1** in `rust-toolchain.toml`. Python 3 is used by the tests, installer and Python code blocks.

On a conventional Ubuntu/Debian development system:

```sh
sudo apt update
sudo apt install build-essential pkg-config libgtk-4-dev libadwaita-1-dev python3
```

See [the installation guide](docs/INSTALL.md) for distribution packages and container environments.

Build the editor and place it where the launcher expects it:

```sh
cargo build --locked --release
mkdir -p bin
cp target/release/forma bin/forma-studio
./forma --native --doctor
./forma --native
```

For development, `cargo run --locked -- --language en` starts the editor directly. The first build needs network access to the locked Rust dependencies or a populated Cargo cache. Source code and development files are separate from the system's installed runtime libraries; an older distribution may require a local build even when it supports the enabled GTK API.

## Desktop installation

The Debian and Fedora packages install a desktop-menu entry automatically. For a ZIP download or a local build, add Forma to the current user's application menu with:

```sh
./install-desktop.sh
```

Keep the folder in place, or rerun the installer after moving it. `./uninstall-desktop.sh` removes the managed menu entry and icon while keeping projects, settings and application files. See [INSTALL.md](docs/INSTALL.md) for detailed environment and library setup.

## Make a first project

1. Create an **Application** with the starting template.
2. Open **Preview** and press **Start**.
3. Select a block to change its value in the inspector.
4. Open **Layout**, move visible elements, and choose **Apply**.
5. Use **Appearance…** for colors, sizes, text and button images.
6. Save the JSON project, then choose **Build**, **Run** or **Export**.

Graph positions and application positions are independent. Each graph becomes an application tab. The graph picker provides an empty graph and six templates: Greeting, Text input, Switch setting, Clock and network, Python processing, and Rust processing.

The twelve block types are On open, Button, Text, State, Equals, Clock, Network, Switch, Notification, Text input, Python and Rust. A signal can branch to multiple destinations; cycles are rejected.

## Projects, language and recovery

Manual saves replace the JSON atomically and keep the previous saved bytes in `project.json.bak`. Export and recovery do not overwrite that manual backup. While there are unsaved changes, a session recovery record is written approximately every ten seconds. Interrupted sessions can be offered for restoration; undo history is not restored.

Project format **4** stores the project's signal language. Formats 1–3 remain readable and default to their original Russian semantics. Changing the interface to English does not translate user-authored names, labels, conditions or code. For example, a Russian Switch continues to emit `Да` and `Нет`. Saving writes format 4; keep an original or `.bak` when an older editor must still read it.

Interface language changes made in Settings apply after restart. English and Dark are the defaults.

## Build and code execution

Build and Run first export a snapshot under `$XDG_DATA_HOME/forma`, normally `~/.local/share/forma`. A source export contains the JSON snapshot, Rust source, `Cargo.toml` and `Cargo.lock`. Building adds `build.log` and, on success, the `forma_output` executable. You can edit the exported source and use `cargo run --locked`; those edits are not imported back into the visual graph.

Cargo and rustc are found through `PATH`, `$CARGO_HOME/bin` and `$HOME/.cargo/bin`. Use the editor's environment report or `./forma --doctor` for diagnostics. Builds stop after twenty minutes or when the log exceeds 16 MiB.

Python blocks use the available `python3` interpreter and its installed modules. Inline Rust expects a complete program with `main` and the standard library; external crates are not supported. Code receives stdin and returns stdout. Execution is limited to ten seconds, inline Rust compilation to thirty seconds, combined stdout/stderr to 1 MiB, and pending code events to 32 per graph.

Preview and Run ask for consent before executing a project that contains code. The code editor's Test code button is a separate explicit action. Approved code runs with your account's file and network permissions; generated applications execute their embedded logic when events occur. See [SECURITY.md](SECURITY.md) for vulnerability reporting.

## Commands and shortcuts

```sh
./forma --help
./forma --version
./forma --doctor
./forma --language en
./forma --language ru "projects/My interface.json"
```

| Shortcut | Action |
| --- | --- |
| `Ctrl+N` / `Ctrl+O` | New / Open |
| `Ctrl+S` / `Ctrl+Shift+S` | Save / Save as |
| `Ctrl+Z` / `Ctrl+Shift+Z` | Undo / Redo |
| `Ctrl+D` | Duplicate selected block |
| `Delete` | Delete selected block while the canvas has focus |
| `F5` / `F6` / `F7` | Preview / Build / Build and run |
| `Ctrl+Shift+E` / `F1` | Export / Help |

## Scope and limits

| Resource | Limit |
| --- | --- |
| Project or recovery JSON | 32 MiB, including embedded data |
| One image before JSON encoding | 5 MiB |
| Graphs per project | 128 |
| Blocks | 2,000 per graph; 10,000 per project |
| Connections per graph | 8,000 |

Image bytes can take substantially more space after JSON encoding. Layout uses explicit positions and sizes; adaptive layout is not provided. Text height is a minimum, so wrapped text can grow taller. State carries an event value, not a persistent database.

Application, Shell, Widget and Extension projects run as their own GTK windows. Shell opens full screen, Widget uses a compact window, and Extension remains an independent process. These modes do not provide a desktop compositor, login session, kernel integration or GNOME/KDE plugin system.

## Development and releases

[CONTRIBUTING.md](CONTRIBUTING.md) describes the source workflow and checks. GitHub Actions is configured for Ubuntu 24.04, Rust 1.100.1, both interface languages and a separate Rust 1.92.0 minimum-version check. Hosted workflow results exist only after the repository is pushed and the workflows run.

The [preparation checks](docs/GITHUB_VALIDATION.md), [1.0.0 validation record](docs/RELEASE_CHECKLIST.md) and [package validation](docs/PACKAGING_VALIDATION.md) document local checks. Hosted results are available in [GitHub Actions](https://github.com/Xy10rs/forma/actions). The GTK fixture exercises rendering and application behavior without physical input or system portals; desktop integration still needs target-system validation.

To build and check both release archives locally, use the [maintainer environment](CONTRIBUTING.md#development-environment), including Python 3.11 or newer:

```sh
sh scripts/build_release.sh
```

The default output directory is `dist/`; an optional first argument selects another directory. The script builds the editor and example, runs the checks, refreshes dependency notices, and produces binary/source ZIP files with `.sha256` sidecars. Native executables and generated archives are excluded from source control.

Maintainers can follow [the GitHub release guide](docs/GITHUB_RELEASE.md) or [the Russian first-publish guide](docs/GITHUB_RELEASE.ru.md). A version tag prepares a **draft** release; the owner reviews the assets before publishing.

## License

Forma's application source is licensed under [MIT](LICENSE). Dependencies keep their original licenses; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and `licenses/`. System GTK4 and Libadwaita libraries are dynamically linked and supplied by the operating system.
