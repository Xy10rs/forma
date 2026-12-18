# Forma

> **AI assistance disclosure:** Forma's own code, documentation, and release materials were written with the help of artificial intelligence (AI).

**A visual studio for building Linux applications: design screens, connect behavior, define data, and reuse your own components.**

Forma combines a screen editor, an object hierarchy, a logic graph, application data, and an inspector around one project. Buttons can change other objects, save records, open screens, or copy values through visual event rules. Inputs can bind directly to saved variables. Python and Rust remain available when a project needs custom code; they are optional for the built-in controls and actions.

[Русское руководство](README.ru.md) · [Studio guide](docs/STUDIO.md) · [Block and data reference](docs/WORKFLOWS.md) · [Installation](docs/INSTALL.md) · [Packages](docs/PACKAGES.md) · [Changelog](CHANGELOG.md)

## First launch and language

On your first graphical launch, choose **English** or **Русский** before entering the studio. A short tour then highlights the actual interface. You can go back, continue, or skip it.

The welcome screen and tour appear automatically **only once per profile**, even if you skip, close, or interrupt that first launch. Updating an existing profile does not trigger them. To repeat the tour, open **Settings → Start tour**; it leaves the project unchanged. The selected language is saved. Later language changes in Settings apply after restarting.

Version 1.3.1 also corrects the binary ZIP's Rust toolchain pin. For an existing 1.3.0 ZIP reporting a missing Rust 1.100.1, see the [short fix](docs/INSTALL.md#rust-toolchains-in-prebuilt-downloads).

## Start in the studio

1. Open Forma's **Studio project**, or choose it with **Ctrl+N**. It has two screens, nested containers, saved data, visual actions, bindings, and a reusable component.
2. In **Design**, select an object on the screen or in the object tree. Edit the same object's properties in the inspector. Choose its parent container, reorder siblings, or drag root objects when the screen uses Free placement.
3. Open **Events and actions** on a button. Choose an event, action, target, and value source. A button can read an input, add a saved record, clear that input, and open another screen.
4. In **Data**, create Text, Number, Boolean, List, or Object variables. Open an object's **Data bindings** to connect Text, Value, Visible, or Enabled. Two-way Value bindings also write user input back to a compatible variable.
5. Use **Logic** for conditions, calculations, transformations, and named graph connections. Use **Components** to save and insert a selected subtree. **Resources** lists embedded images and optional code blocks.
6. Press **F5** to test the project or **F8** to inspect its execution. Use **F4** to check it, then save. **F6** builds, **F7** builds and runs, and **Ctrl+Shift+E** exports an independent Rust/GTK4 project.

Preview executes a snapshot: reopen it after editing. The gallery retains the earlier examples and blank graph, with **21 prepared projects/workflows plus a blank graph** including the new Studio project.

## What is new in 1.3

| Area | What you can do |
| --- | --- |
| Unified workspaces | Switch between Design, Logic, Data, Components, and Resources without making separate copies of the project. |
| Nested interface | Combine Column, Row, Grid, Panel, and Expander containers. Edit parent, sibling order, spacing, padding, sizes, and expansion. |
| 43 block types | Fourteen additions include containers, Image, Checkbox, Number input, Password input, Separator, Heading, Spinner, Link button, and Text area. |
| Visual behavior | Configure Click, Value changes, Submit, or Screen opens events where supported. Twelve actions cover properties, variables, records, navigation, notifications, clipboard, and graph signals. |
| Reactive properties | Bind Text, Value, Visible, and Enabled to typed application variables. Supported input values can use two-way binding. |
| Reuse | Save a subtree with internal behavior as a named component. Insert independent copies; explicitly update the library snapshot when needed. |
| Project integrity | Stable object and screen identities preserve targets through editing. Copying remaps internal references, and removal prunes references to deleted objects. |

Colors, images, fonts, button styles, themes, saved data, undo/redo, recovery, recent projects, graph checks, and the existing transformations remain available. English is the default; Russian is included.

