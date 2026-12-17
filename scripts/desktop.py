"""Install only Forma's current-user desktop entry and icon."""
from pathlib import Path
import hashlib
import os
import subprocess
import sys
import tempfile

APP_ID = "io.forma.Studio"
MARKER = "X-Forma-Managed=true"


def value(text):
    return text.replace("\\", "\\\\").replace("\n", "\\n").replace("\r", "\\r").replace("\t", "\\t")


def argument(text):
    # Desktop Entry Exec quoting, then the desktop string escaping layer.
    quoted = '"' + ''.join("\\" + c if c in '\\"`$' else c for c in text) + '"'
    return quoted.replace("%", "%%")


def atomic_write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=path.parent, prefix=".forma-", delete=False) as stream:
        temporary = Path(stream.name)
        try:
            stream.write(data)
            stream.flush()
            os.fsync(stream.fileno())
            os.chmod(temporary, 0o644)
            os.replace(temporary, path)
        finally:
            temporary.unlink(missing_ok=True)


def main():
    if len(sys.argv) < 3:
        raise ValueError("Use install-desktop.sh or uninstall-desktop.sh.")
    action, root = sys.argv[1], Path(sys.argv[2]).resolve()
    flags = sys.argv[3:]
    if flags and flags not in (["--vso"], ["--native"]):
        raise ValueError("Supported launch modes: --vso or --native. Omit for automatic detection.")
    data = Path(os.environ.get("XDG_DATA_HOME", ""))
    if not data.is_absolute():
        data = Path.home() / ".local/share"
    desktop = data / "applications" / (APP_ID + ".desktop")
    icon = data / "icons/hicolor/scalable/apps" / (APP_ID + ".svg")
    previous = desktop.read_text() if desktop.is_file() else ""
    managed = MARKER in previous.splitlines()
    if desktop.exists() and not managed:
        raise ValueError(f"Refusing to replace an unrelated desktop entry: {desktop}")
    if action == "uninstall":
        if not managed:
            print("Forma has no desktop entry installed for this user.")
            return
        expected = next((line.split("=", 1)[1] for line in previous.splitlines()
                         if line.startswith("X-Forma-IconSHA256=")), "")
        if icon.is_file() and hashlib.sha256(icon.read_bytes()).hexdigest() == expected:
            icon.unlink()
        desktop.unlink()
        print("Removed Forma's desktop entry. Projects and application files were kept.")
        return
    if action != "install":
        raise ValueError("Unknown operation.")
    if icon.exists() and not managed:
        raise ValueError(f"Refusing to replace an unrelated icon: {icon}")
    launcher = root / "forma"
    if not os.access(launcher, os.X_OK):
        raise ValueError(f"Launcher is missing or not executable: {launcher}")
    icon_data = (root / "assets" / (APP_ID + ".svg")).read_bytes()
    # Use a fixed interpreter as argv[0]. GIO checks argv[0] before expanding
    # percent field codes, so a literal '%' in the install path must be an arg.
    command = "/bin/sh " + argument(str(launcher)) + (" " + flags[0] if flags else "") + " %f"
    text = "\n".join([
        "[Desktop Entry]", "Version=1.0", "Type=Application", "Name=Forma",
        "Comment=Visual application builder", "Comment[ru]=Визуальный конструктор приложений",
        "Exec=" + value(command), "Icon=" + value(str(icon)),
        "Terminal=false", "StartupNotify=true", "Categories=Development;IDE;",
        "StartupWMClass=io.forma.Studio", MARKER,
        "X-Forma-InstallRoot=" + value(str(root)),
        "X-Forma-IconSHA256=" + hashlib.sha256(icon_data).hexdigest(), "",
    ])
    atomic_write(icon, icon_data)
    atomic_write(desktop, text.encode())
    print(f"Installed Forma in your application menu: {desktop}")
    print("Keep the extracted Forma folder in its current location. Re-run this installer after moving it.")
    # Cache refresh is optional and never changes system-wide files.
    try:
        subprocess.run(["update-desktop-database", str(desktop.parent)],
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=5, check=False)
    except (FileNotFoundError, subprocess.TimeoutExpired):
        pass


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError) as error:
        print(f"Forma: {error}", file=sys.stderr)
        sys.exit(1)
