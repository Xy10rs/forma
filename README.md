# Forma

> **AI assistance disclosure:** Forma's own code, documentation, and release materials were written with the help of artificial intelligence (AI).

**Build small Linux applications with connected blocks, saved data, and an interface you can inspect before exporting.**

Forma is a Rust and GTK4 application for making small desktop tools. Start with a working task planner, calculator, or text utility; configure its data and behavior; inspect the running signals; and export an independent Rust project or build a native executable. Application records are stored separately from the design, so a task list can remember its contents after a restart.

[Русское руководство](README.ru.md) · [Workflow guide](docs/WORKFLOWS.md) · [Installation](docs/INSTALL.md) · [Packages](docs/PACKAGES.md) · [Changelog](CHANGELOG.md)

## From an idea to a working tool

1. Press **Ctrl+N** and choose a template such as **Task planner**, **Remembered greeting**, **Price and quantity**, or **Text toolbox**. The gallery includes **20 prepared templates and an empty graph**.
2. Open **Preview** with **F5** and try the controls. **F8** also opens a signal monitor so you can follow inputs, transformations, conditions, and errors.
3. Find a block in the searchable library and configure it in the inspector. Connect it through the graph ports, or choose an **Output** and a **Destination and input** in the inspector. Calculate has separate A, B, and Run inputs; Branch has Yes, No, and Error outputs.
4. Press **F4** to check the project. Select a reported problem to jump to its graph or block, then run the check again after editing.
5. Choose **Free placement**, **Vertical flow**, or **Horizontal flow** for each application tab. Use **Layout** for positions or flow order and **Appearance…** for the visual style.
6. Save the project. Use **F6** to build, **F7** to build and run, or **Ctrl+Shift+E** to export its source.

A preview runs a snapshot of the project. Reopen it after changing the design. The [workflow guide](docs/WORKFLOWS.md) covers every block, saved application data, named connections, debugging, graph reuse, and migration from earlier versions.

## What is new in 1.2

- **Variables with a chosen lifetime.** Define Text, Number, Boolean, List, and Object values. Share them across application tabs and choose which values survive a restart.
- **A complete task planner.** Record list supports adding, editing, marking, filtering, and deleting records. Its bound variable controls persistence; the ordinary List block remains a temporary display.
- **29 block types.** Read variable, Write variable, Branch, Calculate, and Record list join the existing 24 blocks. Read variable observes accepted changes; Write variable checks the value's type before committing it.
- **Explicit control flow.** Route conditions through Yes or No, failures through Error, and feed two numbers into Calculate before triggering Run. Named connections are preserved by copying, pasting, and export.
- **Four additional templates.** Task planner, Remembered greeting, Price and quantity, and Number branches bring the gallery to 20 prepared examples plus a blank graph.
- **Persistent data in generated programs.** Preview and exported applications use separate data directories. Corrupt files, type conflicts, and concurrent changes produce visible errors while preserving existing data.

Search, graph checks, debug preview, copy/cut/paste, automatic arrangement, and the three existing application layouts remain available.

Appearance controls include colors, borders, button styles, embedded images, fonts, wrapping, and minimum sizes. English is the default; Russian and Dark, Light, and System themes are available. Atomic saves, a previous-version `.bak`, session recovery, and ten recent files protect project work.

![Task planner preview with editable saved records](docs/tasks-preview.png)

Task planner is a working application: add and edit records, mark completed tasks, and filter the list. Its persistent List variable restores accepted changes when the preview is reopened.

![Forma editing a workflow](editor.png)

The Task planner graph binds Record list to saved List data, updates its status through Value, and shows failures through Error. Named canvas ports and the inspector make each connection visible while you edit.

![Forma template gallery](docs/templates.png)

Start with a working tool in the template gallery. See the [workflow guide](docs/WORKFLOWS.md) for examples, block behavior, and debugging.

## Downloads

