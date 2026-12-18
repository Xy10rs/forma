#!/usr/bin/env python3
"""Create reproducible, allowlisted Forma binary archives and SHA-256 manifests.

Use SOURCE_DATE_EPOCH to override the fixed release timestamp. The source
packager imports these helpers; neither packager traverses Git or build caches.
"""
from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import os
from pathlib import Path, PurePosixPath
import re
import stat
import struct
import tempfile
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_EPOCH = int(dt.datetime(2026, 12, 17, tzinfo=dt.timezone.utc).timestamp())
TOOLCHAIN_FILE = "rust-toolchain.toml"
RELEASE_TOOLCHAIN_FILE = "rust-toolchain.release.toml"
COMMON_REQUIRED = (
    "Cargo.toml", "Cargo.lock", "LICENSE", "THIRD_PARTY_NOTICES.md",
    "README.md", "README.ru.md", "CHANGELOG.md", "forma",
    "install-desktop.sh", "uninstall-desktop.sh", "src/main.rs",
    "scripts/launch.sh", "scripts/desktop.py", "tests/image.png",
    "docs/INSTALL.md", "licenses/index.json", "licenses/README.md",
    "example/Cargo.toml", "example/Cargo.lock", "example/project.json",
    "example/src/main.rs", "example/README.md", "example/LICENSE",
)
ROOT_OPTIONAL = (
    "editor.png", "customization.png", "CONTRIBUTING.md", "SECURITY.md",
    "CODE_OF_CONDUCT.md", "SUPPORT.md", "GOVERNANCE.md", "AUTHORS.md",
)
SOURCE_CONFIGS = (
    ".gitignore", ".gitattributes", ".editorconfig",
    "rustfmt.toml", ".rustfmt.toml", "clippy.toml", ".clippy.toml",
    "deny.toml", ".cargo/config.toml", "CODEOWNERS", "Makefile", "justfile",
    "pyproject.toml", "requirements-dev.txt",
)
BINARY_FILES = ("bin/forma-studio", "example/forma_output")
TREE_SUFFIXES = {
    "src": {".rs", ".css", ".txt"},
    "scripts": {".py", ".sh"},
    "assets": {".svg", ".png", ".ico", ".desktop", ".xml", ".css", ".json", ".txt"},
    "docs": {".md", ".txt", ".png", ".svg", ".jpg", ".jpeg", ".webp", ".gif", ".pdf"},
    "tests": {".py", ".sh", ".rs", ".toml", ".json", ".png", ".svg", ".txt"},
    "example/src": {".rs", ".css", ".txt"},
    "example/tests": {".rs", ".py", ".sh", ".png", ".svg", ".txt", ".json"},
    "examples": {".json", ".md"},
    "licenses": None,
}
GITHUB_SUFFIXES = {".yml", ".yaml", ".md", ".txt", ".json", ".toml", ".sh", ".py", ".js", ".mjs", ".cjs"}
PACKAGING_SUFFIXES = {".yml", ".yaml", ".md", ".txt", ".json", ".toml", ".sh", ".py", ".desktop", ".svg", ".png", ".spec", ".control", ".in", ".conf"}
EXCLUDED_NAMES = {
    "target", "dist", "outputs", ".git", ".hg", ".svn", "node_modules",
    ".venv", "venv", "__pycache__", ".pytest_cache", ".mypy_cache", ".ruff_cache",
    ".cache", ".idea", ".vscode", ".DS_Store", "build.log", "settings.json",
    "preferences.json", "recovery.json", "desktop-install.json", "SHA256SUMS",
}
EXCLUDED_SUFFIXES = {".pyc", ".pyo", ".log", ".tmp", ".bak", ".swp", ".swo"}


class PackagingError(ValueError):
    """The repository is incomplete or contains an unsafe archive input."""


def version(root: Path) -> str:
    value = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    if not isinstance(value, str) or not re.fullmatch(r"\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?", value):
        raise PackagingError("Cargo.toml must contain a concrete, valid package version")
    return value


def excluded(relative: Path) -> bool:
    return (
        any(part in EXCLUDED_NAMES or part.startswith((".forma-", ".agent-", ".getagent")) for part in relative.parts)
        or relative.suffix.lower() in EXCLUDED_SUFFIXES
        or relative.name.endswith("~")
    )


def regular_file(root: Path, relative: str | Path) -> Path:
    relative = Path(relative)
    if relative.is_absolute() or ".." in relative.parts or not relative.parts:
        raise PackagingError(f"Unsafe relative path: {relative}")
    current = root
    for part in relative.parts:
        current /= part
        try:
            mode = current.lstat().st_mode
        except FileNotFoundError as error:
            raise PackagingError(f"Missing required file: {relative.as_posix()}") from error
        if stat.S_ISLNK(mode):
            raise PackagingError(f"Symlinks are not archive inputs: {relative.as_posix()}")
    if not stat.S_ISREG(mode):
        raise PackagingError(f"Not a regular file: {relative.as_posix()}")
    return current


