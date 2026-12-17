# Changelog

## 1.0.0

### Interface and workflow

- English becomes the default interface language; Russian remains available in Settings and through `--language ru`. Interface language changes from Settings apply after restarting.
- Dark, Light and System themes.
- Keyboard actions for project files, undo/redo, duplicate/delete, preview, build, run, export and help.
- Open a JSON project directly from the command line.
- Recent files remembers the last ten project paths.
- Environment diagnostics in the editor and through `--doctor`, with tool paths and GTK/Libadwaita development checks.
- Build-log access from the editor, with clearer context for environment and compiler failures.

### Project integrity

- Project format 4 records the project's language separately from the editor language. Formats 1–3 remain readable and retain their Russian signal values by default.
- Atomic project saves use private temporary files and preserve the previous manual revision in `.bak`.
- Recovery records are written for unsaved work approximately every ten seconds, with a restore prompt for interrupted sessions.
- Project and recovery reads and writes are bounded to 32 MiB. Oversized saves retain the previous file.
- Model limits: 128 graphs, 2,000 blocks per graph, 10,000 blocks per project and 8,000 connections per graph.
- Preview and Run request consent before executing a project that contains code; the code editor provides an explicit Test code action with an execution notice.

### Linux and Vanilla OS

- The public `forma` launcher runs the native editor from `bin/forma-studio`.
- Automatic use of an existing VSO native subsystem on a Vanilla OS host, plus explicit `--vso` and `--native` selection.
- Current-user desktop-menu installer and uninstaller, with safely quoted paths and no system-wide installation step.
- `--help`, `--version`, `--doctor`, `--language en|ru`, and a project filename argument.
- Build supervision limits a job to twenty minutes and its log to 16 MiB.
- Updated English documentation, Russian quick start, installation guide and release checklist.

The package contains the editor and source code. Rust, native build tools and GTK/Libadwaita libraries remain system dependencies. The release does not add a compositor, kernel integration, GNOME/KDE plugins, adaptive layout or external-crate support for inline Rust blocks.

### Upgrade notes

- Open an existing JSON project normally. Saving converts it to format 4; keep an original or its manual `.bak` when compatibility with an older Forma editor is needed.
- Keep the entire extracted release together. Existing shortcuts pointing directly to an old binary should be replaced with the new launcher or recreated with `install-desktop.sh`.
- On Vanilla OS, use one environment for Forma and its build dependencies. Existing working VSO tools can be reused.

## 0.4.1

- Find Cargo and rustc in `CARGO_HOME/bin` and the standard home-directory installation when the desktop `PATH` omits Rust.
- Preserve the existing `PATH` priority and rustup proxy names; pass the extended path to child tools.
- Include the same tool discovery in exported applications.
- Make build target paths absolute while preserving the exported package name.
- Distinguish a missing project directory from a failure to start Cargo.

## 0.4.0

- Live appearance customization for colors, borders, corner radius, typography and button styles.
- Embedded button images and text size/wrapping controls.
- Python and Rust code blocks with input/output signals and background execution.
- Additional graph templates.
- Project format 3 with compatibility for older projects.

## 0.3.1

- Stabilized element dragging in the layout editor.

## 0.3.0

- Visual layout editor with widget previews, selection, coordinate controls and apply/cancel behavior.

## 0.2.0

- Separate application-layout coordinates and minimum element sizes.
- Project format 2, preserving layout when reading older projects.

## 0.1.0

- Initial visual graph editor, GTK preview, JSON projects and Rust source export.
