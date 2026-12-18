#!/bin/sh
set -eu
cargo test --locked
cargo build --locked
python=$(command -v python3)
"$python" tests/test_launcher.py
export GSETTINGS_BACKEND=memory FORMA_TEST=1
state=$(mktemp -d)
log=$(mktemp)
trap 'rm -f "$log"; rm -rf "$state"' EXIT
binary=${FORMA_TEST_BINARY:-target/debug/forma}
desktop_path=${FORMA_TEST_PATH:-$PATH}
for language in ru en; do
    FORMA_APP_DATA_DIR="$state/$language/appdata" FORMA_LANG="$language" FORMA_STATE_DIR="$state/$language" PATH="$desktop_path" "$python" tests/display.py "$binary" >"$log"
    cat "$log"
    grep -q '^SMOKE OK' "$log"
    grep -q '^ONBOARDING FEATURES OK' "$log"
    grep -q '^RELEASE WORKFLOW OK' "$log"
    grep -q '^WORKFLOW FEATURES OK' "$log"
    grep -q '^PERSISTENT DATA FEATURES OK' "$log"
    grep -q '^EDITOR DATA FEATURES OK' "$log"
    grep -q '^DESIGN WORKSPACE FEATURES OK' "$log"
    grep -q '^STUDIO INSPECTOR OK' "$log"
    grep -q '^STUDIO RUNTIME OK' "$log"
    grep -q '^STUDIO DEMO FEATURES OK' "$log"
    sample=$(sed -n 's/^EXPORT //p' "$log")
    for phase in write read; do
        FORMA_APP_DATA_DIR="$state/$language/appdata" FORMA_EXPECT_PERSISTENCE="$phase" PATH="$desktop_path" FORMA_EXPECT_TEXT=ПРОВЕРКА FORMA_EXPECT_WORKFLOWS=1 FORMA_EXPECT_STUDIO=1 "$python" tests/display.py "$sample/forma_output" >"$log"
        cat "$log"
        grep -q "^EXPORTED PERSISTENT DATA OK $phase" "$log"
        grep -q '^EXPORTED PYTHON AND RUST OK' "$log"
        grep -q '^STUDIO RUNTIME OK' "$log"
    done
done
