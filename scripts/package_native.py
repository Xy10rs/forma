#!/usr/bin/env python3
"""Package the verified Linux x86-64 executables as Debian and RPM packages.

Usage: python3 scripts/package_native.py [OUTPUT_DIR] [--format all|deb|rpm]

Requires Python 3.11+, binutils, desktop-file-utils, and dpkg-deb and/or
rpmbuild/rpm. No compilation, dependency installation, signing, or publishing
is performed. Repacking identical inputs with the same tool versions and
SOURCE_DATE_EPOCH produces identical package bytes.

The package dependency floor is deliberately conservative: Debian 13 and
current Fedora 44/45 library versions. It is not a claim that every older
library ABI is incompatible. ELF version needs are recorded separately.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
import tempfile

from package_release import (
    DEFAULT_EPOCH, RELEASE_TOOLCHAIN_FILE, ROOT, PackagingError, regular_file,
    toolchain_file, tree_files, validate_elf, version,
)

APP_ID = "io.forma.Studio"
HOMEPAGE = "https://github.com/Xy10rs/forma"
MAINTAINER = "Xy10rs <370499153+Xy10rs@users.noreply.github.com>"
BASELINE = {"glibc": "2.41", "gtk4": "4.18", "libadwaita": "1.7", "glib": "2.84", "cairo": "1.18", "graphene": "1.10.8"}
KNOWN_LIBRARIES = {
    "libadwaita-1.so.0", "libgtk-4.so.1", "libcairo.so.2", "libgio-2.0.so.0",
    "libgobject-2.0.so.0", "libglib-2.0.so.0", "libgraphene-1.0.so.0", "libgcc_s.so.1", "libc.so.6",
    "ld-linux-x86-64.so.2", "libm.so.6", "libpthread.so.0", "libdl.so.2", "librt.so.1",
}
DEB_DEPENDS = (
    "libc6 (>= 2.41), libgcc-s1, libgtk-4-1 (>= 4.18), "
    "libadwaita-1-0 (>= 1.7), libglib2.0-0t64 (>= 2.84), "
    "libcairo2 (>= 1.18), libgraphene-1.0-0 (>= 1.10.8), hicolor-icon-theme"
)
DESKTOP = f"""[Desktop Entry]
Version=1.0
Type=Application
Name=Forma
Comment=Visual application builder
Comment[ru]=Визуальный конструктор приложений
Exec=/usr/bin/forma %f
TryExec=/usr/bin/forma
Icon={APP_ID}
Terminal=false
StartupNotify=true
StartupWMClass={APP_ID}
Categories=Development;IDE;
Keywords=GTK;Rust;Visual;Builder;
"""
WRAPPER = '#!/bin/sh\nset -eu\nexec /usr/lib/forma/forma "$@"\n'


def run(arguments: list[str | Path], **kwargs) -> subprocess.CompletedProcess:
    return subprocess.run([str(argument) for argument in arguments], check=True, **kwargs)


def capture(arguments: list[str | Path]) -> str:
    return run(arguments, stdout=subprocess.PIPE, text=True, encoding="utf-8").stdout


def numeric_version(value: str) -> tuple[int, ...]:
    return tuple(int(part) for part in value.split("."))


def inspect_binary(path: Path) -> dict:
    validate_elf(path)
    dynamic = capture(["readelf", "--wide", "--dynamic", path])
    if re.search(r"\((?:RPATH|RUNPATH)\)", dynamic):
        raise PackagingError(f"Native packages must not contain a private RPATH/RUNPATH: {path.name}")
    libraries = sorted(re.findall(r"Shared library: \[([^\]]+)\]", dynamic))
    unknown = set(libraries) - KNOWN_LIBRARIES
    if unknown:
        raise PackagingError(f"Add package dependencies for new ELF libraries before packing: {sorted(unknown)}")
    versions = capture(["readelf", "--wide", "--version-info", path])
    needs = re.findall(r"Name: GLIBC_(\d+(?:\.\d+)+)\s+Flags:\s+(\S+)", versions)
    strong = sorted({value for value, flags in needs if flags != "WEAK"}, key=numeric_version)
    weak = sorted({value for value, flags in needs if flags == "WEAK"}, key=numeric_version)
    if not strong:
        raise PackagingError(f"Cannot determine the glibc ABI for {path.name}")
    if numeric_version(strong[-1]) > numeric_version(BASELINE["glibc"]):
        raise PackagingError(f"{path.name} requires glibc {strong[-1]}; update the supported package baseline first")
    return {
        "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
        "needed_libraries": libraries,
        "strong_glibc_versions": strong,
        "weak_glibc_versions": weak,
    }


def write(path: Path, data: str, mode: int = 0o644) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(data, encoding="utf-8")
    path.chmod(mode)


def copy(root: Path, relative: str | Path, destination: Path, mode: int = 0o644) -> None:
    source = regular_file(root, relative)
    destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, destination)
    destination.chmod(mode)


def normalize_tree(root: Path, epoch: int) -> None:
    for path in sorted(root.rglob("*")):
        if path.is_symlink():
            raise PackagingError(f"Unexpected staging symlink: {path.relative_to(root)}")
        if path.is_dir():
            path.chmod(0o755)
        os.utime(path, (epoch, epoch))
    root.chmod(0o755)
    os.utime(root, (epoch, epoch))


def stage_payload(root: Path, payload: Path, release: str, epoch: int) -> dict:
    app = payload / "usr/lib/forma"
    doc = payload / "usr/share/doc/forma"
    abi = {}
    for relative in ("bin/forma-studio", "example/forma_output"):
        source = regular_file(root, relative)
        abi[relative] = inspect_binary(source)
        copy(root, relative, app / relative, 0o755)
    for relative in ("forma", "scripts/launch.sh"):
        copy(root, relative, app / relative, 0o755)
    for name in ("Cargo.toml", "Cargo.lock", "project.json", "README.md", "LICENSE"):
        copy(root, "example/" + name, app / "example" / name)
    copy(root, toolchain_file(root), app / "example" / RELEASE_TOOLCHAIN_FILE)
    for name in ("example/src", "example/tests"):
        for relative in tree_files(root, name, {".rs", ".py", ".sh", ".png", ".svg", ".txt", ".json"}):
            copy(root, relative, app / relative)
    for name in ("LICENSE", "THIRD_PARTY_NOTICES.md", "README.md", "README.ru.md", "CHANGELOG.md"):
        copy(root, name, doc / name)
    for name in ("CONTRIBUTING.md", "SECURITY.md", "SUPPORT.md", "CODE_OF_CONDUCT.md", "GOVERNANCE.md", "AUTHORS.md", "editor.png", "customization.png"):
        if (root / name).exists():
            copy(root, name, doc / name)
    copy(root, "LICENSE", doc / "copyright")
    for relative in tree_files(root, "examples", {".json", ".md"}):
        copy(root, relative, doc / relative)
    for name, suffixes in (("licenses", None), ("docs", {".md", ".txt", ".png", ".svg", ".jpg", ".jpeg", ".webp", ".pdf"})):
        for relative in tree_files(root, name, suffixes):
            copy(root, relative, doc / relative)
    write(payload / "usr/bin/forma", WRAPPER, 0o755)
    desktop = payload / f"usr/share/applications/{APP_ID}.desktop"
    write(desktop, DESKTOP)
    copy(root, f"assets/{APP_ID}.svg", payload / f"usr/share/icons/hicolor/scalable/apps/{APP_ID}.svg")
    info = {
        "application": "Forma", "version": version(root), "package_release": release,
        "architecture": "x86_64", "source_date_epoch": epoch,
        "package_library_baseline": BASELINE,
        "baseline_note": "Conservative package support floor; distinct from the executable's direct ELF symbol minimum.",
        "elf": abi,
    }
    write(doc / "BUILD-INFO.json", json.dumps(info, sort_keys=True, indent=2) + "\n")
    run(["desktop-file-validate", desktop])
    output = capture([app / "bin/forma-studio", "--version"]).strip()
    if output != "Forma " + version(root):
        raise PackagingError(f"The staged binary does not match Cargo.toml: {output!r}")
    normalize_tree(payload, epoch)
    return info


def build_deb(payload: Path, temporary: Path, package_version: str, release: str, epoch: int, env: dict) -> Path:
    stage = temporary / "deb-root"
    shutil.copytree(payload, stage)
    files = sorted(path for path in stage.rglob("*") if path.is_file())
    installed_size = math.ceil(sum(path.stat().st_size for path in files) / 1024)
    write(stage / "DEBIAN/control", f"""Package: forma
