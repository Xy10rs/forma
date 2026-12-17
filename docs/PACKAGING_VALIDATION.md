# Forma 1.0.0 packaging validation

Validation date: **2026-12-17 (UTC)**.

> Forma's own code, documentation, and release materials were written with AI assistance. Test results describe checks that were actually run; they do not imply that every desktop configuration has been exercised.

## Application and hosted CI

The existing optimized editor and example executables were retained for this packaging change. The earlier application validation includes 36 Rust tests, 18 Python tests and English/Russian GUI, custom-code and export scenarios. [CI run 50185784616](https://github.com/Xy10rs/forma/actions/runs/50185784616) passed for application commit `108144de3d50b2deb7471ae854465c8659aa4180`, including the separate Rust 1.92 minimum-version job. Packaging and documentation changes follow that commit; the Actions page records their later results.

## Debian and RPM

- Real DEB and RPM packages were created with native packaging tools.
- Metadata, runtime dependencies, root ownership, installation paths and executable modes were inspected.
- DEB internal checksums, RPM payload digests and external SHA-256 sidecars passed.
- The two formats contained the same application payload bytes and modes. Both application ELF files retained their original bytes.
- The extracted launcher passed `--version` and `--help`, including extraction paths containing spaces.
- Repacking identical inputs with the same tools and timestamp produced identical DEB and RPM bytes.
- Desktop entries passed `desktop-file-validate`.

The native-package dependency floors intentionally target Debian 13 and Fedora 44/45. They are conservative support requirements, not a claim that every older library ABI is incompatible. The executable's direct strong glibc requirement is 2.34, with a weak reference to 2.39; package requirements also account for the supported runtime library set.

These checks used metadata inspection, extraction and startup in the available Debian-derived environment. A complete installation on a physical Fedora desktop was not performed. Packages are upstream release artifacts, not packages accepted into Debian or Fedora's official repositories.

## AppImage

The AppImage uses an official, checksum-pinned type-2 runtime and `appimagetool`; see `packaging/appimage/tools.json`. The bundled native-library inventory records package ownership, exact binary/source versions and file checksums. The finalized ELF inventory requires host glibc **2.39 or newer**.

The following checks passed through the real AppImage runtime:

- Runtime version output, `--appimage-extract-and-run --version`, extraction and extracted `AppRun --version`.
- Execution with the build environment's `LD_LIBRARY_PATH` and `XDG_DATA_DIRS` removed.
- Environment diagnostics for Rust/Cargo, `cc`, `pkg-config`, Python and development files.
- A Wayland-fixture GUI scenario reporting `RELEASE WORKFLOW OK` and `CUSTOMIZATION AND CODE OK`.
- Python and inline Rust execution, followed by source export and a successful Cargo build, ending with `SMOKE OK`.

Private library paths are passed to the ELF loader rather than exported as `LD_LIBRARY_PATH` to Cargo/Python child processes. Host graphics drivers and glibc remain external.

The test host did not expose `/dev/fuse`; extraction and extract-and-run paths were checked, while FUSE mounting itself was not. The Wayland fixture does not test physical input, native file portals or every desktop service.

## Sources and notices

Forma's source ZIP and the source bundled in the AppImage include the application code, packaging helpers and Rust dependency notices. The separate AppImage source companion supplies the corresponding native-library source archives, Debian changes, runtime source/build information and an inventory with download hashes. It is tied to the actual bundled package versions; missing or mismatched versions stop source packaging.

Final distribution hashes are provided as external `.sha256` sidecars. They are kept outside this document so that packaging the document does not create a circular checksum dependency.
