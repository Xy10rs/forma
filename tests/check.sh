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
    FORMA_LANG="$language" FORMA_STATE_DIR="$state/$language" PATH="$desktop_path" "$python" tests/display.py "$binary" >"$log"
    cat "$log"
    grep -q '^SMOKE OK' "$log"
    grep -q '^RELEASE WORKFLOW OK' "$log"
    grep -q '^WORKFLOW FEATURES OK' "$log"
    sample=$(sed -n 's/^EXPORT //p' "$log")
    PATH="$desktop_path" FORMA_EXPECT_TEXT=ПРОВЕРКА FORMA_EXPECT_WORKFLOWS=1 "$python" tests/display.py "$sample/forma_output"
done
