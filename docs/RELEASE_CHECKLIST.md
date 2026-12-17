# Forma 1.0.0 — release validation

Release record: **2026-12-17**. This document records checks actually performed on the 1.0.0 source and packaged binary. Target-desktop checks that need a real Vanilla OS session remain listed separately.

## Validation environment

| Item | Environment |
| --- | --- |
| Architecture | Linux x86-64 |
| Distribution | Debian 13 build and test workspace |
| Rust / Cargo | 1.100.1 |
| C compiler | GCC 14.2.0 |
| GTK / Libadwaita | 4.18.6 / 1.7.6 |
| GTK rendering | Minimal local Wayland fixture, Cairo renderer |
| VSO routing | Mocked VSO command; no real Vanilla host available |

## Automated results

| Check | Command or scenario | Result |
| --- | --- | --- |
| Rust logic tests | `cargo test --locked --offline` | **36 passed**, 0 failed |
| Native release build | `cargo build --release --locked --offline --jobs 2` | Passed, optimized and stripped binary |
| Launcher and desktop installer | `python3 tests/test_launcher.py` | **9 passed**, including real `gio launch` with a special-character path |
| Both interface languages | `FORMA_TEST_PATH=/usr/bin:/bin CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 sh tests/check.sh` | English and Russian passed |
| Editor release workflow | `verify_release` inside the GTK fixture | Passed: save/backup, autosave, reopen-after-save, duplicate/undo, cancel, recovery lease/restore, code consent, preferences, file startup |
| Appearance and code | Editor GTK scenario | Passed: layout apply/cancel, custom style/image rendering, Python and Rust input/output |
| Generated applications | Both smoke exports | Passed: independent executable renders and Python/Rust produce expected output |
| Packaged optimized editor | Extracted into a path containing spaces; public launcher with `--native --language en example/project.json` | Full GTK release, customization and export/build scenario passed |
| Bundled example executable | Extracted `example/forma_output`, original `PATH=/usr/bin:/bin` | Python/Rust output scenario passed |
| CLI | Packaged `--version`, `--help`; source CLI parser tests | Correct version/options; invalid language returns status 2 |
| Healthy diagnostics | `./forma --doctor` in the build environment | 8 OK checks; status 0 |
| Missing-tool diagnostics | Native `--doctor` with an empty tool search path | Missing `cc`/`pkg-config` reported; status 1 and environment advice |
| ELF inspection | `readelf -d` and `ldd -r` on editor and example | No RPATH/RUNPATH; libraries resolve without undefined symbols in the test environment |
| Archive | ZIP integrity, single root, permissions, manifest hashes, exclusions | Passed |
| Dependency notices | 67 resolved package/version pairs; 120 original notice files | All included notice hashes and local references checked |

The reduced-PATH run intentionally omits Rust's bin directory from the initial desktop-style PATH. Rust remains installed under CARGO_HOME; both the editor and generated applications discover it there.

## Data integrity and editing coverage

- [x] Manual overwrite preserves the exact previous bytes in `.bak`; export/recovery does not replace that manual backup.
- [x] Invalid or oversized project writes preserve the previously saved project.
- [x] Symlink write destinations are rejected; backup failure leaves the main file unchanged.
- [x] The project reader checks the 32 MiB limit before parsing and also bounds the actual read. The complete recovery envelope has the same limit.
- [x] Temporary writes are private, flushed before replacement and cleaned on failure; storage tests cover permissions and cleanup.
- [x] Preferences retain ten unique recent paths; missing/corrupt preferences have safe defaults.
- [x] Formats 1–3 migrate to format 4 while preserving user text and Russian signal semantics. Format 4 supports `en` and `ru`; invalid values are rejected.
- [x] Model tests cover graph connections, cycles, grouping, legacy layout, style validation and resource limits.
- [x] Reopening the current project after choosing Save reads the newly saved contents rather than an older snapshot.
- [x] Cancel leaves the dirty project in place and does not execute the pending navigation callback.
- [x] A held filesystem lease excludes a live recovery record; after release, restoration keeps the project dirty until explicitly saved.
- [x] Recovery uses unique session filenames and file locks instead of assuming host/VSO process IDs share a namespace.
- [x] New-project defaults and template signal values follow the selected language; user-authored labels and code are not translated.
- [x] Language preference persists; Light and Dark theme changes persist. The System selection maps to Libadwaita's default system policy; appearance under a real desktop theme remains a target check.
- [x] Duplicate/undo, layout apply/cancel, styles, embedded images, preview and export/build are exercised through GTK objects and actions.
- [x] Preview/Run consent callbacks are tested for Cancel and Accept. The code editor's Test code button is a separate explicit action with an execution notice; it does not show another trust dialog.
- [x] Process supervision tests cover nonzero exit status, exact combined stdout/stderr budgets, timeouts, descendant cleanup and concurrent application shutdown.
- [x] A source review confirms Delete is scoped to the canvas and the close/new/open save continuations run only after successful saves. Physical shortcut and pointer input is not simulated by this fixture.

## Packaged files

- [x] Single `Forma-1.0.0-linux-x86_64/` root.
- [x] Public `forma` launcher, `bin/forma-studio`, installer/uninstaller and launcher script have executable permissions.
- [x] Sources, locked dependencies, tests, scripts, icon, English and Russian documentation, MIT license and dependency notices are included.
- [x] `example/` contains a current English format-4 project, exported source and the verified executable.
- [x] Editor and appearance screenshots show the current English interface.
- [x] `SHA256SUMS` covers all included files except the checksum manifest itself.
- [x] Build caches, diagnostic logs, temporary exports, recovery records, preferences and generated fixture frames are excluded.
- [x] Archive paths, file modes and checksum contents were checked after extraction.

## Target-desktop checks and remaining limits

These checks require a real target session and were **not performed** in this workspace:

- [ ] Automatic host-to-VSO startup on a physical Vanilla OS 3 installation.
- [ ] The newly packaged binary and all development tools together inside a target VSO subsystem.
- [ ] The installed menu entry in the target desktop's application launcher.
- [ ] Native file chooser portals, notification service, clipboard integration and physical keyboard/mouse interaction.
- [ ] System-theme appearance and runtime-library compatibility on distributions other than the tested Debian environment.

The automatic host-to-VSO launcher has not been exercised on a real Vanilla OS host in this validation environment. Mocked routing tests establish environment selection and argument handling only.

The Wayland fixture has no input devices and is not a full desktop. It tests GTK object behavior, rendering and application workflows, not file chooser portals or desktop services. The source enables GTK API 4.6, but the prebuilt executable uses the release environment's system libraries; rebuilding from source may be needed on an older distribution.

## Release decision

The automated editor, data, build/export, launcher, packaged-binary and bundled-example checks passed. The archive is ready for Linux x86-64 distribution with the target-specific limits above documented. No real-Vanilla-host compatibility claim is implied by the mocked VSO checks.

## GitHub repository preparation

The GitHub source package adds repository documentation, CI, packaging tests and a tagged draft-release workflow. The results above describe the original local 1.0.0 application validation; they do not assert that a GitHub-hosted workflow has run. New local repository-preparation checks are recorded in `docs/GITHUB_VALIDATION.md`. GitHub CI results become available after the repository is pushed.
