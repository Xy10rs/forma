# Install and run Forma

Extract the whole Linux x86-64 release into a permanent folder in your home directory. Keep `forma`, `bin/`, `scripts/` and `assets/` together. The prebuilt application uses the GTK4 and Libadwaita libraries of the environment in which it runs.

```sh
./forma
./forma --doctor
./forma --language en
./forma --language ru
./forma "projects/My interface.json"
```

The launcher keeps your current working directory, so relative project paths continue to work. Use a folder shared with the VSO subsystem (normally your home directory) on Vanilla OS. If a downloaded archive lost executable permissions, run `chmod +x forma scripts/launch.sh install-desktop.sh uninstall-desktop.sh bin/forma-studio` once.

## Rust toolchains in prebuilt downloads

Building an application needs an installed Rust/Cargo toolchain **1.92 or newer**. A prebuilt editor does not require the exact compiler used to build the release. Forma keeps your normal rustup selection, including an explicit `RUSTUP_TOOLCHAIN` or a directory override.

The original `Forma-1.3.0-linux-x86_64.zip` accidentally included an active `rust-toolchain.toml` at its root. Running `./forma --doctor` or building from that directory can therefore report that `1.100.1` is not installed, even when a suitable Rust toolchain is already installed. In the extracted **binary** ZIP directory, keep the release information under an inactive name:

```sh
mv -n -- rust-toolchain.toml rust-toolchain.release.toml
./forma --doctor
./forma
```

If you have already renamed that file, skip the `mv` command. The rename applies to the downloaded binary bundle, not to a development checkout. If diagnostics still report a Rust error, inspect `rustup toolchain list`, `rustup default` and `rustc --version`; an installed default older than 1.92 still needs an update.

Corrected binary ZIP packaging stores the same release pin as `rust-toolchain.release.toml`, which rustup does not select automatically. The source ZIP and Git checkout retain `rust-toolchain.toml` for reproducible editor builds. `scripts/build_release.sh` reads either location and explicitly selects that release compiler only for a requested release rebuild. Packaging a source ZIP from the binary bundle restores the canonical source filename.

See the [rustup toolchain-selection rules](https://rust-lang.github.io/rustup/overrides.html) for override priority.

## Vanilla OS 3

Vanilla OS separates the host desktop from the VSO native subsystem. A terminal prompt containing `apx-vso-native` means the terminal is already in that subsystem. Cargo or `cc` can work there while remaining unavailable to an application launched directly on the host.

Forma's launcher detects the Vanilla host and uses the existing VSO subsystem through `vso native run`. When already inside a container, it runs the application directly. It does not install packages, initialize or recreate subsystems, or request administrator privileges.

From your existing VSO terminal, run:

```sh
./forma --doctor
./forma
```

To explicitly select VSO from the host:

```sh
./forma --vso --doctor
./forma --vso
```

To explicitly use the current environment, put `--native` first:

```sh
./forma --native --doctor
FORMA_NATIVE=1 ./forma
```

If Cargo and `cc` already work in VSO, keep that installation. Use the launcher so Forma builds in the same environment. `./forma --doctor` reports the environment, executable paths, compiler versions, GTK development files, and Python availability.

When diagnostics identify missing development packages **inside VSO**, you can install them yourself using the official VSO package command:

```sh
vso native install build-essential pkg-config libgtk-4-dev libadwaita-1-dev
```

Install `python3` there if you intend to use Python blocks or the desktop installer. Rust blocks require `rustc`. Cargo and rustc are found through `PATH`, `$CARGO_HOME/bin`, and `$HOME/.cargo/bin`; installing Rust again is unnecessary when those tools are already present. Do not use `abroot pkg` to add this application's build dependencies to the immutable host.

If VSO is unavailable or uninitialized, the launcher reports the failure. Open and configure your existing subsystem through Vanilla OS's normal tools before trying again. Forma never runs `vso native init` or changes your subsystem configuration.

## Application menu

The optional installer requires Python 3 and writes only your current user's desktop entry and icon:

```sh
./install-desktop.sh
```

For a menu entry that always selects VSO on the host:

```sh
./install-desktop.sh --vso
```

The default destination is `~/.local/share/applications/io.forma.Studio.desktop`; an absolute `XDG_DATA_HOME` is respected. `Exec` and `Icon` contain absolute paths, and paths containing spaces or special characters are escaped according to the Desktop Entry specification. Keep the extracted Forma folder where it is; re-run the installer after moving it.

Remove the menu entry with:

```sh
./uninstall-desktop.sh
```

The uninstaller removes only the entry marked as installed by Forma and the unchanged icon recorded by that entry. It keeps projects, settings, application files and unrelated desktop entries.

## Other Linux distributions

The launcher runs directly. Use the distribution's package manager to provide GTK4 and Libadwaita runtime libraries. To build generated applications, also provide a current Rust toolchain, a C compiler/linker (`cc`), `pkg-config`, and the development packages for GTK4 and Libadwaita. Package names vary by distribution. The minimum enabled GTK API is 4.6; the packaged executable may require newer system libraries depending on the release's build environment. Use the source build if the dynamic loader reports an incompatible system library.

```sh
./forma --native --doctor
```

The diagnostics use short timeouts and do not change package installations. A successful check confirms tool availability and development metadata; a build still needs a writable output directory and Cargo dependencies available through the network or an existing cache.

## Build from source

Run these commands in the same environment in which you intend to use Forma:

```sh
cargo build --locked --release
mkdir -p bin
cp target/release/forma bin/forma-studio
./forma --doctor
```

To check the code and launchers:

```sh
cargo test --locked
python3 tests/test_launcher.py
```

## Reference documentation

- [Vanilla OS: install and manage applications](https://docs.vanillaos.org/handbook/en/install-and-manage-applications)
- [Official VSO command implementation](https://github.com/Vanilla-OS/vanilla-system-operator/blob/main/internal/cli/runtime.go)
- [Official VSO command definitions](https://github.com/Vanilla-OS/vanilla-system-operator/blob/main/internal/cli/structs.go)
- [VSO SDK command-line parser and argument separator](https://github.com/mirkobrombin/go-cli-builder/blob/main/pkg/cli/app.go)
- [Desktop Entry command-line quoting](https://specifications.freedesktop.org/desktop-entry-spec/latest/exec-variables.html)

VSO command names were checked against the official VSO 3 implementation for this release. Older VSO releases use different command names.
