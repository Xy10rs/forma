# Forma 1.1.0 — release validation

> **AI assistance disclosure:** Forma's own code, documentation, and release materials were written with the help of artificial intelligence (AI).

This record describes local checks of **Forma 1.1.0**. The optimized application, tracked example, English and Russian editor workflows, generated applications, native packages, and actual AppImage runtime passed the checks below. Documentation was finalized after the executable checks; packaging preserves the tested executables. Checksums accompanying the release identify the final archives. Hosted results and the exact published revision are available through [GitHub Actions](https://github.com/Xy10rs/forma/actions), the [1.1.0 tag](https://github.com/Xy10rs/forma/tree/v1.1.0), and the [release assets](https://github.com/Xy10rs/forma/releases/tag/v1.1.0).

## Local environment and commands

The local x86-64 Linux environment used Rust **1.100.1**, GCC **14.2.0**, Python **3.12.16**, GTK **4.18.6**, and Libadwaita **1.7.6**. Native packaging tools included `dpkg-deb`, RPM/RPMBuild, `readelf`, and `desktop-file-validate`. Native headers and libraries came from the prepared Debian sysroot. GUI checks used the repository's headless Wayland fixture.

With the native development tools configured as described in [CONTRIBUTING.md](../CONTRIBUTING.md) and [PACKAGES.md](PACKAGES.md), the full run used:

```sh
CARGO_NET_OFFLINE=true FORMA_NATIVE_PACKAGES=1 \
  sh scripts/build_release.sh /path/to/release-output
```

The release script checks both source trees with `cargo fmt`, builds optimized editor and example binaries, runs the Python suite and `tests/check.sh`, exercises the shipped example, regenerates dependency notices, and creates ZIP/DEB/RPM packages. Its GUI checks exercise the optimized editor that is packaged, including export and native builds with a reduced desktop `PATH`.

Separate minimum-version checks passed with:

```sh
cargo +1.92.0 check --locked --offline --target-dir /path/to/msrv-target
cargo +1.92.0 check --locked --offline --manifest-path example/Cargo.toml \
  --target-dir /path/to/msrv-target
```

## Verification record

| Check | Recorded result | Scope |
| --- | --- | --- |
| Rust formatting and optimized compilation | Passed | Root and tracked example; pinned Rust 1.100.1. |
| Rust unit tests | **61 passed, 0 failed** | Includes new block semantics, limits, format migration, templates, graph operations, recovery, tool discovery, and localization. |
| Python tests | **23 passed** | Launcher, archive contents, dependency notices, and AppImage-source tooling. The launcher subset also passed within the integration run. |
| English and Russian editor workflows | Passed in both languages | `RELEASE WORKFLOW OK`, `WORKFLOW FEATURES OK`, `CUSTOMIZATION AND CODE OK`, and `SMOKE OK`. |
| New workflows and editing tools | Passed in the GTK fixture | Gallery filtering/creation, copy/paste and undo, drag cancellation, arrangement and workflow duplication, imported dropdown options, vertical-flow preview, new widgets, and signal trace emission/lifetime. |
| Project compatibility | Passed | Format-5 round trips, validation of new settings, and default/migration handling for older projects; original user text and project language are preserved. |
| Generated applications | Passed for both editor languages | Source export, native build, `EXPORTED WORKFLOWS OK`, and `EXPORTED PYTHON AND RUST OK`. |
| Tracked example | Passed | Optimized build and the same workflow/custom-code startup markers. All seven shared source modules match the editor's versions byte for byte. |
| Rust 1.92 minimum supported version | Passed | Root check and separate tracked-example check. |
| Dependency notices | Regenerated successfully | **67 package versions** from both lockfiles, plus the pinned Rust compiler information. |
| ZIP, Debian, and RPM artifacts | Packaging and startup checks passed | Native metadata, ELF dependencies, desktop entry, staged startup, and version output checked. The final documentation repack uses the same tested executables; archive hashes are distributed as sidecars. |
| AppImage runtime | Passed through actual extract-and-run | Version output, editor GUI, all workflow/customization markers, native export/build, and execution of the exported workflow/Python/Rust application. Inherited LD_LIBRARY_PATH and XDG_DATA_DIRS were removed for the AppImage GUI check. |
| AppImage native/source inventory | Exact coverage verified | 1,094 native files, 106 binary packages, 83 Debian source versions, 7 runtime source components, and 132 AppDir license notices. All 304 pinned source/recipe inputs are available with verified sizes and hashes. The companion archive is generated with embedded checksums from this inventory. |
| Hosted CI and publication | See linked hosted evidence | [CI runs](https://github.com/Xy10rs/forma/actions/workflows/ci.yml), [release workflow](https://github.com/Xy10rs/forma/actions/workflows/release.yml), and [published files](https://github.com/Xy10rs/forma/releases/tag/v1.1.0). |

## Executable identity and final packaging

The documentation-only repack must preserve these tested executable SHA-256 values:

```text
3f6bd0d4cf8532dda9a262c9891c147e810aa295356cbededea266d7a67330e2  bin/forma-studio
d7c6a2638d445575d2ad7d637dd9b603df16f3e65d66ec196726192b132aaf12  example/forma_output
```

AppImage native-library hashes and runtime entries are compared with the verified extraction after the final repack. Its source companion is assembled from the final bundle inventory; SHA-256 and archive checks are mandatory before upload. The source commit, hosted checks, and server-reported asset digests are recorded by GitHub, rather than by a self-referential hash inside the source archive.

## Behavior covered by the tests

The new engine tests cover Unicode text transformations and repeated `{value}` substitution; numeric errors, division by zero, and overflow; case-sensitive filtering without altering passed input; JSON Pointer arrays, escaped keys, and missing fields; Counter session/reset behavior; delayed events retaining their original values; port direction and cycle checks; and signal/format/fan-out memory bounds.

Workflow and template tests check the advertised text and calculator results, no-code template portability, language-owned labels, internal-link preservation when copying groups, atomic rejection of invalid or oversized fragments, deterministic arrangement that preserves the application's layout, long-chain wrapping, arrangement capacity, Unicode search, and diagnostics attached to the relevant block. The GTK fixture additionally exercises the actual editor controls and running previews.

Existing recovery, process, and toolchain tests remain part of the same suite. They cover saving and backups, corrupted or oversized project handling, desktop-style tool lookup, output limits, timeouts, and process shutdown behavior.

## Practical limits of this evidence

The automated GTK fixture exercises application behavior without a physical desktop. It does not establish full physical-input, native-file-portal, notification-service, graphics-driver, or FUSE compatibility on every target system.

The graph checker is static: it detects structure and configuration problems without running user code. Preview tests exercise actual values and events. Neither alone proves every project a user may create will behave correctly.

Native packages target the documented Debian/Fedora dependency baseline. Package extraction and staged startup are distinct from a complete package-manager installation on a target distribution. AppImage runtime libraries and their corresponding source inventory must match; rebuilding with a different library set requires a fresh coverage check.

Counter, List, and preview state are intentionally session-only. Forma 1.1 reads project formats 1–4 and saves format 5; older editors require an original file rather than a saved format-5 file.

Historical evidence remains in [the 1.0 application record](RELEASE_CHECKLIST.md), [repository preparation](GITHUB_VALIDATION.md), and [the 1.0 package record](PACKAGING_VALIDATION.md). Their results are not presented as new 1.1.0 checks.