Choose a **Linux x86-64** package from [Releases](https://github.com/Xy10rs/forma/releases). The 1.2.0 distributions use these filenames:

| Format | Download | Use |
| --- | --- | --- |
| Debian | [forma_1.2.0-1_amd64.deb](https://github.com/Xy10rs/forma/releases/download/v1.2.0/forma_1.2.0-1_amd64.deb) | System package targeting Debian 13. |
| Fedora | [forma-1.2.0-1.x86_64.rpm](https://github.com/Xy10rs/forma/releases/download/v1.2.0/forma-1.2.0-1.x86_64.rpm) | System package targeting Fedora 44 and 45. |
| AppImage | [Forma-1.2.0-x86_64.AppImage](https://github.com/Xy10rs/forma/releases/download/v1.2.0/Forma-1.2.0-x86_64.AppImage) | Portable editor with bundled GTK/Libadwaita libraries; host glibc 2.39 or newer. |
| ZIP | [Forma-1.2.0-linux-x86_64.zip](https://github.com/Xy10rs/forma/releases/download/v1.2.0/Forma-1.2.0-linux-x86_64.zip) | Editor, example, source, and notices; uses installed GTK libraries. |
| Source | [Forma-1.2.0-source.zip](https://github.com/Xy10rs/forma/releases/download/v1.2.0/Forma-1.2.0-source.zip) | Source for a local build. |

Each distribution has a matching `.sha256` file. The AppImage's corresponding native-library sources are supplied as `Forma-1.2.0-AppImage-sources.tar.xz`. [Package installation and compatibility](docs/PACKAGES.md) explains dependencies, verification, removal, and AppImage extraction when FUSE is unavailable.

For the ZIP, extract the complete archive, open a terminal in its folder, and run:

```sh
./forma --doctor
./forma
```

Keep `forma`, `bin/`, `scripts/`, and `assets/` together. The prebuilt editor is `bin/forma-studio`; GitHub's automatic **Source code** downloads and a source checkout require a build. To select Russian or open the example:

```sh
./forma --language ru
./forma example/project.json
```

Debian and Fedora packages install a desktop-menu entry. For a ZIP or local build, `./install-desktop.sh` adds an entry for the current user. Keep the application folder in place; rerun the installer if it moves. `./uninstall-desktop.sh` removes the managed entry and icon while retaining projects and application files.

## Build from source

The source requires **Rust 1.92 or newer**, a C compiler/linker available as `cc`, `pkg-config`, GTK4 development files with API **4.6 or newer**, and Libadwaita development files. Development and CI use **Rust 1.100.1**, pinned in `rust-toolchain.toml`. Python 3 is used by tests, installation helpers, and Python blocks.

On a conventional Ubuntu/Debian development system:

```sh
sudo apt update
sudo apt install build-essential pkg-config libgtk-4-dev libadwaita-1-dev python3
```

In the directory containing `Cargo.toml`:

```sh
cargo build --locked --release
mkdir -p bin
cp target/release/forma bin/forma-studio
./forma --native --doctor
./forma --native
```

For development, use `cargo run --locked -- --language en`. The first build needs access to the locked Cargo dependencies or a populated cache. See [INSTALL.md](docs/INSTALL.md) for other distributions and environment setup.

## Projects, language, and migration

Forma 1.2 writes **project format 6**, including variable definitions, a stable application-data identity, and named connection ports. It reads formats **1–5**. Earlier Forma versions cannot read format 6, so keep an original file when an older editor must still use it. A manual save preserves the previous saved bytes in `.bak`; subsequent saves replace that backup.

Projects retain their own signal language. Changing the editor language does not translate project names, labels, options, conditions, or code. A Russian Switch still sends `Да` and `Нет`; an English project uses `Yes` and `No`. Formats 1–3 retain their original Russian signal semantics. Interface language changes in Settings apply after restarting.

Manual saves replace JSON atomically. Unsaved work is recorded for recovery approximately every ten seconds; recovery restores the project, without undo history. A saved project contains its design and variable definitions. Counter values, ordinary List entries, input controls, and debug logs remain session-only. Variables marked **Save between application runs**, including the task planner's records, are stored separately as application data.

## Saved application data

Open **Application variables** using the Variables control. Give each variable a stable name, a type, an initial value, and a persistence setting. Names use ASCII letters, digits, and underscores and begin with a letter or underscore. Existing names and types are fixed in the editor so updates can continue to find their saved values; use a new definition when a different name or type is needed.

Text is entered directly; numbers must be finite. Boolean values accept `true`/`false` and the existing Switch values `Yes`/`No` or `Да`/`Нет`, ignoring case and surrounding whitespace. Lists and objects use JSON. Bind a Record list to a List variable whose initial value is `[]`, then enable persistence to save its records.

| Run | Default data path |
| --- | --- |
| Preview and debug preview | `$XDG_DATA_HOME/forma/previews/<data_id>/data.json` |
| Exported application, including Build and run | `$XDG_DATA_HOME/forma/apps/<data_id>/data.json` |

When `XDG_DATA_HOME` is unset, the base is `~/.local/share`. A new project gets a new data identity. Saving, Save as, exporting, and rebuilding preserve that identity; copied project files therefore share application data within the same namespace. Preview records are never copied into a released application. The `FORMA_APP_DATA_DIR` override selects an alternative Forma data root for controlled runs.

Initial values apply where no saved value exists. Changing a default does not replace an existing saved value. Removing a definition preserves its stored data; disabling persistence keeps that old stored value but uses the initial value in later temporary sessions. Re-enabling persistence restores the saved value.

Accepted persistent changes are written atomically to private files. An OS lock and a comparison with the loaded data reject conflicting saves from another instance. If loading fails, data-changing actions are disabled and the existing file is left intact. See the [workflow guide](docs/WORKFLOWS.md#application-variables-and-storage) for the record format, limits, and recovery behavior.

## Export and code blocks

Build and Run export a snapshot under `$XDG_DATA_HOME/forma`, normally `~/.local/share/forma`. A source export contains the JSON project, Rust source, `Cargo.toml`, and `Cargo.lock`; a successful build adds `forma_output` and `build.log`. Exported applications include the same block behavior and page layouts. Changes made directly to exported Rust source stay in that exported project.

Building generated applications requires Rust/Cargo, `cc`, `pkg-config`, and GTK/Libadwaita development files in the same environment. They are required even when Forma itself runs from an AppImage. `./forma --doctor` reports detected tools; the editor also exposes environment details and build logs.

Python blocks use the available `python3` interpreter and its installed modules. Inline Rust accepts a complete `main` program using the standard library. Both receive stdin and return stdout; external Rust crates are outside the inline runner's scope. Preview, debug preview, and Run ask for consent when a project contains code. The code editor's **Test code** action is explicit. Approved code runs with the current user's permissions.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+N` / `Ctrl+O` | New project / Open |
| `Ctrl+S` / `Ctrl+Shift+S` | Save / Save as |
| `Ctrl+Z` / `Ctrl+Shift+Z` | Undo / Redo |
| `Ctrl+F` | Find in project |
| `Ctrl+C` / `Ctrl+X` / `Ctrl+V` | Copy / cut / paste a block or movement group while the canvas has focus |
| `Ctrl+D` / `Delete` | Duplicate a block / delete the selected block; Delete requires canvas focus |
| `Ctrl+Shift+A` / `Ctrl+0` | Arrange graph / Fit graph |
| `F4` | Check project |
| `F5` / `F8` | Preview / Debug preview with signal monitor |
| `F6` / `F7` | Build / Build and run |
| `Ctrl+Shift+E` / `F1` | Export source / Help |

## Scope and limits

| Resource | Limit |
| --- | --- |
| Project or recovery JSON | 32 MiB, including embedded data |
| Individual image before JSON encoding | 5 MiB |
| Project size | 128 graphs; 2,000 blocks per graph; 10,000 blocks per project; 8,000 connections per graph |
| Text signal | 1 MiB; 16 MiB per graph dispatch |
| Application variables | Up to 256; each value and the serialized combined state are bounded to 1 MiB |
| Record list | Configured capacity 1–1,000; 100 by default; each record text up to 4,096 UTF-8 bytes |
| Resumed event chain | At most 512 emissions and 16 MiB of resumed signal data, including variable observers and deferred results |
| Delay | 0–60,000 ms; at most 32 pending delayed events per graph |
| List | 1–1,000 entries, with a 1 MiB display budget; 100 entries by default |
| Signal monitor | Latest 500 entries; long values are shortened for display |
| Python / inline Rust | 10 seconds execution; 30 seconds Rust compilation; 1 MiB combined stdout/stderr; 32 pending code events per graph |
| Application build | 20 minutes; 16 MiB build log |

Connections form an acyclic graph. Counter and ordinary List state is session-only; variable persistence is explicit. Indirect feedback through variable observers has a shared event-chain budget. Flow modes arrange controls in a single vertical or horizontal sequence; free placement uses explicit positions and minimum sizes. Application, Shell, Widget, and Extension projects run as their own GTK windows. Shell mode opens full screen, Widget uses a compact window, and Extension remains an independent application process.

## Development and release verification

See [CONTRIBUTING.md](CONTRIBUTING.md) for development. GitHub Actions checks formatting, Rust and Python tests, both interface languages, generated applications, dependency notices, and Rust 1.92 compatibility. The [1.2.0 validation record](docs/RELEASE_1.2.0_VALIDATION.md) records actual results as they are verified; the [Actions page](https://github.com/Xy10rs/forma/actions) shows hosted runs. The earlier [1.0 release record](docs/RELEASE_CHECKLIST.md) and [package validation](docs/PACKAGING_VALIDATION.md) remain historical evidence.

With the maintainer environment and Python 3.11 or newer:

```sh
sh scripts/build_release.sh
```

For ZIP, source, Debian, and RPM assets together, install the native packaging tools and use `FORMA_NATIVE_PACKAGES=1 sh scripts/build_release.sh dist`. AppImage and its source companion have a separate documented build. Follow the [release guide](docs/GITHUB_RELEASE.md) or [Russian release guide](docs/GITHUB_RELEASE.ru.md). Version tags create a draft; publication follows review of the actual checks and assets.

## License

Forma's application source uses the [MIT license](LICENSE). Dependencies retain their original licenses; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and `licenses/`. Native-library notices and corresponding sources accompany the AppImage.
