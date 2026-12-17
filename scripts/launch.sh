#!/bin/sh
# Keep the invoking directory: relative project filenames belong to the caller.
set -eu
forma_directory=$1
shift
forma_mode=auto
if [ "${FORMA_NATIVE:-0}" = 1 ]; then forma_mode=native; fi
while [ "$#" -gt 0 ]; do
    case "$1" in
        --native) forma_mode=native; shift ;;
        --vso) forma_mode=vso; shift ;;
        *) break ;;
    esac
done

forma_inside=0
if [ -n "${container:-}" ] || [ -n "${CONTAINER_ID:-}" ] ||
   [ -n "${CONTAINER_NAME:-}" ] || [ -n "${DISTROBOX_ENTER_PATH:-}" ] ||
   [ -f /run/.containerenv ] || [ -f /.dockerenv ]; then
    forma_inside=1
fi
if [ "$forma_mode" = auto ]; then
    forma_mode=native
    if [ "$forma_inside" = 0 ] && [ -r /etc/os-release ] &&
       grep -Eiq '^ID=("?vanilla"?|"?vanillaos"?)$' /etc/os-release; then
        forma_mode=vso
    fi
fi
case "${CONTAINER_ID:-}:${CONTAINER_NAME:-}:${FORMA_LAUNCH_CONTEXT:-}" in
    *vso*) if [ "$forma_mode" = vso ]; then forma_mode=native; fi ;;
esac

if [ "$forma_mode" = vso ]; then
    if ! command -v vso >/dev/null 2>&1; then
        printf '%s\n' 'Forma: vso was not found. Open your existing VSO terminal and run ./forma --native, or use --native on another Linux system.' >&2
        exit 127
    fi
    # VSO 3 native run loads an existing subsystem; it does not call native init.
    # Positional parameters preserve spaces, shell metacharacters and caller cwd.
    exec vso native run -- /bin/sh -c 'cd -- "$1" || exit; shift; export FORMA_LAUNCH_CONTEXT=vso; exec "$@"' forma-vso "$PWD" "$forma_directory/forma" --native "$@"
fi

forma_binary=$forma_directory/bin/forma-studio
if [ ! -x "$forma_binary" ]; then
    printf '%s\n' "Forma: executable not found: $forma_binary" 'Extract the complete release archive, including bin/ and scripts/.' >&2
    exit 126
fi
exec "$forma_binary" "$@"
