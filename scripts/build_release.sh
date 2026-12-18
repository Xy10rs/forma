#!/bin/sh
# Build, exercise, and package the Linux release from a source checkout.
set -eu

usage() {
    printf '%s\n' 'Usage: sh scripts/build_release.sh [OUTPUT_DIR]'
    printf '%s\n' 'Builds and tests the pinned Rust toolchain, then writes binary/source ZIPs and SHA256 files.'
    printf '%s\n' 'Set FORMA_NATIVE_PACKAGES=1 to also build Debian and RPM packages (requires packaging tools).'
}

case "$#" in
    0|1) ;;
    *) usage >&2; exit 2 ;;
esac
case "${1:-}" in
    -h|--help) usage; exit 0 ;;
esac

forma_root=$(CDPATH= cd -P "$(dirname "$0")/.." && pwd)
forma_output=${1:-"$forma_root/dist"}
mkdir -p -- "$forma_output"
forma_output=$(CDPATH= cd -P "$forma_output" && pwd)
cd "$forma_root"

if [ "$(uname -s)" != Linux ] || [ "$(uname -m)" != x86_64 ]; then
    printf '%s\n' 'This release script requires Linux x86_64.' >&2
    exit 1
fi
for forma_command in cargo rustc python3 cc pkg-config timeout; do
    if ! command -v "$forma_command" >/dev/null 2>&1; then
        printf 'Required command is missing: %s. See docs/INSTALL.md.\n' "$forma_command" >&2
        exit 1
    fi
done
case "${FORMA_NATIVE_PACKAGES:-0}" in
    0) ;;
    1)
        for forma_command in dpkg-deb rpm rpmbuild readelf desktop-file-validate; do
            if ! command -v "$forma_command" >/dev/null 2>&1; then
                printf 'Native packaging command is missing: %s. See docs/PACKAGES.md.\n' "$forma_command" >&2
                exit 1
            fi
        done
        ;;
    *) printf '%s\n' 'FORMA_NATIVE_PACKAGES must be 0 or 1.' >&2; exit 2 ;;
esac
forma_python=$(command -v python3)
# Source checkouts have an active pin; binary bundles keep the same pin under
# a non-active name so ordinary editor use respects the user's Rust toolchain.
forma_toolchain=$("$forma_python" - <<'PY'
from pathlib import Path
import sys
import tomllib
sys.path.insert(0, "scripts")
from package_release import toolchain_file
root = Path.cwd()
configuration = root / toolchain_file(root)
print(tomllib.loads(configuration.read_text(encoding="utf-8"))["toolchain"]["channel"])
PY
)
RUSTUP_TOOLCHAIN=$forma_toolchain
export RUSTUP_TOOLCHAIN
forma_actual_rust=$(rustc --version | awk '{print $2}')
if [ "$forma_actual_rust" != "$forma_toolchain" ]; then
    printf 'Expected Rust %s from the release toolchain configuration; found %s. Install the pinned toolchain with rustfmt.\n' "$forma_toolchain" "$forma_actual_rust" >&2
    exit 1
fi
forma_version=$("$forma_python" -c 'import pathlib,tomllib; print(tomllib.loads(pathlib.Path("Cargo.toml").read_text())["package"]["version"])')
forma_package=$("$forma_python" -c 'import pathlib,tomllib; print(tomllib.loads(pathlib.Path("Cargo.toml").read_text())["package"]["name"])')
forma_example=$("$forma_python" -c 'import pathlib,tomllib; print(tomllib.loads(pathlib.Path("example/Cargo.toml").read_text())["package"]["name"])')

# A shared target directory keeps the tracked example's dependency build reusable.
CARGO_TARGET_DIR=$forma_root/target
export CARGO_TARGET_DIR
if [ -z "${SOURCE_DATE_EPOCH+x}" ] && command -v git >/dev/null 2>&1 && [ "$(git rev-parse --show-toplevel 2>/dev/null || true)" = "$forma_root" ]; then
    if forma_epoch=$(git log -1 --format=%ct 2>/dev/null) && [ -n "$forma_epoch" ]; then
        SOURCE_DATE_EPOCH=$forma_epoch
        export SOURCE_DATE_EPOCH
    fi
fi

pkg-config --exists gtk4 libadwaita-1
cargo fmt --all -- --check
cargo fmt --manifest-path example/Cargo.toml --all -- --check
cargo build --release --locked --bin "$forma_package"
mkdir -p bin
install -m 755 "target/release/$forma_package" bin/forma-studio
cargo build --release --locked --manifest-path example/Cargo.toml --bin "$forma_example"
install -m 755 "target/release/$forma_example" example/forma_output

./forma --native --version
./forma --native --doctor
"$forma_python" -m unittest discover -s tests -p 'test_*.py'

# Exercise the optimized executable that will go into the binary archive.
# Only the GUI/export processes receive the reduced desktop PATH.
FORMA_TEST_BINARY="$forma_root/bin/forma-studio" \
FORMA_TEST_PATH=/usr/bin:/bin \
sh tests/check.sh

# The checked-in example is also a shipped binary; exercise both custom-code blocks.
forma_log=$(mktemp "${TMPDIR:-/tmp}/forma-release-example.XXXXXX")
forma_app_data=$(mktemp -d "${TMPDIR:-/tmp}/forma-release-data.XXXXXX")
trap 'rm -f "$forma_log"; rm -rf "$forma_app_data"' 0
trap 'exit 130' INT
trap 'exit 143' TERM
for forma_phase in write read; do
if timeout 120s env GSETTINGS_BACKEND=memory FORMA_TEST=1 \
    FORMA_APP_DATA_DIR="$forma_app_data" FORMA_EXPECT_PERSISTENCE="$forma_phase" \
    FORMA_EXPECT_TEXT=ПРОВЕРКА FORMA_EXPECT_WORKFLOWS=1 FORMA_EXPECT_STUDIO=1 PATH=/usr/bin:/bin \
    "$forma_python" tests/display.py "$forma_root/example/forma_output" >"$forma_log" 2>&1; then
    cat "$forma_log"
else
    forma_status=$?
    cat "$forma_log" >&2
    exit "$forma_status"
fi
if ! grep -q '^EXPORTED PYTHON AND RUST OK' "$forma_log"; then
    printf '%s\n' 'The tracked example did not complete its Python/Rust smoke test.' >&2
    exit 1
fi
if ! grep -q '^EXPORTED WORKFLOWS OK' "$forma_log"; then
    printf '%s\n' 'The tracked example did not complete its workflow startup test.' >&2
    exit 1
fi
if ! grep -q '^STUDIO RUNTIME OK' "$forma_log"; then
    printf '%s\n' 'The tracked example did not complete its studio runtime checks.' >&2
    exit 1
fi

if ! grep -q "^EXPORTED PERSISTENT DATA OK $forma_phase" "$forma_log"; then
    printf '%s\n' 'The tracked example did not preserve its records across processes.' >&2
    exit 1
fi
done

"$forma_python" scripts/generate_notices.py
if [ "${FORMA_NATIVE_PACKAGES:-0}" = 1 ]; then
    "$forma_python" scripts/package_native.py "$forma_output" --format all
fi
"$forma_python" scripts/package_release.py "$forma_output/Forma-$forma_version-linux-x86_64.zip"
"$forma_python" scripts/package_source.py "$forma_output/Forma-$forma_version-source.zip"
printf 'Release files are ready in %s\n' "$forma_output"
