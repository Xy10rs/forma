#!/bin/sh
set -eu
forma_directory=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)
if ! command -v python3 >/dev/null 2>&1; then
    printf '%s\n' 'The desktop installer needs python3. You can still launch Forma with ./forma.' >&2
    exit 127
fi
exec python3 "$forma_directory/scripts/desktop.py" install "$forma_directory" "$@"
