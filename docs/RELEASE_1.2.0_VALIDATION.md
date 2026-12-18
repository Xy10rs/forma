# Forma 1.2.0 — release validation

> **AI assistance disclosure:** Forma's own code, documentation, and release materials were written with the help of artificial intelligence (AI).

This record describes local checks of **Forma 1.2.0**. The optimized editor, tracked example, English and Russian workflows, generated applications, persistent data, native package contents, and actual AppImage runtime passed the checks below. Documentation and screenshots were finalized after the executable checks; final packaging preserves those tested executables. The release's checksum files identify the final archives. Hosted results and the exact published revision are available through [GitHub Actions](https://github.com/Xy10rs/forma/actions), the [1.2.0 tag](https://github.com/Xy10rs/forma/tree/v1.2.0), and the [release assets](https://github.com/Xy10rs/forma/releases/tag/v1.2.0).

Results from Forma 1.1.0 remain in [their historical record](RELEASE_1.1.0_VALIDATION.md).

## Local environment and commands

The local x86-64 Linux environment used Rust **1.100.1**, GCC **14.2.0**, Python **3.12.16**, GTK **4.18.6**, and Libadwaita **1.7.6**. Native packaging used `dpkg-deb` **1.22.22**, RPM/RPMBuild **4.20.1**, `readelf`, and `desktop-file-validate`. Native headers and libraries came from the prepared Debian sysroot. GUI checks used the repository's isolated headless Wayland fixture.

With the native tools configured as described in [CONTRIBUTING.md](../CONTRIBUTING.md) and [PACKAGES.md](PACKAGES.md), the full optimized release run used:

```sh
SOURCE_DATE_EPOCH=1797552000 CARGO_NET_OFFLINE=true FORMA_NATIVE_PACKAGES=1 \
  sh scripts/build_release.sh /path/to/release-output
```

The release script checks formatting in both source trees, builds optimized editor/example executables, runs Rust and Python tests, and exercises the packaged editor through the GUI/export fixture. GUI and generated-program processes receive a reduced desktop `PATH`. It also runs the shipped example in two persistence phases, regenerates dependency notices, and creates ZIP/DEB/RPM distributions.

Separate minimum-version checks passed for the editor and tracked example:

```sh
cargo +1.92.0 check --locked --offline --target-dir /path/to/msrv-target
cargo +1.92.0 check --locked --offline --manifest-path example/Cargo.toml \
  --target-dir /path/to/msrv-target
```

## Verification record

