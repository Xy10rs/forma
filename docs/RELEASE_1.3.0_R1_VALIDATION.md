# Forma 1.3.0 binary ZIP packaging correction

This packaging revision addresses an active release-toolchain pin in the original binary ZIP. The application version remains 1.3.0. No Rust source, project format, dependency lockfile or executable is changed by this correction.

## Reproduced problem

The original binary ZIP includes `rust-toolchain.toml` at its root with channel `1.100.1`. The launcher preserves the caller's working directory, so rustup can select that pin while Forma checks its build tools or builds an application below the extracted folder. A user with a compatible installed default Rust toolchain then receives `toolchain '1.100.1-x86_64-unknown-linux-gnu' is not installed`. Rust/Cargo 1.92 or newer is supported by the application; the exact release compiler is a separate reproducibility choice.

## Correction

- Binary ZIPs keep the exact pin bytes as `rust-toolchain.release.toml`, an inactive filename.
- Source ZIPs and the Git checkout retain the canonical active pin.
- The release rebuild helper explicitly selects the stored release compiler from either source or binary-bundle layout.
- Repacking a binary bundle produces the same binary archive; packaging its sources restores the canonical pin in the source archive without activating one in the input bundle.
- Internal checksum manifests name the final archived paths.
- New native-package staging uses the inactive filename for its included example. Previously published native packages are not replaced by this ZIP correction.

## Checks performed

All **27 Python tests passed**, including launcher, package, notice, AppImage source-inventory and two real-rustup selection regressions. Shell syntax for the release helper passed.

The rustup regression used the official rustup 1.29.4 executable, verified against its published SHA-256. Tests use isolated `RUSTUP_HOME` and `CARGO_HOME`, remove inherited `RUSTUP_TOOLCHAIN`, disable automatic downloads, and link harmless fixture toolchains. They check the extracted binary root and a nested generated-application directory, plus explicit environment and directory overrides. The original packager reproduced the missing-1.100.1 failure; the corrected packager passed. These tests establish actual rustup selection behavior; the fixture Cargo and compiler scripts do not compile an application.

Additional focused checks confirmed that the real release helper reads either pin filename and that native payload staging places the example pin under its inactive name. These checks used stubs for compiler/build dependencies and external native-package probes; no fresh full native-package installation is claimed.

The corrected ZIP reuses the exact editor and example executables from the published original archive. Their earlier application checks are recorded in [the 1.3.0 validation record](RELEASE_1.3.0_VALIDATION.md). The original downloaded ZIP and its internal checksums were verified before reuse:

```text
9146c165c681dcdec5ab779e5440470565d6f247bd489ed369f13653a5046cac  Forma-1.3.0-linux-x86_64.zip
e3446828421f256c06af1079de9495b3b3ed9641822de18f81ca541123e29ba3  bin/forma-studio
09960c0cbc1abbd526ba94c54d7bf4a1e1e40f5c18ab91d61632ec6e9c8173de  example/forma_output
```

The revision is named `Forma-1.3.0-linux-x86_64-r1.zip` and receives its own `.sha256` sidecar. Its final archive digest belongs in that sidecar and the release asset metadata. The original v1.3.0 tag and assets are preserved. Extract the corrected ZIP into a new folder, or apply the documented rename in the existing binary bundle; merging an extraction into an older directory can leave the old active pin behind.

Hosted checks and the publication state are available through [GitHub Actions](https://github.com/Xy10rs/forma/actions) and [the 1.3.0 release](https://github.com/Xy10rs/forma/releases/tag/v1.3.0).
