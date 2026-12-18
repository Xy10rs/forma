# Linux packages

> **AI assistance disclosure:** Forma's own code, documentation, and release materials were written with the help of artificial intelligence (AI).

Download packages from [Xy10rs/forma Releases](https://github.com/Xy10rs/forma/releases). All prebuilt application downloads are for **Linux x86-64** (`amd64` in Debian package names). Forma remains an ordinary GTK desktop application; installation does not replace the desktop shell.

## Choose a download

| Download | Intended system | Runtime libraries |
| --- | --- | --- |
| `forma_1.3.1-1_amd64.deb` | Debian 13 | Installed by APT as declared dependencies. |
| `forma-1.3.1-1.x86_64.rpm` | Fedora 44 or 45 | Installed by DNF as declared dependencies. |
| `Forma-1.3.1-x86_64.AppImage` | Linux x86-64 with glibc 2.39 or newer | GTK/Libadwaita and supporting libraries are bundled; glibc and graphics/desktop services come from the host. |
| `Forma-1.3.1-linux-x86_64.zip` | Linux with compatible GTK/Libadwaita installed | Uses system libraries. |
| `Forma-1.3.1-source.zip` | A supported Linux build environment | Requires a local build. |

### Binary ZIP toolchain correction

The original 1.3.0 binary ZIP contains a root `rust-toolchain.toml` that can select an uninstalled Rust 1.100.1 when the editor is launched from the extracted folder. The correction stores that file as `rust-toolchain.release.toml`, preserving release-build information while allowing rustup to use the user's installed toolchain. Rust/Cargo 1.92 or newer is supported. Existing users can apply the [reversible rename in INSTALL.md](INSTALL.md#rust-toolchains-in-prebuilt-downloads) without downloading the editor again.

The correction is included in **1.3.1**. Extract a new binary ZIP into a **new folder**: extracting over an older bundle could leave the old active toolchain file behind. The original 1.3.0 release files and tag remain available for verification. Source ZIPs intentionally keep the active release pin.

The native packages use a conservative Debian 13-era dependency floor: glibc 2.41, GTK 4.18, Libadwaita 1.7, GLib 2.84 and Graphene 1.10.8. Graphene is declared as `libgraphene-1.0-0` on Debian and [`graphene` on Fedora](https://packages.fedoraproject.org/pkgs/graphene/graphene/); the tour uses it to locate interface highlights. These package requirements are stricter than the source project's enabled minimum GTK API. Older distributions may need a local build. The RPM is provided by this project; it is not an official Fedora repository package.

The current Debian release and its component versions are documented in [Debian's release information](https://www.debian.org/releases/) and [Debian 13 release notes](https://www.debian.org/News/2025/20250809). Fedora's current package versions are available in the [Fedora package index](https://packages.fedoraproject.org/).

## Upgrading projects

Forma 1.3 reads project formats 1–6 and saves format 7. Keep an original if an earlier editor must still open the project; older editors cannot read format 7. A manual save keeps the immediately previous saved bytes in `.bak`, which later saves replace. Existing user data remains outside the package payload. Format 7 preserves the project's application-data identity across saves and exports. Preview data lives under `$XDG_DATA_HOME/forma/previews/<data_id>` and exported application data under `$XDG_DATA_HOME/forma/apps/<data_id>`; the fallback data root is `~/.local/share`. Installing or removing the editor package does not erase these directories. Persistent values are not bundled into application exports. See [application storage](WORKFLOWS.md#application-variables-and-storage).

## Verify a download

Download the asset and its matching `.sha256` sidecar into the same directory. For example:

```sh
sha256sum --check forma_1.3.1-1_amd64.deb.sha256
sha256sum --check forma-1.3.1-1.x86_64.rpm.sha256
sha256sum --check Forma-1.3.1-x86_64.AppImage.sha256
```

Run only the commands for files you downloaded. Each must report `OK`. These hashes detect corruption or a mismatch between files; they are not package-signing certificates.

## Debian

Open a terminal in the download directory:

```sh
sudo apt install ./forma_1.3.1-1_amd64.deb
forma --doctor
forma
```

APT resolves the declared runtime dependencies. A desktop-menu entry is also installed. The package places the application under `/usr/lib/forma` and the command launcher at `/usr/bin/forma`.

To remove the package:

```sh
sudo apt remove forma
```

Your projects and current-user settings are outside the package payload and are retained.

## Fedora

Open a terminal in the download directory:

```sh
sudo dnf install ./forma-1.3.1-1.x86_64.rpm
forma --doctor
forma
```

DNF resolves the runtime dependencies. The package installs the same application layout and desktop-menu entry as the Debian package. It is a standalone release RPM, not a configured update repository.

To remove it:

```sh
sudo dnf remove forma
```

## AppImage

Make the downloaded file executable and launch it:

```sh
chmod +x Forma-1.3.1-x86_64.AppImage
./Forma-1.3.1-x86_64.AppImage --version
./Forma-1.3.1-x86_64.AppImage
```

The AppImage includes GTK/Libadwaita runtime libraries and resources, including a fallback font. Its bundled ELF files require **glibc 2.39 or newer** on the host. It also needs a graphical session and the host's graphics stack. Bundling libraries does not make an x86-64 application run on ARM or on every historical Linux distribution.

If the host cannot mount AppImages through FUSE, extract it instead:

```sh
./Forma-1.3.1-x86_64.AppImage --appimage-extract
./squashfs-root/AppRun --version
./squashfs-root/AppRun
```

Keep the extracted directory together. An AppImage is not registered as a system package; remove its file or extracted directory when you no longer need it.

The companion `Forma-1.3.1-AppImage-sources.tar.xz` contains the corresponding native-library source archives and their inventory. Bundled-library notices are included in the AppImage. Forma's application code and Rust dependency notices are also available in the source ZIP. The extracted AppDir can be inspected and its shared libraries replaced; consult the included build instructions when rebuilding components.

## Language and development tools

The first graphical launch offers English and Russian before opening the editor, followed by a short interface tour. The welcome screen and tour never open automatically again, including after skipping or closing them. Existing profiles skip the automatic welcome. To repeat the tour, open **Settings → Start tour**. You can change the saved interface language in Settings (applied after restarting), or launch with Russian selected:

```sh
forma --language ru
```

For AppImage, pass the same arguments to its executable.

Runtime packaging does not install a Rust development environment. Building generated applications needs Rust/Cargo 1.92 or newer, a compiler/linker available as `cc`, `pkg-config`, and GTK/Libadwaita development packages **in the same environment as Forma**. Python blocks need `python3` and any imported modules. See [INSTALL.md](INSTALL.md) for development packages and container environments.

## Validation scope

Package checks cover metadata, payload paths, executable modes, extraction, checksums and application startup in the available test environment. A headless GTK fixture can exercise the application without a physical desktop. These checks do not establish complete hardware, portal or desktop integration coverage on every Debian or Fedora installation. Results for 1.3.1 are recorded in [RELEASE_1.3.1_VALIDATION.md](RELEASE_1.3.1_VALIDATION.md) and the associated GitHub Actions runs as checks are completed. [PACKAGING_VALIDATION.md](PACKAGING_VALIDATION.md) preserves the earlier 1.0 packaging record.

## Rebuild system packages

After installing the [maintainer environment](../CONTRIBUTING.md#development-environment), add the native packaging tools on a Debian/Ubuntu build system:

```sh
sudo apt install dpkg-dev rpm binutils desktop-file-utils cpio xz-utils
FORMA_NATIVE_PACKAGES=1 sh scripts/build_release.sh dist
```

This builds and tests the editor and example, then writes DEB, RPM, binary ZIP, source ZIP and checksum sidecars. To repackage already verified binaries without claiming a new application test run:

```sh
python3 scripts/package_native.py dist --format all
```

GitHub's tag workflow produces these system packages and ZIPs. AppImages use a separately pinned native-library set and a matching source inventory; build and attach the AppImage and its source companion together. Replacing bundled libraries requires refreshing that inventory and supplying the corresponding source archives.

## Rebuild the AppImage

The AppImage builder uses official `appimagetool` and type-2 runtime downloads pinned by version and SHA-256 in `packaging/appimage/tools.json`. It verifies the downloaded bytes before execution. No FUSE mount is needed while building.

Build the editor and example first. Then use a Debian userspace with the GTK/Libadwaita libraries, Adwaita icons, GSettings schemas, DejaVu fonts and SVG/GdkPixbuf loaders installed. The builder also needs Python 3.11+, `dpkg-deb`/`dpkg-query`, `readelf`, `ldd`, `desktop-file-validate`, `glib-compile-schemas` and `gdk-pixbuf-query-loaders`. A typical Debian build system needs these packages in addition to the maintainer environment:

```sh
sudo apt install binutils file desktop-file-utils libglib2.0-bin libgdk-pixbuf2.0-bin \
  adwaita-icon-theme gsettings-desktop-schemas fonts-dejavu-core librsvg2-common
python3 scripts/package_appimage.py dist/Forma-1.3.1-x86_64.AppImage
```

An extracted sysroot can be selected with `--sysroot /path/to/sysroot --debs-dir /path/to/debs`. Every copied library or resource must have Debian package provenance. Build tools and temporary AppDir files stay under the ignored `build/` directory by default.

The resulting `build/appimage/bundle-manifest.json` records the exact package versions and native file checksums. The source companion builder must match that inventory against `packaging/appimage/source_manifest.json`; it rejects unrecorded versions instead of silently shipping unrelated sources. Source-download hashes and build/relink instructions are retained in the companion archive. For a new library set, update and review the source inventory before publishing either file.

```sh
python3 scripts/package_appimage_sources.py dist/Forma-1.3.1-AppImage-sources.tar.xz \
  --bundle-manifest build/appimage/bundle-manifest.json \
  --appdir build/appimage/Forma.AppDir
```

The first source build downloads the pinned upstream archives and Debian changes. A populated `--cache-dir` can be reused with `--offline`; missing or incorrect files still fail verification.

For a new application release, update the application version in `packaging/appimage/source_manifest.json` to match `Cargo.toml`, then rebuild the AppDir and source companion. Existing native source downloads can be reused when their exact package/runtime versions still match. The companion archive contains versioned metadata, so renaming a previous archive is insufficient.