def toolchain_file(root: Path) -> Path:
    """Find the reproducible-build pin without activating it in binary bundles."""
    candidates = []
    for name in (TOOLCHAIN_FILE, RELEASE_TOOLCHAIN_FILE):
        if (root / name).exists() or (root / name).is_symlink():
            regular_file(root, name)
            candidates.append(Path(name))
    if not candidates:
        raise PackagingError(f"Missing release toolchain file: {TOOLCHAIN_FILE} or {RELEASE_TOOLCHAIN_FILE}")
    if len(candidates) == 2 and (root / candidates[0]).read_bytes() != (root / candidates[1]).read_bytes():
        raise PackagingError(f"Conflicting release toolchain files: {TOOLCHAIN_FILE} and {RELEASE_TOOLCHAIN_FILE}")
    return candidates[0]


def archive_path(relative: Path, *, source: bool) -> Path:
    if relative.as_posix() in (TOOLCHAIN_FILE, RELEASE_TOOLCHAIN_FILE):
        return Path(TOOLCHAIN_FILE if source else RELEASE_TOOLCHAIN_FILE)
    return relative


def tree_files(root: Path, name: str, suffixes: set[str] | None) -> list[Path]:
    directory = root / name
    if directory.is_symlink():
        raise PackagingError(f"Symlink directory is not allowed: {name}")
    if not directory.is_dir():
        raise PackagingError(f"Missing required directory: {name}")
    result = []
    for parent, directories, filenames in os.walk(directory, followlinks=False):
        parent = Path(parent)
        kept = []
        for child in sorted(directories):
            path = parent / child
            if excluded(path.relative_to(root)):
                continue
            if path.is_symlink():
                raise PackagingError(f"Symlink directory is not allowed: {path.relative_to(root)}")
            kept.append(child)
        directories[:] = kept
        for child in sorted(filenames):
            path = parent / child
            relative = path.relative_to(root)
            if excluded(relative):
                continue
            if path.is_symlink():
                raise PackagingError(f"Symlinks are not archive inputs: {relative}")
            if suffixes is None or path.suffix.lower() in suffixes or child in {"CODEOWNERS", ".gitignore", "AppRun"}:
                regular_file(root, relative)
                result.append(relative)
    return result


def validate_elf(path: Path) -> None:
    """Check an executable's ELF64 x86-64 header and loadable segment bounds."""
    with path.open("rb") as stream:
        header = stream.read(64)
        size = os.fstat(stream.fileno()).st_size
        if len(header) != 64 or header[:7] != b"\x7fELF\x02\x01\x01":
            raise PackagingError(f"Expected a 64-bit little-endian ELF executable: {path}")
        kind, machine, elf_version = struct.unpack_from("<HHI", header, 16)
        offset = struct.unpack_from("<Q", header, 32)[0]
        header_size, entry_size, entries = struct.unpack_from("<HHH", header, 52)
        if (kind not in {2, 3} or machine != 62 or elf_version != 1 or header_size != 64
                or entry_size != 56 or not entries or offset < 64 or offset + entries * entry_size > size):
            raise PackagingError(f"Invalid or non-x86-64 ELF executable: {path}")
        loadable = False
        for index in range(entries):
            stream.seek(offset + index * entry_size)
            segment = stream.read(entry_size)
            segment_type = struct.unpack_from("<I", segment)[0]
            file_offset, file_size, memory_size = (struct.unpack_from("<Q", segment, position)[0] for position in (8, 32, 40))
            if segment_type == 1:
                if file_size > memory_size or file_offset + file_size > size:
                    raise PackagingError(f"Invalid ELF load segment: {path}")
                loadable = True
        if not loadable:
            raise PackagingError(f"ELF executable has no loadable segment: {path}")
    if not path.stat().st_mode & 0o111:
        raise PackagingError(f"The executable permission is missing: {path}")


def executable_magic(path: Path) -> bool:
    with path.open("rb") as stream:
        header = stream.read(8)
    return (header.startswith((b"\x7fELF", b"MZ", b"!<arch>\n"))
            or header[:4] in {b"\xfe\xed\xfa\xce", b"\xce\xfa\xed\xfe", b"\xfe\xed\xfa\xcf", b"\xcf\xfa\xed\xfe", b"\xca\xfe\xba\xbe"})


def collect_files(root: Path, *, source: bool) -> list[Path]:
    root = root.resolve()
    files = {Path(name) for name in COMMON_REQUIRED}
    for name in COMMON_REQUIRED:
        regular_file(root, name)
    # Binary bundles preserve the release pin under a name rustup does not read.
    # Accept that name when repacking a bundle or recovering a source archive.
    files.add(toolchain_file(root))
    # Both distributions include rebuildable source and its other configuration.
    for name in ROOT_OPTIONAL + SOURCE_CONFIGS:
        if (root / name).exists() or (root / name).is_symlink():
            regular_file(root, name)
            files.add(Path(name))
    for directory, suffixes in TREE_SUFFIXES.items():
        files.update(tree_files(root, directory, suffixes))
    # Preserve hidden repository settings with the included source in either ZIP.
    if (root / ".github").exists() or (root / ".github").is_symlink():
        files.update(tree_files(root, ".github", GITHUB_SUFFIXES))
    if (root / "packaging").exists() or (root / "packaging").is_symlink():
        files.update(tree_files(root, "packaging", PACKAGING_SUFFIXES))
    if not source:
        for name in BINARY_FILES:
            path = regular_file(root, name)
            validate_elf(path)
            files.add(Path(name))
    for relative in files:
        path = regular_file(root, relative)
        if relative.as_posix() not in (BINARY_FILES if not source else ()) and executable_magic(path):
            raise PackagingError(f"Compiled binary is not an allowed source file: {relative}")
    return sorted(files, key=lambda p: p.as_posix())