Version: {package_version}-{release}
Section: devel
Priority: optional
Architecture: amd64
Maintainer: {MAINTAINER}
Homepage: {HOMEPAGE}
Installed-Size: {installed_size}
Depends: {DEB_DEPENDS}
Recommends: python3
Suggests: build-essential, pkg-config, libgtk-4-dev, libadwaita-1-dev
Description: Visual builder for GTK applications
 Arrange connected blocks, edit layouts, preview applications, and export
 Rust projects or native executables. Includes English and Russian interfaces.
 .
 This upstream binary package targets Debian 13 or newer with the declared
 library versions. Cargo, rustc and native development tools are needed to
 build exported applications; Python blocks require python3.
 .
 Forma code, documentation, and release materials were created with AI assistance.
""")
    checksums = "".join(f"{hashlib.md5(path.read_bytes()).hexdigest()}  {path.relative_to(stage).as_posix()}\n" for path in files)
    write(stage / "DEBIAN/md5sums", checksums)
    normalize_tree(stage, epoch)
    destination = temporary / f"forma_{package_version}-{release}_amd64.deb"
    run(["dpkg-deb", "--root-owner-group", "--uniform-compression", "-Zxz", "-z9", "--threads-max=1", "--build", stage, destination], env=env)
    fields = capture(["dpkg-deb", "--field", destination, "Package", "Version", "Architecture", "Depends"])
    if "Architecture: amd64" not in fields or DEB_DEPENDS not in fields:
        raise PackagingError("Debian package metadata validation failed")
    return destination


def make_payload_tar(payload: Path, path: Path, epoch: int) -> None:
    with tarfile.open(path, "w:xz", format=tarfile.PAX_FORMAT, preset=6) as archive:
        for source in sorted(payload.rglob("*")):
            name = source.relative_to(payload).as_posix()
            info = archive.gettarinfo(str(source), name)
            info.uid = info.gid = 0
            info.uname = info.gname = "root"
            info.mtime = epoch
            info.pax_headers = {}
            if source.is_file():
                with source.open("rb") as stream:
                    archive.addfile(info, stream)
            else:
                archive.addfile(info)


def build_rpm(payload: Path, temporary: Path, package_version: str, release: str, epoch: int, env: dict) -> Path:
    top = temporary / "rpm"
    for directory in ("BUILD", "BUILDROOT", "RPMS", "SOURCES", "SPECS", "SRPMS"):
        (top / directory).mkdir(parents=True)
    make_payload_tar(payload, top / "SOURCES/payload.tar.xz", epoch)
    spec = top / "SPECS/forma.spec"
    license_names = {"LICENSE", "copyright", "THIRD_PARTY_NOTICES.md", "licenses"}
    doc_entries = "\n".join(
        "%doc /usr/share/doc/forma/" + path.name
        for path in sorted((payload / "usr/share/doc/forma").iterdir())
        if path.name not in license_names
    )
    # Preserve the already tested ELF bytes: no stripping, debug-package creation,
    # build-ID relinking, or documentation recompression during repackaging.
    write(spec, f"""%global debug_package %{{nil}}
