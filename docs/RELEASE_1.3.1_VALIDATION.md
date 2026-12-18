# Forma 1.3.1 validation

> **AI assistance disclosure:** Forma's code, documentation, and release materials were written with the help of artificial intelligence (AI).

This record covers first-launch language selection, an interface tour, strict one-time automatic onboarding, Settings-only replay, and the binary ZIP Rust toolchain correction. The project format remains 7 and the source MSRV remains Rust 1.92.

## Application gates

The isolated Linux x86-64 build environment used Rust/Cargo **1.100.1**, GCC **14.2.0**, GTK **4.18.6** and Libadwaita **1.7.6** from verified Debian 13 package archives. The editor and tracked example were rebuilt in release mode. GUI checks used the repository's isolated Wayland fixture.

| Gate | Observed result |
| --- | --- |
| Root and example Rust formatting | Passed. |
| Rust unit tests | **106 passed**, zero failures or ignored tests. |
| Python helper tests | **27 passed**, including actual rustup selection tests. |
| Optimized editor, Russian and English | Both completed every onboarding, release-workflow, workflow, data, design, inspector, runtime, demo and customization gate, ending with `SMOKE OK`. |
| Generated applications | Both language exports built; each passed custom Python/Rust, studio runtime and persistent-data checks in separate write/read processes. |
| Tracked example | Rebuilt and passed the same write/read persistence, workflow, runtime and custom-code checks. |
| Rust MSRV | Rust **1.92.0** checked all root and example targets with `--locked --all-targets --offline`; both passed. |
| Dependency notices | Regenerated for **67 package versions**, using both lockfiles and the release compiler. |

The release gate exercised the optimized binaries that are packaged. Across the two exports and the tracked example, the log contains three successful persistence-write processes, three successful persistence-read processes and six successful Python/Rust checks. Existing unused/dead-code warnings remain; no test failed.

The initial end-to-end build reached native packaging and correctly rejected a new direct dependency on `libgraphene-1.0.so.0`. The tour uses Graphene to locate interface highlights. Debian and RPM metadata were corrected, and native packaging was rerun successfully. Rust source and already verified executables were unchanged by that metadata correction.

## First-launch behavior

Unit and real GTK checks cover:

- Saving the consumed first-launch marker before the welcome window appears.
- Closing without choosing, skipping, finishing and interrupting onboarding without a later automatic replay.
- Legacy preference migration, damaged existing preferences, preserved language/theme/recent files, and failed writes.
- Simultaneous first launches: a filesystem lock allows exactly one caller to claim the welcome.
- Choosing the language through the actual welcome dropdown and buttons before creating the starter/editor; explicit overrides seed the picker.
- Supplied project preservation and deferred tour display until startup/recovery handling completes.
- All eight real highlights, Back/Next/Skip/Finish, progress, Settings-only replay and repeated replay activation.
- Preserving project contents, selected object, unfinished connection, undo/redo, saved snapshot, path and code-trust state; restoring the original workspace and control sensitivity.
- Keeping standard window controls available and preserving the ordinary unsaved-work confirmation when the editor closes during the tour.

An additional ordinary GUI launch with `FORMA_TEST` unset showed the welcome after persisting its marker. After deliberately interrupting that process, a second ordinary launch opened the editor directly with no welcome or tour. Actual `--help`, `--version` and `--doctor` calls against a fresh profile created no onboarding settings.

English and Russian welcome windows and wide/narrow tour layouts were visually inspected. Controls and text fitted, and the highlight matched the intended interface area. The tour does not execute preview, build or custom project code.

## Frozen executable identities

```text
fc68b227bd67f4945d88e3bdc44b4de2b441678db41cdf056a0215f4dc9140ad  bin/forma-studio
758915a6ec1df533ec04301a3ce962568d563aefbf017df4d55fe5741a1dc71e  example/forma_output
```

## Debian and RPM

Both candidates were extracted without installing them on the host. Their **188 regular payload files** matched byte-for-byte, including both exact executable hashes above. Executable/directory modes were `0755`, other files `0644`. The extracted application launcher in each package returned `Forma 1.3.1` without creating settings.

Package metadata identifies `forma 1.3.1-1` for Debian `amd64` and RPM `x86_64`. Graphene is declared as `libgraphene-1.0-0 (>= 1.10.8)` in DEB and `graphene >= 1.10.8` plus its ELF soname in RPM. The conservative package floors remain glibc 2.41, GTK 4.18, Libadwaita 1.7, GLib 2.84 and Cairo 1.18, with Graphene now explicit.

Each installed example contains `rust-toolchain.release.toml`; neither payload contains an active rustup pin. Desktop entry validation, ELF validation, RPM digests and declared dependency checks passed. Documentation-only final repackaging preserves these executable identities and package requirements.

## AppImage

The actual 1.3.1 AppImage returned `Forma 1.3.1` through `--appimage-extract-and-run --version`; its extracted `AppRun` returned the same version. Its editor hash matches the frozen executable above.

The native closure remains **106 binary packages and 1,094 native files**, all matching the verified pinned inventory. The minimum host glibc computed from bundled ELF files is **2.39**. The new direct Graphene reference uses a library already present in that closure.

Six actual AppImage capture runs covered English/Russian welcome screens, the first tour step and the object-tree step in a narrow window. Host overrides for `LD_LIBRARY_PATH`, GSettings, Pixbuf, Fontconfig and `XDG_DATA_DIRS` were removed, and PATH contained only host system directories. All six completed with empty warning/error logs. Independent visual review found no clipped controls/text or misplaced highlights in those views. Full eight-step navigation was covered by the optimized editor gates above.

Native source inputs comprise **83 Debian source versions**, **304 source/recipe artifacts** and **142 notice files**. Every cached input was verified by size and SHA-256, the Debian source sets were checked against their `.dsc` records, and source coverage exactly matched the generated native bundle manifest. The AppImage tools and runtime are pinned by SHA-256 in `packaging/appimage/tools.json`.

## Rust toolchain packaging

The original 1.3.0 ZIP failure was reproduced with real rustup in isolated homes and with automatic downloads disabled. The old active pin failed; the inactive binary-bundle pin allowed the normal default and explicit environment/directory overrides, including nested generated-application directories. Source archives retain their active release pin. Fixtures prove actual rustup selection rather than application compilation; compilation is separately covered above. [The regression record](TOOLCHAIN_PACKAGING_VALIDATION.md) preserves the reproduction and earlier successful hosted packaging-fix run.

Final distributions have individual SHA-256 sidecars. Binary/source ZIPs also have internal checksum manifests and preserve executable modes. Their archive paths distinguish the inactive binary pin from the canonical source pin, and exclude build caches and user settings/data.

## Scope and limitations

These results establish application behavior and packaging in the available Linux environment. They do not establish installation on every Debian/Fedora system, physical desktop/GPU coverage, portal integration or arbitrary graphics-driver support. The release RPM is a project-provided package, not a Fedora repository package. User projects and saved application data remain outside release payloads.

The local Wayland fixture did not require a session D-Bus daemon. Starting an additional D-Bus daemon was unavailable in this execution environment, so desktop service integration is outside these local checks. Hosted status for the exact source commit is available in [GitHub Actions](https://github.com/Xy10rs/forma/actions); release availability and final asset digests are available on [the 1.3.1 release](https://github.com/Xy10rs/forma/releases/tag/v1.3.1).