![Forma's Design workspace and nested object hierarchy](editor.png)

Design and Logic edit the same objects. A container's children have their own properties and events; sibling order does not change signal connections.

![The Studio project running with saved data](docs/studio-preview.png)

The [Studio guide](docs/STUDIO.md) explains the new workspaces, event rules, binding types, component reuse, and the boundaries of this release. The [block reference](docs/WORKFLOWS.md) covers the earlier graph, storage, and debugging features.

## Downloads

Choose a **Linux x86-64** package from [Releases](https://github.com/Xy10rs/forma/releases). The 1.3.1 distributions use these filenames:

| Format | Download | Use |
| --- | --- | --- |
| Debian | [forma_1.3.1-1_amd64.deb](https://github.com/Xy10rs/forma/releases/download/v1.3.1/forma_1.3.1-1_amd64.deb) | System package targeting Debian 13. |
| Fedora | [forma-1.3.1-1.x86_64.rpm](https://github.com/Xy10rs/forma/releases/download/v1.3.1/forma-1.3.1-1.x86_64.rpm) | System package targeting Fedora 44 and 45. |
| AppImage | [Forma-1.3.1-x86_64.AppImage](https://github.com/Xy10rs/forma/releases/download/v1.3.1/Forma-1.3.1-x86_64.AppImage) | Portable editor with bundled GTK/Libadwaita libraries; host glibc 2.39 or newer. |
| ZIP | [Forma-1.3.1-linux-x86_64.zip](https://github.com/Xy10rs/forma/releases/download/v1.3.1/Forma-1.3.1-linux-x86_64.zip) | Editor, example, source, and notices; uses installed GTK libraries. |
| Source | [Forma-1.3.1-source.zip](https://github.com/Xy10rs/forma/releases/download/v1.3.1/Forma-1.3.1-source.zip) | Source for a local build. |

Each distribution has a matching `.sha256` file. The AppImage's corresponding native-library sources are supplied as `Forma-1.3.1-AppImage-sources.tar.xz`. [Package installation and compatibility](docs/PACKAGES.md) explains dependencies, verification, removal, and AppImage extraction when FUSE is unavailable.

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

Forma 1.3 writes **project format 7**, including stable object and screen IDs, nested layout, event rules, property bindings, and component snapshots alongside the existing data and graph settings. It reads formats **1–6**. Earlier Forma versions cannot read format 7, so keep an original file when an older editor must still use it. A manual save preserves the previous saved bytes in `.bak`; subsequent saves replace that backup.

Projects retain their own signal language. Changing the editor language does not translate project names, labels, options, conditions, or code. A Russian Switch still sends `Да` and `Нет`; an English project uses `Yes` and `No`. Formats 1–3 retain their original Russian signal semantics. Interface language changes in Settings apply after restarting.

Manual saves replace JSON atomically. Unsaved work is recorded for recovery approximately every ten seconds; recovery restores the project, without undo history. A saved project contains its design and variable definitions. Counter values, ordinary List entries, unbound input controls, and debug logs remain session-only. Inputs with two-way bindings use the chosen variable lifetime. Variables marked **Save between application runs**, including the task planner's records, are stored separately as application data.

## Saved application data

Open **Data** or **Application variables** using the Variables control. Give each variable a stable name, a type, an initial value, and a persistence setting. Names use ASCII letters, digits, and underscores and begin with a letter or underscore. Existing names and types are fixed in the editor so updates can continue to find their saved values; use a new definition when a different name or type is needed.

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
| Project size | 128 screens; 2,000 objects per screen; 10,000 objects including component snapshots; 8,000 graph connections per screen |
| Interface nesting | Up to 32 levels |
| Per-object behavior | Up to 64 action rules and 4 property bindings |
| Text signal | 1 MiB; 16 MiB per graph dispatch |
| Application variables | Up to 256; each value and the serialized combined state are bounded to 1 MiB |
| Record list | Configured capacity 1–1,000; 100 by default; each record text up to 4,096 UTF-8 bytes |
| Resumed event chain | At most 512 emissions and 16 MiB of resumed signal data, including variable observers and deferred results |
| Delay | 0–60,000 ms; at most 32 pending delayed events per graph |
| List | 1–1,000 entries, with a 1 MiB display budget; 100 entries by default |
| Signal monitor | Latest 500 entries; long values are shortened for display |
| Python / inline Rust | 10 seconds execution; 30 seconds Rust compilation; 1 MiB combined stdout/stderr; 32 pending code events per graph |
| Application build | 20 minutes; 16 MiB build log |

Connections form an acyclic graph. Counter and ordinary List state is session-only; variable persistence is explicit. Indirect feedback through variable observers has a shared event-chain budget. Root flow modes arrange objects in a vertical or horizontal sequence; nested containers add rows, columns, grids, panels, and expandable sections. Free placement uses explicit positions and minimum sizes for root objects. The desktop/tablet/phone viewport choices change the design canvas; this release exports Linux GTK applications, not mobile-platform packages. Component instances are independent snapshots, without automatic propagation or exposed component parameters. General database tables, an HTTP request builder, and visual reusable functions are outside this release. Application, Shell, Widget, and Extension projects run as their own GTK windows. Shell mode opens full screen, Widget uses a compact window, and Extension remains an independent application process.

## Development and release verification

See [CONTRIBUTING.md](CONTRIBUTING.md) for development. GitHub Actions checks formatting, Rust and Python tests, both interface languages, generated applications, dependency notices, and Rust 1.92 compatibility. The [1.3.1 validation record](docs/RELEASE_1.3.1_VALIDATION.md) records actual results as they are verified; the [Actions page](https://github.com/Xy10rs/forma/actions) shows hosted runs. The earlier [1.0 release record](docs/RELEASE_CHECKLIST.md) and [package validation](docs/PACKAGING_VALIDATION.md) remain historical evidence.

With the maintainer environment and Python 3.11 or newer:

```sh
sh scripts/build_release.sh
```

For ZIP, source, Debian, and RPM assets together, install the native packaging tools and use `FORMA_NATIVE_PACKAGES=1 sh scripts/build_release.sh dist`. AppImage and its source companion have a separate documented build. Follow the [release guide](docs/GITHUB_RELEASE.md) or [Russian release guide](docs/GITHUB_RELEASE.ru.md). Version tags create a draft; publication follows review of the actual checks and assets.

## License

Forma's application source uses the [MIT license](LICENSE). Dependencies retain their original licenses; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and `licenses/`. Native-library notices and corresponding sources accompany the AppImage.