%global __os_install_post %{{nil}}
%global _build_id_links none
%global _binary_payload w9.xzdio
%global _binary_filedigest_algorithm 8
%global use_source_date_epoch_as_buildtime 1
%global build_mtime_policy clamp_to_source_date_epoch
%global _buildhost reproducible

Name: forma
Version: {package_version}
Release: {release}
Summary: Visual builder for GTK applications
License: MIT AND Apache-2.0 AND Unicode-3.0 AND (Apache-2.0 WITH LLVM-exception)
URL: {HOMEPAGE}
Packager: {MAINTAINER}
Source0: payload.tar.xz
BuildArch: x86_64
Requires: glibc >= 2.41
Requires: gtk4 >= 4.18
Requires: libadwaita >= 1.7
Requires: glib2 >= 2.84
Requires: cairo >= 1.18
Requires: graphene >= 1.10.8
Requires: hicolor-icon-theme
Requires: coreutils
Requires: grep
Recommends: python3
Suggests: gcc, pkgconf-pkg-config, gtk4-devel, libadwaita-devel

%description
Arrange connected blocks, edit layouts, preview applications, and export
Rust projects or native executables. Includes English and Russian interfaces.
This upstream binary package targets Fedora 44/45 with the declared libraries.
Building exported applications requires Cargo, rustc and native development
tools. Python blocks require python3.
Forma code, documentation, and release materials were created with AI assistance.

%prep

%build

%install
mkdir -p "%{{buildroot}}"
tar -xJf "%{{SOURCE0}}" -C "%{{buildroot}}"

