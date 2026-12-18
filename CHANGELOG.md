# Changelog

> **AI assistance disclosure:** Forma's own code, documentation, and release materials were written with the help of artificial intelligence (AI).

## 1.3.1

### First launch and interface tour

- Choose English or Russian before the first editor window opens; the selected language applies immediately.
- An eight-step tour highlights the real Design canvas, object tree, inspector, Logic, Data, Components, Resources and preview control. Back, Next and Skip controls keep it short and optional.
- Consume automatic onboarding before showing it. Skipping, closing or an interrupted first launch never triggers it again. Existing preference files count as an existing profile and skip automatic onboarding.
- Replay the tour only through **Settings → Start tour**. The tour leaves the project unchanged and restores the original workspace when it ends.
- Declare the tour's direct Graphene runtime dependency in Debian/RPM package metadata. The AppImage already includes this library in its verified native bundle.
- Preserve normal project opening, recovery and project signal language. Command-line diagnostics, version and help do not consume the first graphical launch. A failed settings write leaves the editor usable and reports the error without opening recurring onboarding dialogs.

### Rust toolchain packaging

- Keep the release Rust pin under the inactive name `rust-toolchain.release.toml` in binary ZIPs. Launching the extracted editor or building an application beneath that folder now uses the user's normal rustup selection instead of demanding an uninstalled Rust 1.100.1.
- Preserve the canonical pin in source archives and explicitly select it for requested release rebuilds. Repackaging an extracted binary bundle remains supported; internal checksums follow the actual archive filenames.
- Use the inactive pin for the example when creating new native packages. The project format remains 7 and the Rust minimum remains 1.92.
- Add regression coverage for archive contents, reproducible repackaging and isolated rustup toolchain selection. Document the reversible fix for the original 1.3.0 ZIP.

Validation of this release is recorded in [RELEASE_1.3.1_VALIDATION.md](docs/RELEASE_1.3.1_VALIDATION.md).

## 1.3.0

### A unified visual application studio

- Design, Logic, Data, Components and Resources workspaces share the same project and selection. The screen selector is available above the workspaces.
- A live design canvas and object tree, with nested containers, parent selection, sibling ordering, object names, visible/enabled state, and one undo transaction per drag.
- Fourteen new block types bring the library to **43**: Column, Row, Grid, Panel, Image, Checkbox, Number input, Password input, Separator, Heading, Expander, Spinner, Link button, and Text area.
- Container spacing, padding, grid columns, expansion, and viewport presets. Root free placement and the earlier flow layouts remain available. Viewport presets do not change the Linux export target.
- Visual Click, Change, Submit and Open rules for supported objects. Twelve actions cover text/value/visibility/enabled properties, variable writes, record insertion, clearing, screen navigation, notification, clipboard, and graph signals.
- Event, literal, object-value and variable-value sources. Actions run in displayed order; a failed action stops the remaining sequence. They share the runtime's bounded work queue.
- Typed Text, Value, Visible and Enabled property bindings, including two-way values for supported inputs. Programmatic binding refresh does not simulate user gestures.
- Named reusable component snapshots preserve a selected subtree, its internal connections, actions and bindings. Insertion creates independent instances with fresh identities. Updating the catalog does not change existing copies.
- Data workspace shows definitions and their object references. Resources lists embedded images and optional Python/Rust extensions.
- The two-screen Daybook starter demonstrates nested design, tasks, notes, settings, persisted variables, navigation, bindings and a component. Earlier templates remain available.

### Editing integrity and compatibility

- Project format **7** adds stable screen/object identities, hierarchy, sibling order, event rules, bindings and components. Formats **1–6** migrate on load; old editors cannot read format 7.
- Copy/paste and screen duplication remap internal targets. Deletion removes subtree objects and prunes references. Parent cycles, excessive nesting, duplicate IDs and incompatible bindings are rejected.
- Undo/redo preserves a selected object's identity when it survives the operation. Variable-removal checks include actions, bindings and component snapshots.
- Existing persistence, recovery, source export and code-execution consent remain available. Generated applications use the same hierarchy and event/binding runtime.
- English remains the default. New controls, dialogs, guides and release materials include Russian localization. AI assistance is disclosed prominently.

Validation of this release is recorded in [RELEASE_1.3.0_VALIDATION.md](docs/RELEASE_1.3.0_VALIDATION.md).

## 1.2.0

### Applications that remember their data

