# GitHub repository preparation — Forma 1.0.0

This record concerns the GitHub source package prepared on **2026-12-17**.
The original application test record is in [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md).

## Environment

Local validation uses Linux x86-64, Debian 13, GTK 4.18.6, Libadwaita 1.7.6,
and the exact Rust 1.100.1 toolchain pinned by `rust-toolchain.toml`.
The declared minimum Rust version is tested separately with Rust 1.92.0.
The GitHub workflows select Ubuntu 24.04 explicitly.

## Completed checks

- Root and example pass `cargo fmt --all -- --check` with the pinned formatter.
- Root and example pass `cargo +1.92.0 check --locked --all-targets` locally.
- CI and release workflow syntax passes actionlint 1.7.12.
- The release shell script passes `sh -n`.
- Official GitHub Actions are pinned to verified full commit IDs.
- Git ignore rules exclude build outputs and source-archive checksum metadata.

## Final local release gate

`sh scripts/build_release.sh` completed successfully with the pinned compiler and
a populated dependency cache. No check was skipped. It rebuilt both optimized
executables, ran the checks below, regenerated notices and produced the two ZIPs
with their checksum sidecars.

| Check | Result |
| --- | --- |
| Rust unit tests | 36 passed, 0 failed |
| Python tests | 18 passed: 9 launcher, 5 packaging, 4 notice-generator checks |
| Editor GUI workflows | English and Russian passed with the optimized editor |
| Generated applications | Both exports built and produced the expected Python/Rust results |
| Tracked example | Optimized executable passed its Python/Rust scenario |
| Reduced PATH | GUI and exported apps found Rust without its bin directory in their original PATH |
| CLI and diagnostics | Version 1.0.0; all 8 environment checks reported OK |
| Locked dependency notices | 67 package/version pairs verified across both manifests |
| Workflow lint | actionlint 1.7.12 passed for CI and release |
| Both archives | ZIP integrity, internal/external SHA-256, links, file modes and exclusions passed |
| Clean extracted source | All-targets Cargo check and notice verification passed |
| First Git staging | Exactly 199 intended files, including all 8 GitHub files; launchers retain executable modes |
| Extracted native bundle | Launcher prints Forma 1.0.0; its executables match the tested binaries |

The native bundle also retains the toolchain and GitHub configuration alongside
its source so the included release helper has all its inputs. The source bundle
contains the same project files without the two native executables.

After the native build gate, packaging-only validation added an assertion that
these rebuild inputs survive in the native bundle. All 18 Python checks were
rerun, both archives were rebuilt, and the extracted-source checks above passed.
The application source and tested executables were unchanged during this final
packaging check.

## GitHub and desktop limits

No remote repository was supplied for this preparation. GitHub-hosted workflows,
remote release creation and publishing have not been run. Workflow execution
results will appear in the repository's Actions tab after the first push.

The release workflow is configured to create a draft only after the build and
asset verification succeed. The maintainer publishes that draft deliberately.
The local sandbox does not allow creating a D-Bus socket, so the local fixture
runs without a session bus; GitHub runner workflows create their own D-Bus session.
The local Wayland fixture does not emulate physical input, desktop file portals
or a real Vanilla OS host-to-VSO launch. Those platform limits remain documented
in the application release record and installation guide.