%files
%defattr(-,root,root,-)
/usr/bin/forma
/usr/lib/forma
/usr/share/applications/{APP_ID}.desktop
/usr/share/icons/hicolor/scalable/apps/{APP_ID}.svg
%dir /usr/share/doc/forma
{doc_entries}
%license /usr/share/doc/forma/LICENSE
%license /usr/share/doc/forma/copyright
%license /usr/share/doc/forma/THIRD_PARTY_NOTICES.md
%license /usr/share/doc/forma/licenses
""")
    run(["rpmbuild", "--define", f"_topdir {top}", "--target", "x86_64", "-bb", spec], env=env)
    destination = top / "RPMS/x86_64" / f"forma-{package_version}-{release}.x86_64.rpm"
    run(["rpmkeys", "--checksig", "--nosignature", destination], env=env)
    requires = run(["rpm", "--query", "--package", "--requires", destination], env=env, stdout=subprocess.PIPE, text=True).stdout
    for requirement in ("glibc >= 2.41", "gtk4 >= 4.18", "libadwaita >= 1.7", "glib2 >= 2.84", "graphene >= 1.10.8", "libgtk-4.so.1()(64bit)", "libadwaita-1.so.0()(64bit)", "libgraphene-1.0.so.0()(64bit)"):
        if requirement not in requires.splitlines():
            raise PackagingError(f"RPM dependency generation missed {requirement}")
    return destination


def publish_local(source: Path, directory: Path, epoch: int) -> Path:
    destination = directory / source.name
    with tempfile.NamedTemporaryFile(prefix=".forma-native-", dir=directory, delete=False) as stream:
        temporary = Path(stream.name)
        try:
            with source.open("rb") as original:
                shutil.copyfileobj(original, stream)
            stream.flush()
            os.fsync(stream.fileno())
            temporary.chmod(0o644)
            os.utime(temporary, (epoch, epoch))
            os.replace(temporary, destination)
        finally:
            temporary.unlink(missing_ok=True)
    digest = hashlib.sha256(destination.read_bytes()).hexdigest()
    checksum = destination.with_name(destination.name + ".sha256")
    write(checksum, f"{digest}  {destination.name}\n")
    os.utime(checksum, (epoch, epoch))
    print(f"{destination}\nSHA256 {digest}")
    return destination


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("output_dir", nargs="?", type=Path, default=ROOT / "dist")
    parser.add_argument("--format", choices=("all", "deb", "rpm"), default="all")
    parser.add_argument("--release", default="1", help="numeric package revision (default: 1)")
    args = parser.parse_args()
    try:
        package_version = version(ROOT)
        if not re.fullmatch(r"\d+\.\d+\.\d+", package_version):
            raise PackagingError("Native packages currently require a stable MAJOR.MINOR.PATCH version")
        if not re.fullmatch(r"[1-9]\d*", args.release):
            raise PackagingError("The package revision must be a positive integer")
        epoch = int(os.environ.get("SOURCE_DATE_EPOCH", str(DEFAULT_EPOCH)))
        if not 0 <= epoch <= 0xFFFFFFFF:
            raise PackagingError("SOURCE_DATE_EPOCH must fit an unsigned 32-bit Unix timestamp")
        tools = ["readelf", "desktop-file-validate"]
        if args.format in ("all", "deb"):
            tools += ["dpkg-deb"]
        if args.format in ("all", "rpm"):
            tools += ["rpmbuild", "rpm", "rpmkeys", "tar", "xz"]
        missing = [tool for tool in tools if shutil.which(tool) is None]
        if missing:
            raise PackagingError("Required packaging tools are missing: " + ", ".join(missing))
        output = args.output_dir.resolve()
        output.mkdir(parents=True, exist_ok=True)
        env = dict(os.environ, SOURCE_DATE_EPOCH=str(epoch), TZ="UTC", LC_ALL="C", LANG="C")
        with tempfile.TemporaryDirectory(prefix="forma-native-") as name:
            temporary = Path(name)
            payload = temporary / "payload"
            info = stage_payload(ROOT, payload, args.release, epoch)
            artifacts = []
            if args.format in ("all", "deb"):
                artifacts.append(build_deb(payload, temporary, package_version, args.release, epoch, env))
            if args.format in ("all", "rpm"):
                artifacts.append(build_rpm(payload, temporary, package_version, args.release, epoch, env))
            for artifact in artifacts:
                publish_local(artifact, output, epoch)
            print("Conservative package library baseline: " + ", ".join(f"{name}>={value}" for name, value in BASELINE.items()))
            print("Staged --version, desktop entry, ELF headers, and package metadata validated.")
            print("Direct strong glibc symbol maximum: " + max((item["strong_glibc_versions"][-1] for item in info["elf"].values()), key=numeric_version))
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"Native packaging failed: {error}\n")


if __name__ == "__main__":
    main()
