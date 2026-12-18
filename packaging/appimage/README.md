# AppImage packaging

> **AI assistance disclosure:** Forma's own code, documentation, and release materials were written with the help of artificial intelligence (AI).

`scripts/package_appimage.py` turns the already built `bin/forma-studio` into a
real type-2 AppImage using the official AppImage tools pinned in `tools.json`.
Both downloads are verified with SHA-256 before execution. The packager uses
extraction mode, so neither FUSE nor root access is needed to create the image.

```sh
python3 scripts/package_appimage.py dist/Forma-1.1.0-x86_64.AppImage
```

The default reads native libraries and Debian package ownership from the current
system. For a separately extracted Debian sysroot, supply both its directory and
the original authenticated package archives:

```sh
python3 scripts/package_appimage.py dist/Forma-1.1.0-x86_64.AppImage \
  --sysroot /path/to/sysroot --debs-dir /path/to/debs \
  --tools-dir /path/to/tool-cache
```

Build requirements include Python 3.11+, `dpkg-deb`, `ldd`, `readelf`, the GTK4
and Libadwaita runtime libraries, `glib-compile-schemas`, GdkPixbuf query/loaders,
`librsvg2-common`, `adwaita-icon-theme`, `gsettings-desktop-schemas`, and
`fonts-dejavu-core`. The tool cache and AppDir are outside the source payload.
`--stage-only` creates the AppDir and manifest without compressing an image.
`--build-dir` overrides the default `build/appimage` staging directory.

## Runtime behavior

GTK, Libadwaita, their non-glibc dependency closure, image loaders, schemas,
Adwaita icons, English/Russian GTK translations, and a DejaVu fallback font are
included. The host provides glibc, its dynamic loader, and graphics drivers.
The manifest records the maximum versioned `GLIBC_*` symbol required by every
bundled ELF file, including the application and the loader helper. This is a
measured ABI floor, not a claim that every desktop distribution has been tested.

`AppRun` uses the host loader's `--library-path` option. It does not add the
private GTK libraries to `LD_LIBRARY_PATH`, so Cargo, rustc, Python, and other
child programs retain the user's normal library search environment. A temporary
GdkPixbuf cache is generated with the actual relocated AppDir paths and removed
at shutdown. Cairo is the default GTK renderer; `GSK_RENDERER` can override it.

The AppImage does not include Rust, Cargo, Python, a compiler, native development
headers, or graphics drivers. Development tools are still required for Rust and
Python blocks and for building exported projects.

```sh
chmod +x Forma-1.1.0-x86_64.AppImage
./Forma-1.1.0-x86_64.AppImage --appimage-extract-and-run --version
./Forma-1.1.0-x86_64.AppImage --appimage-extract
./squashfs-root/AppRun
```

## Provenance and corresponding source

The packager refuses unknown native-file owners, unresolved dependencies, and
libraries escaping a requested sysroot. `build/appimage/bundle-manifest.json`
records exact Debian binary/source package versions, installed-file hashes,
copyright paths, the runtime/tool pins, and the glibc ABI floor. A copy is also
inside the AppImage at `usr/share/doc/forma/bundle-manifest.json`.

The complete Forma source and its Rust notices are included under
`usr/share/forma/source`. Native copyright files and common license texts are
under `usr/share/doc/forma/native-licenses`. Publish the separately generated
`Forma-1.1.0-AppImage-sources.tar.xz` beside this AppImage. It contains the native
corresponding source, Debian patches, runtime source, and rebuild instructions
for this exact manifest; the ordinary Forma source ZIP does not replace it.

`SOURCE_DATE_EPOCH` controls the packaging timestamp. Its default is the fixed
Forma release date. The output gets a companion `.sha256` file.

For each new Forma version, synchronize the top-level version in `source_manifest.json` with `Cargo.toml`, rebuild the bundle manifest, and regenerate the source companion. A matching source cache can be reused offline; retain the exact native package versions, source hashes, and runtime pins when reusing it. The new archive must contain the current versioned manifests and build instructions.
