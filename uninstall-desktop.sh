#!/bin/sh
set -eu
forma_directory=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)
if ! command -v python3 >/dev/null 2>&1; then
    printf '%s\n' 'The desktop uninstaller needs python3.' >&2
    exit 127
fi
exec python3 "$forma_directory/scripts/desktop.py" uninstall "$forma_directory" "$@"