def archive_time(epoch: int | None = None) -> tuple[int, int, int, int, int, int]:
    try:
        epoch = int(os.environ.get("SOURCE_DATE_EPOCH", DEFAULT_EPOCH)) if epoch is None else int(epoch)
        timestamp = dt.datetime.fromtimestamp(epoch, dt.timezone.utc)
    except (ValueError, OverflowError, OSError) as error:
        raise PackagingError("SOURCE_DATE_EPOCH must be a valid UTC Unix timestamp") from error
    if not 1980 <= timestamp.year <= 2107:
        raise PackagingError("SOURCE_DATE_EPOCH must be within ZIP's supported years (1980–2107)")
    return timestamp.year, timestamp.month, timestamp.day, timestamp.hour, timestamp.minute, timestamp.second // 2 * 2


def zip_entry(name: str, mode: int, timestamp: tuple[int, ...]) -> zipfile.ZipInfo:
    relative = PurePosixPath(name)
    if relative.is_absolute() or ".." in relative.parts or any(ord(c) < 32 for c in name):
        raise PackagingError(f"Unsafe archive entry: {name!r}")
    info = zipfile.ZipInfo(name, timestamp)
    info.create_system = 3
    info.external_attr = (stat.S_IFREG | (mode & 0o777)) << 16
    info.compress_type = zipfile.ZIP_DEFLATED
    return info


def file_sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def write_archive(root: Path, destination: Path, *, source: bool, epoch: int | None = None) -> tuple[Path, str, int]:
    root = root.resolve()
    destination = destination.absolute()
    if destination.suffix.lower() != ".zip" or any(ord(c) < 32 for c in destination.name):
        raise PackagingError("The output must be a .zip filename without control characters")
    files = collect_files(root, source=source)
    prefix = f"Forma-{version(root)}-{'source' if source else 'linux-x86_64'}"
    timestamp = archive_time(epoch)
    destination.parent.mkdir(parents=True, exist_ok=True)
    descriptor, temporary_name = tempfile.mkstemp(prefix=f".{destination.name}.", suffix=".tmp", dir=destination.parent)
    os.close(descriptor)
    temporary = Path(temporary_name)
    try:
        with zipfile.ZipFile(temporary, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
            checksums = []
            for relative in sorted(files, key=lambda p: archive_path(p, source=source).as_posix()):
                path = regular_file(root, relative)
                archived = archive_path(relative, source=source)
                mode = stat.S_IMODE(path.stat().st_mode)
                digest = hashlib.sha256()
                info = zip_entry(f"{prefix}/{archived.as_posix()}", mode, timestamp)
                with path.open("rb") as incoming, archive.open(info, "w") as outgoing:
                    for block in iter(lambda: incoming.read(1024 * 1024), b""):
                        outgoing.write(block)
                        digest.update(block)
                checksums.append(f"{digest.hexdigest()}  {archived.as_posix()}")
            archive.writestr(zip_entry(f"{prefix}/SHA256SUMS", 0o644, timestamp), "\n".join(checksums) + "\n")
        os.replace(temporary, destination)
    finally:
        temporary.unlink(missing_ok=True)
    digest = file_sha256(destination)
    checksum_path = destination.with_name(destination.name + ".sha256")
    checksum_path.write_text(f"{digest}  {destination.name}\n", encoding="utf-8")
    return destination, digest, len(files)


def arguments(description: str, argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=description)
    parser.add_argument("destination", nargs="?", type=Path, help="Output .zip file (defaults to dist/)")
    parser.add_argument("--output", type=Path, help="Alternative to the positional output path")
    args = parser.parse_args(argv)
    if args.destination and args.output:
        parser.error("Use either the positional output or --output")
    return args


def package_cli(*, source: bool, argv: list[str] | None = None) -> None:
    args = arguments("Package Forma source" if source else "Package Forma Linux x86-64 release", argv)
    try:
        suffix = "source" if source else "linux-x86_64"
        destination = args.output or args.destination or ROOT / "dist" / f"Forma-{version(ROOT)}-{suffix}.zip"
        path, digest, count = write_archive(ROOT, destination, source=source)
    except (PackagingError, OSError, KeyError, tomllib.TOMLDecodeError) as error:
        raise SystemExit(f"Packaging failed: {error}") from error
    print(path)
    print(f"{count} files; {path.stat().st_size} bytes")
    print(f"SHA256 {digest}")
    print(path.with_name(path.name + ".sha256"))


if __name__ == "__main__":
    package_cli(source=False)
