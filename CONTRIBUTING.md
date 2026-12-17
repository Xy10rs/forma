# Contributing to Forma

Contributions can improve the editor, project compatibility, English/Russian text, documentation, tests or Linux packaging. For a substantial change, open an issue first with the problem and proposed behavior. Small, focused fixes can go directly to a pull request.

Use [SECURITY.md](SECURITY.md) for a possible vulnerability. Ordinary bugs and feature requests have templates in the repository's Issues tab.

## Development environment

Forma targets Linux x86-64 and uses GTK4 with Libadwaita. The source manifest declares Rust **1.92** as the minimum supported Rust version. Development and CI use the pinned **1.100.1** toolchain from `rust-toolchain.toml`; use that toolchain for repeatable builds and formatting. A pinned development compiler does not replace the manifest's minimum-version declaration.

Install a native C compiler/linker available as `cc`, `pkg-config`, GTK4 development files supporting API 4.6 or newer, Libadwaita development files, and **Python 3.11 or newer** for the packaging, dependency-notice and full Python checks. The local release helper also requires `timeout` from coreutils. Its Wayland fixture runs without a desktop or D-Bus session; GitHub Actions provides a session bus around the checks. On a conventional Ubuntu/Debian development system:

```sh
sudo apt update
sudo apt install build-essential pkg-config libgtk-4-dev libadwaita-1-dev python3 coreutils
```

Check `python3 --version` if using an older distribution. Ordinary Python blocks and the desktop installer do not require the packaging helpers' Python 3.11 minimum.

For Vanilla OS, follow [INSTALL.md](docs/INSTALL.md) and work in the same existing VSO subsystem as the build tools. Do not install these development packages into the immutable host merely to build Forma.

Fork this repository on GitHub, then use the **Code** button on your fork to obtain its actual clone command. Open the cloned folder and create a branch:

```sh
git switch -c fix/descriptive-name
cargo build --locked
cargo run --locked -- --language en
```

A source checkout has no `bin/forma-studio` executable. `cargo run` is the direct development entry point. To use the public launcher after a release build:

```sh
cargo build --locked --release
mkdir -p bin
cp target/release/forma bin/forma-studio
./forma --native --doctor
./forma --native
```

The first build needs network access to the locked Rust dependencies unless they are already cached.

## Checks

Run the checks relevant to the change and record their results in the pull request:

```sh
cargo fmt --all -- --check
cargo fmt --manifest-path example/Cargo.toml --all -- --check
cargo test --locked
python3 -m unittest discover -s tests -p 'test_*.py'
sh tests/check.sh
```

`tests/check.sh` includes Rust tests, launcher tests, and GTK editor/export checks in **both English and Russian**. It uses a local Wayland fixture and writes sample exports and fixture images into the working directory. These generated files are ignored by Git.

For a change to tool discovery or build execution, also test without Rust's bin directory in the application's original `PATH`:

```sh
FORMA_TEST_PATH=/usr/bin:/bin sh tests/check.sh
```

Keep Rust installed under `CARGO_HOME` or the usual `~/.cargo` location for this scenario. Do not replace your shell's normal `PATH` before launching the test harness.

Add regression coverage when a behavior change or bug warrants it. Documentation-only changes do not need a native rebuild. If a check cannot run in your environment, say which one and why; do not describe an unrun check as passing.

GitHub Actions is configured for Ubuntu 24.04. It checks formatting for the editor and bundled example, runs the Python checks and both-language GTK scenarios, and checks the editor and example with Rust 1.92.0 in a separate MSRV job. Its results appear in the Actions tab after the code is pushed; the checked-in [1.0.0 local release record](docs/RELEASE_CHECKLIST.md) is historical evidence, not a result from those hosted workflows.

## Project conventions

- Keep a change focused and describe the user-visible result.
- Use `cargo fmt` for Rust formatting. Avoid unrelated reformatting in a behavioral fix.
- Preserve old project formats and user-authored names, labels, conditions and code. Test migrations when changing the model.
- Keep interface language separate from a project's saved signal language. Update English and Russian application text together when adding a visible control.
- Keep slow work outside the GTK thread and retain bounded subprocess output, time limits and cleanup.
- Use the storage helpers for project/settings/recovery writes. Preserve atomic replacement, private temporary files and the documented backup behavior.
- Keep source control free of native binaries, `target/`, generated exports, private projects and local settings. Release binaries belong in release assets.
- Update relevant documentation when an option, limit, shortcut or install step changes.
- Preserve the license notices of dependencies. If dependencies change, refresh the third-party inventory and include the original applicable notices.

## Pull requests

Explain the problem, what the patch changes, and how you checked it. Include a screenshot for a visible interface change when it helps review. Use small example projects that contain no personal data. List any known limitation or target-specific check that remains untested.

Commits should use your own configured Git author identity. There is no required commit-message prefix. A concise description of the change is enough.

Discuss ideas and code respectfully, provide concrete examples, and avoid personal remarks. The maintainer decides whether a change fits the scope of the project. Contributions to Forma are made under the repository's [MIT license](LICENSE); dependencies keep their own licenses.

## Preparing a release

See [the maintainer release guide](docs/GITHUB_RELEASE.md) or [the Russian first-publish guide](docs/GITHUB_RELEASE.ru.md). The release workflow prepares a **draft** with downloadable assets. A repository owner reviews it before choosing **Publish release**.

The tag workflow builds ZIP, Debian and RPM packages. [PACKAGES.md](docs/PACKAGES.md) describes the additional packaging tools and installation checks. AppImages use an explicitly pinned native-library inventory and a matching source companion; keep those outputs together. Preserve the project's AI-assistance disclosure in the README, package documentation and release notes.