- Application variables with Text, Number, Boolean, List, and Object types, initial values, and optional persistence. Variables are shared across the application's tabs.
- A variable editor with typed validation and checks for references from blocks. Changing a definition does not replace existing saved values.
- Read variable emits at startup, after an accepted change, and on an incoming trigger. Write variable converts and validates input, commits it, and emits the accepted value.
- Boolean input accepts `true`/`false`, `Yes`/`No`, and `Да`/`Нет`, ignoring case and surrounding whitespace. Numeric truthiness and arbitrary words are rejected.
- Record list supports adding, editing, marking completion, filtering, and deleting records in a List variable. Incoming text adds a record; accepted changes emit the complete JSON array.
- Preview/debug data and generated-application data use separate storage namespaces. A stable project identity preserves data through saves, Save as, export, and rebuild. Copies retain the same identity.
- Private atomic writes, OS advisory locking, concurrent-change checks, bounded JSON, and read-only handling of corrupt or incompatible saved data. Removed definitions preserve their stored entries; capacity reductions preserve existing records.
- Starting a persistent preview of an unsaved project marks the project for saving and recovery, so its data identity is not silently lost when closing the editor.

### Named inputs and outputs

- Five new block types bring the total to **29**: Read variable, Write variable, Branch, Calculate, and Record list.
- Branch routes the original value through Yes or No using equality, substring, numeric, or empty-value comparisons. Invalid numeric input follows Error.
- Calculate has distinct A, B, and Run inputs. A/B remember finite numbers; only Run calculates. Invalid input clears the affected operand, and missing inputs or failed arithmetic use Error.
- Named ports appear on the canvas and in the connection picker. Multiple connections between the same blocks may use different port pairs; duplicate connections and cycles are rejected.
- Supported processing, code, delay, variable, and record blocks expose Error for explicit failure handling. Handled errors remain visible in the signal monitor.
- Copy, cut, paste, workflow duplication, validation, search, and graph arrangement preserve named connections and variable bindings. The monitor adds the `latched` stage for remembered calculation operands.
- Variable observers and asynchronous events share bounded execution chains, preventing indirect variable feedback from resetting processing limits.

### Templates, compatibility, and documentation

- Task planner, Remembered greeting, Price and quantity, and Number branches bring the gallery to **20 prepared templates plus an empty graph**. The four additions appear first; the editor starts with Task planner.
- Project format **6** stores variable definitions, the application-data identity, and named connection ports. Formats **1–5** remain readable, and legacy connection pairs are migrated. Preserve an original for earlier editors.
- Generated Rust applications and the tracked example use the same storage, record, and routing behavior as preview, with their own saved-data namespace.
- English remains the default. Russian translations, both help files, the workflow guide, package instructions, and release notes cover the new features. The AI-assistance disclosure remains prominent.
- Candidate verification is tracked in [the 1.2.0 validation record](docs/RELEASE_1.2.0_VALIDATION.md); previous release records retain their historical scope.

## 1.1.0

### Build and inspect useful tools

- A searchable start gallery with ten new working examples: Text toolbox, Tip calculator, Click counter, Session list, JSON inspector, Status dashboard, Progress controller, Delayed echo, Keyword gate, and Unit converter. The six earlier templates and an empty graph remain available.
- A block library grouped by purpose, with search across names and descriptions.
- Project search across graphs, text, movement groups, code, and dropdown options; matching results jump to their graph or block.
- A workflow outline with connection counts and event reachability.
- Static project checks for structural errors, block configuration, missing connections, unreachable branches, unused results, empty code, and useful configuration hints.
- Debug preview with a signal monitor, the latest 500 entries, and pause/clear controls. Pausing the log keeps the application running.

### Blocks and runtime

- Twelve new blocks bring the total to 24: Transform text, Format text, Math, Contains, Counter, Delay, Slider, Dropdown, Progress, Multiline input, JSON field, and List.
- Built-in text case/trim/reverse/statistics, `{value}` formatting, arithmetic, substring filtering, JSON Pointer selection, and delayed events.
- Counter supports a reserved `reset` input. List supports a Clear button and reserved `clear` input. These values ignore surrounding whitespace and ASCII case.
- Counter and List state belongs to the current preview/application session; it is not saved as live data in the project.
- Finite-number checks, visible branch errors, a 1 MiB signal limit, bounded lists, and at most 32 delayed events per graph.
- Exported applications use the same new block behavior and layout modes.

### Layout and graph editing

- Free placement, vertical flow, and horizontal flow per graph. Vertical order follows top/left positions; horizontal order follows left/top positions.
- Automatic graph arrangement and fit-to-view, with application layout preserved.
- Copy/cut/paste of a block or movement group with internal connections, distinct pasted group names, and undo support.
- Whole-workflow duplication and a destination dropdown for connecting blocks.
- Added shortcuts: Ctrl+F search, F4 project check, F8 debug preview, Ctrl+Shift+A arrange, Ctrl+0 fit, and canvas-focused Ctrl+C/X/V.

### Upgrade and release notes

- Project format 5 records block configuration and graph layout mode. Formats 1–4 remain readable; saving writes format 5. Preserve an original for older editors.
- English remains the default; Russian UI, project signal language, existing user content, recovery, and `.bak` saves are preserved.
- Updated English/Russian guides, built-in help, package instructions, and a detailed workflow reference. AI-assistance disclosure remains prominent.
- Release verification is recorded in [the 1.1.0 validation document](docs/RELEASE_1.1.0_VALIDATION.md); results from earlier releases are historical.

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
