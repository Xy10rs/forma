# Forma 1.3.0 validation record

This record covers the actual Forma 1.3.0 implementation and release checks. Earlier evidence remains in [RELEASE_1.2.0_VALIDATION.md](RELEASE_1.2.0_VALIDATION.md). Hosted results and publication are available through the [CI workflow](https://github.com/Xy10rs/forma/actions/workflows/ci.yml), [release workflow](https://github.com/Xy10rs/forma/actions/workflows/release.yml), and [release assets](https://github.com/Xy10rs/forma/releases/tag/v1.3.0).

## Environment and commands

The local x86-64 Linux build used pinned Rust **1.100.1**, the prepared GTK **4.18.6** and Libadwaita **1.7.6** sysroot, a C compiler/linker, Python, and native DEB/RPM packaging tools. The automated GUI fixture supplies an isolated headless Wayland display. Cargo dependencies were available offline.

```sh
SOURCE_DATE_EPOCH=1797552000 CARGO_NET_OFFLINE=true FORMA_NATIVE_PACKAGES=1 \
  sh scripts/build_release.sh /path/to/release-output
```

This command completed successfully. It checks formatting, builds optimized editor and example executables, runs Rust and Python tests, tests the editor in English and Russian with a reduced desktop PATH, exports and builds applications, tests persistence in separate processes, regenerates dependency notices, and creates ZIP/source/DEB/RPM assets.

Separate minimum-version checks also passed:

```sh
cargo +1.92.0 check --locked --offline --target-dir /path/to/msrv-target
cargo +1.92.0 check --locked --offline --manifest-path example/Cargo.toml \
  --target-dir /path/to/msrv-target
```

## Recorded results

| Check | Result | Scope |
| --- | --- | --- |
| Formatting and optimized builds | Passed | Root and tracked example with pinned Rust 1.100.1. |
| Rust unit tests | **98 passed; 0 failed** | Format migration, identities, hierarchy, copy/paste, components, actions, bindings, data, graph execution, templates, storage, recovery, process limits and tool discovery. |
| Python tests | **23 passed** | Launcher, source/binary packaging, dependency notices and AppImage corresponding-source tooling. The nine-test launcher subset also passed in integration. |
| English and Russian optimized editor | Passed in both languages | All ten editor success markers, including Designer, Inspector, Studio Runtime and Daybook. No GTK warnings, critical messages or Rust panics were present in this release log. |
| Generated application processes | Passed | Each editor language produced a source export and native build, then separate write/read processes. Persistence, graph startup, custom Python/Rust and studio-runtime checks passed. |
| Tracked example | Passed | Optimized example passed both persistence phases, workflow startup, Python/Rust and studio-runtime assertions. All **11** shared source modules match the editor byte for byte. |
| Rust 1.92 minimum | Passed | Root and tracked example compile checks. |
| Native archives and package payloads | Passed | Binary ZIP 253 files; source ZIP 251 files; DEB and RPM 185 payload files each. Exact source/docs/examples, checksums, normalized modes, metadata/dependencies, both tested ELF hashes and absence of private RPATH verified. |
| Actual AppImage runtime | Passed through extract-and-run | English and Russian each produced all ten editor markers. Both generated applications passed separate write/read persistence, Python/Rust, graph and studio-runtime checks. Inherited library paths were removed; no GTK/Gdk/GLib warnings, criticals or panics occurred. |
| AppImage corresponding sources | Passed | 1,094 native files from 106 packages; 83 Debian source versions, 7 runtime components, 133 native notice files and 142 original source notices. All 304 pinned source/recipe artifacts were verified. Companion: 536 files and 535 internal checksums. |
| Documentation and examples | Prepared and inspected | English/Russian guides; 763 translation pairs; actual GTK screenshots; English/Russian format-7 Daybook JSON parsed successfully. Each Daybook has two screens, 44 objects, two graph links, 12 event rules, seven property bindings and one saved component. |
| Dependency notices | Regenerated | 67 package versions from the two lockfiles, with pinned compiler information and original license/notice files. |
| Hosted checks and publication | Recorded by GitHub | The linked workflow runs and published asset digests identify the source commit and final uploaded bytes. |

The ten editor markers are `RELEASE WORKFLOW OK`, `WORKFLOW FEATURES OK`, `PERSISTENT DATA FEATURES OK`, `EDITOR DATA FEATURES OK`, `DESIGN WORKSPACE FEATURES OK`, `STUDIO INSPECTOR OK`, `STUDIO RUNTIME OK`, `STUDIO DEMO FEATURES OK`, `CUSTOMIZATION AND CODE OK` and `SMOKE OK`. The full release run contains two complete editor sets, eight studio-runtime completions, and three independent write/read pairs across generated and tracked applications.

## New behavior exercised

Model tests migrate formats 1–6 to 7 and reject duplicate or missing identities, invalid targets, parent cycles, excessive depth and incompatible bindings. They verify atomic failure at limits, subtree and screen deletion, variable-reference tracking, component snapshot independence, and remapping of internal references when objects or whole screens are copied. Component objects count toward the project limit.

Designer checks operate actual GTK controls: selection in the tree and preview, switching workspaces, parent changes, sibling order, adding elements, subtree deletion, Undo/Redo, property rendering, save/load, viewport changes and one history transaction per drag. Reordering preserves graph indices and connections. A recursive GTK dropdown notification discovered by this test was fixed by retaining unchanged option models and ignoring the current parent. The global screen selector uses equivalent same-value guards.

Inspector checks add a visual action through its real dialog, leave the project unchanged before Save, undo/redo the result, bind a text input and a visibility property, save a component and insert an independent copy with remapped internal action targets. The shared screen selector is exercised without recursively rebuilding its selection model.

Runtime checks verify nested GTK parents, new controls, typed property hydration, Boolean and numeric two-way values, cross-screen observers, navigation and Open events. Invalid numeric ranges are rejected before a bound value is written. Ordered action failure stops subsequent clearing or navigation. Persistence tests include failed writes, conflicting instances, preservation of accepted records, and separate preview/application namespaces. Binding refresh does not simulate user gestures. Multiline input changes are coalesced after the GTK edit completes to avoid reentrant TextBuffer mutation. Event/action loops share bounded work and are cancelled when the window closes.

Daybook checks exercise task insertion from its button and Submit, clear-after-success, rejection of a blank task, profile/number synchronization across screens, visibility settings, notes autosave and clearing, navigation, a toggled guide, reset behavior, restart persistence and the Read variable → Format → Text summary. The initial English and Russian examples contain editable definitions and sample values; no personal runtime data is packaged.

## Tested executable identity

The optimized executables have these SHA-256 values:

```text
e3446828421f256c06af1079de9495b3b3ed9641822de18f81ca541123e29ba3  bin/forma-studio
09960c0cbc1abbd526ba94c54d7bf4a1e1e40f5c18ab91d61632ec6e9c8173de  example/forma_output
```

Documentation and screenshots can be repackaged without recompiling these executables. Final ZIP/native payload audits compare their bytes with the tested files and compare source, guides and examples with the final checkout. AppImage final audits compare executable, native-library and runtime identities with the tested extraction. The independent inventory audit covers 251 embedded source files and 1,382 AppDir entries. Its native closure is byte-for-byte unchanged from the tested 1.2 bundle and requires host glibc 2.39 or newer. Its corresponding-source archive matches the bundle inventory exactly. Every distribution has a SHA-256 sidecar.

The final source commit and server-reported asset digests live in GitHub, avoiding a self-referential commit hash inside an archive of that same source.

## Practical limits

Headless GTK tests do not establish complete physical mouse/keyboard, portal, notification-service, graphics-driver or FUSE-mount compatibility on every distribution. AppImage execution uses extract-and-run. DEB/RPM metadata and extraction checks are distinct from a complete package-manager installation on each target system.

Component instances in this release are independent snapshots. Desktop/tablet/phone design viewports help inspect widths; the runtime and exported programs remain Linux GTK applications. General database tables, an HTTP request builder, and visual reusable functions are not part of this release. Format 7 requires Forma 1.3 or later to reopen a saved project; an original copy is needed by older editors.