| Check | Recorded result | Scope |
| --- | --- | --- |
| Rust formatting and optimized compilation | Passed | Editor and tracked example with pinned Rust 1.100.1. |
| Rust unit tests | **85 passed, 0 failed** | Migration, typed variables, persistent storage, records, named routing, calculations, bounds, templates, editing, recovery, process control, tool discovery, and localization. |
| Python tests | **23 passed** | Launcher, archive contents, dependency notices, and AppImage-source tooling. The nine-test launcher subset also passed again in integration. |
| English and Russian editor workflows | Passed in both languages | `RELEASE WORKFLOW OK`, `WORKFLOW FEATURES OK`, `PERSISTENT DATA FEATURES OK`, `EDITOR DATA FEATURES OK`, `CUSTOMIZATION AND CODE OK`, and `SMOKE OK`. |
| Variables and Record list | Passed in the optimized GTK fixture | Add/edit/complete/delete, filters, shared views and tabs, restart persistence, Boolean conversion, saved defaults, corruption, conflicts, invalid saved records, capacity reduction, and read-only failure behavior. |
| Named ports and calculations | Passed | Actual canvas and inspector connections; Yes/No/Error; A/B/Run; distinct inputs from one source; invalid operand clearing; connection preservation during copy, paste, and serialization. |
| Project identity and compatibility | Passed | Formats 1–5 migrate to 6; legacy connection pairs; stable saved/exported data identity; recovery of a clean unsaved task planner after preview; separate preview and application data. |
| Generated applications | Passed for both editor languages | Source export and native build, followed by separate **write** and **read** process runs. Each run produced the persistent-data, workflow, and Python/Rust success markers. |
| Tracked example | Passed | Optimized example ran in separate write/read phases with persistence, workflow, and Python/Rust checks. All **ten** shared source modules match the editor byte for byte. |
| Rust 1.92 minimum supported version | Passed | Root and tracked-example checks, including the storage implementation's `File::try_lock` use. |
| Localization and documentation | Passed | **587 translation pairs**, including **131 additions**; unique keys, matching placeholders, direct translation calls and all 48 storage keys covered. English/Russian help and 69 local documentation links/anchors audited. Screenshots show the actual running 1.2 editor and task planner. |
| Dependency notices | Regenerated successfully | **67 package versions** from both lockfiles plus pinned Rust compiler information. |
| ZIP, Debian, and RPM artifacts | Contents and identity checks passed | Version/architecture, internal checksums, ELF dependencies and permissions, absence of private RPATH/RUNPATH, desktop entry/icon, launcher paths, ownership metadata, BUILD-INFO, source inclusion, and exact tested executable bytes. Source ZIP excludes compiled binaries and session/build caches. |
| Actual AppImage runtime | Passed through extract-and-run | Version output and extracted `AppRun`; full English/Russian GUI checks; native export/build; both generated applications in separate persistence write/read processes. Inherited `LD_LIBRARY_PATH` and `XDG_DATA_DIRS` were removed from AppImage runs. |
| AppImage native inventory | Coverage checked | **1,094 native files**, **106 binary packages**, **83 Debian source versions**, **7 runtime source components**, and **133 native notice files** in the inspected AppDir. The source-companion manifest identifies **304** source/recipe inputs and **142** original notices. |
| Hosted CI and publication | See hosted evidence | [CI and MSRV jobs](https://github.com/Xy10rs/forma/actions/workflows/ci.yml), [release workflow](https://github.com/Xy10rs/forma/actions/workflows/release.yml), and [published files](https://github.com/Xy10rs/forma/releases/tag/v1.2.0). |

## Executable identity and final packaging

The final documentation repack preserves these tested executable SHA-256 values:

```text
50858fc8e2ffe7cb39d2220dd91f7adfb8d66625b939d623b78fa447c37a6289  bin/forma-studio
eaffcc8e289e905dd4564aa6909693d028cc26c62fcc50a0a7ffba5f850722e6  example/forma_output
```

Native packages and the binary ZIP are extracted and compared against these executables. Source payloads are compared against the final checkout, and all internal checksums and distribution `.sha256` files are verified after repackaging.

The actual AppImage was tested before the final documentation repack. Its final executable, native-library, and runtime file identities are compared with that tested extraction; embedded project sources are compared with the final checkout. The matching source companion is assembled from the final bundle inventory. Archive paths, source/recipe input hashes, notices, embedded checksums, and exact agreement with the AppImage's inventory are checked before upload. This keeps the published corresponding sources tied to the shipped native libraries.

The source commit, hosted checks, and server-reported asset digests are recorded by GitHub rather than by a self-referential source hash inside the source archive. The published assets and checksum sidecars identify the final bytes.

## Behavior covered by the new checks

Storage tests exercise typed conversion, definitions, safe identities and paths, private atomic writes, advisory-lock contention and release, concurrent file changes, invalid JSON and duplicate keys, removed definitions, byte limits, and record validation. A failed save leaves accepted in-memory values and disk contents unchanged. Locks use `File::try_lock`; process exit releases the OS lock while the permanent sidecar can remain.

Engine tests cover format-6 migration, legacy connection pairs, port validation, cycles, independent A/B/Run deliveries, calculation ordering and missing/invalid operands, Yes/No/Error routing, variable references, copy/paste, and bounded signal processing. Invalid numeric input clears the affected operand. Variable feedback shares the resumed-event budget, and work is split across bounded GUI event-loop slices.

GUI checks exercise the actual variable editor, validation before edits, undo/redo, stable variable definitions, binding selection, named canvas-port hit testing, record controls, preview restart, observed changes across tabs, and read-only failure handling. They also verify that reducing a record limit preserves existing rows and still permits editing and deletion. Malformed saved records disable data changes before startup blocks can write.

Export checks use separate operating-system processes to write and read records, rather than relying on state retained in the editor. The generated runtime and checked-in example run the same persistence, workflow, Python, and Rust assertions. The editor's preview namespace is isolated from generated application data.

Existing project recovery, process limits, code timeouts, shutdown, source export, appearance, and desktop-style tool-discovery checks remain part of the release suite.

## Practical limits of this evidence

The headless GTK fixture exercises application behavior without a physical desktop. It does not establish complete physical mouse/keyboard behavior, file portals, notification services, graphics drivers, or FUSE mounting compatibility on every target system. AppImage checks used extract-and-run.

Package extraction and payload verification are distinct from a full package-manager installation on Debian or Fedora. Packages target the dependency baselines documented in [PACKAGES.md](PACKAGES.md). The AppImage's tested library inventory and corresponding sources must remain consistent when either archive is rebuilt.

Project checks are static and do not execute user code. Persistent variables and Record lists retain the documented type and size limits. Counter, ordinary List, and nonpersistent variables remain session-only. Forma 1.2 saves format 6; earlier editors require an original project.
