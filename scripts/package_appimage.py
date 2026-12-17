#!/usr/bin/env python3
"""Build a genuine, relocatable type-2 AppImage using pinned official tools.

The binary must already be built. Native libraries are resolved from --sysroot
(or the installed system); all copied files must have Debian package provenance.
glibc, its loader, and GPU drivers stay on the host. Build tools are cached outside
the source payload. A detailed bundle-manifest.json is retained for the separate
native-source companion packager.
"""
from __future__ import annotations

import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import urllib.request

from package_release import ROOT, DEFAULT_EPOCH, PackagingError, collect_files, file_sha256, validate_elf, version

HOST_LIBS = {
    "libc.so.6", "libm.so.6", "libmvec.so.1", "libresolv.so.2", "libpthread.so.0",
    "libdl.so.2", "librt.so.1", "libutil.so.1", "libanl.so.1", "libnss_files.so.2",
    "libnss_dns.so.2", "ld-linux-x86-64.so.2",
}


def run(command: list[str], **kwargs) -> str:
    return subprocess.check_output(command, text=True, stderr=subprocess.STDOUT, **kwargs)


def control_fields(text: str) -> dict[str, str]:
    return dict(line.split(": ", 1) for line in text.splitlines()
                if ": " in line and not line.startswith(" "))


def package_record(fields: dict[str, str]) -> dict[str, str]:
    source = fields.get("Source", fields["Package"])
    match = re.fullmatch(r"(\S+)(?: \(([^)]+)\))?", source)
    if not match:
        raise PackagingError(f"Invalid Debian Source field: {source}")
    return {"name": fields["Package"], "version": fields["Version"],
            "source_package": match[1], "source_version": match[2] or fields["Version"]}


def deb_index(directory: Path) -> tuple[dict[str, str], dict[str, dict]]:
    """Read ownership from authenticated .debs, also for a non-installed sysroot."""
    def inspect(path: Path):
        record = package_record(control_fields(run(["dpkg-deb", "-f", str(path)])))
        paths = []
        for line in run(["dpkg-deb", "-c", str(path)]).splitlines():
            fields = line.split(None, 5)
            if len(fields) == 6 and not fields[0].startswith("d"):
                paths.append(fields[5].split(" -> ", 1)[0].removeprefix("./"))
        return record, paths
    owners, packages = {}, {}
    with ThreadPoolExecutor(max_workers=8) as pool:
        for record, paths in pool.map(inspect, sorted(directory.glob("*.deb"))):
            name = record["name"]
            if name in packages and packages[name]["version"] != record["version"]:
                raise PackagingError(f"Multiple cached versions of {name}; use an unambiguous --debs-dir")
            packages[name] = record
            owners.update((path, name) for path in paths)
    if not packages:
        raise PackagingError(f"No Debian packages found in {directory}")
    return owners, packages


class Bundle:
    def __init__(self, sysroot: Path, appdir: Path, debs: Path | None):
        self.sysroot = sysroot.resolve()
        self.appdir = appdir
        self.owners, self.packages = deb_index(debs) if debs else ({}, {})
        self.files: dict[str, dict] = {}
        self.used: set[str] = set()
        self.elfs: set[Path] = set()
        self.library_env = os.environ.copy()
        self.library_env["LD_LIBRARY_PATH"] = ":".join(str(self.sysroot / p) for p in (
            "usr/lib/x86_64-linux-gnu", "lib/x86_64-linux-gnu", "usr/lib"))

    def resolve(self, path: Path) -> Path:
        """Resolve sysroot absolute links inside that sysroot, never on the host."""
        for _ in range(40):
            parts = path.relative_to(self.sysroot).parts
            current = self.sysroot
            for index, part in enumerate(parts):
                current /= part
                if current.is_symlink():
                    target = Path(os.readlink(current))
                    current = self.sysroot / str(target).lstrip("/") if target.is_absolute() else current.parent / target
                    path = Path(os.path.normpath(current.joinpath(*parts[index + 1:])))
                    break
            else:
                if not current.is_file():
                    raise PackagingError(f"Missing native file: {current}")
                return current
        raise PackagingError(f"Symlink loop: {path}")

    def owner(self, path: Path) -> str:
        relative = path.relative_to(self.sysroot).as_posix()
        if relative not in self.owners:
            if self.sysroot != Path("/"):
                raise PackagingError(f"No cached Debian package owns {relative}")
            answer = run(["dpkg-query", "-S", "/" + relative]).splitlines()[0]
            name = answer.split(": ", 1)[0].split(":", 1)[0]
            details = run(["dpkg-query", "-W", "-f=${Package}\n${Version}\n${source:Package}\n${source:Version}\n", name]).splitlines()
            self.packages[name] = dict(zip(("name", "version", "source_package", "source_version"), details))
            self.owners[relative] = name
        return self.owners[relative]

    def copy(self, source: Path, relative: str | Path) -> Path:
        source = self.resolve(source)
        name = self.owner(source)
        destination = self.appdir / relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, destination)
        destination.chmod(0o755 if source.stat().st_mode & 0o111 else 0o644)
        entry = {"path": Path(relative).as_posix(), "package": name,
                 "source_path": "/" + source.relative_to(self.sysroot).as_posix(),
                 "sha256": file_sha256(destination)}
        self.files[entry["path"]] = entry
        self.used.add(name)
        if source.read_bytes()[:4] == b"\x7fELF":
            self.elfs.add(destination)
        return destination

    def tree(self, relative: str, destination: str | None = None):
        directory = self.sysroot / relative
        if not directory.is_dir():
            raise PackagingError(f"Required native resource directory is missing: {directory}")
        for path in sorted(directory.rglob("*")):
            # Post-install caches are generated locally and have no dpkg owner.
            # Schemas are recompiled below; icon/font caches are optional.
            if path.name in {"gschemas.compiled", "icon-theme.cache", ".uuid"}:
                continue
            if path.is_file() or path.is_symlink() and not path.is_dir():
                self.copy(path, Path(destination or relative) / path.relative_to(directory))

    def dependencies(self, inputs: list[Path]):
        for binary in inputs:
            output = run(["ldd", str(binary)], env=self.library_env)
            if "not found" in output:
                raise PackagingError(f"Unresolved dependencies for {binary}:\n{output}")
            for name, target in re.findall(r"^\s*(\S+) => (\S+) \(", output, re.M):
                if name in HOST_LIBS:
                    continue
                source = Path(target)
                if not source.is_relative_to(self.sysroot):
                    raise PackagingError(f"Dependency escapes sysroot: {name} => {target}")
                self.copy(source, "usr/lib/" + name)

    def notices(self):
        documented = set()
        while self.used - documented:
            name = sorted(self.used - documented)[0]
            source = self.sysroot / "usr/share/doc" / name / "copyright"
            relative = "usr/share/doc/forma/native-licenses/" + name + "/copyright"
            self.copy(source, relative)
            self.packages[name]["copyright"] = relative
            documented.add(name)
        common = self.sysroot / "usr/share/common-licenses"
        if not common.is_dir():
            common = Path("/usr/share/common-licenses")
        destination = self.appdir / "usr/share/doc/forma/native-licenses/common-licenses"
        destination.mkdir(parents=True)
        for path in sorted(common.iterdir()):
            if path.is_file():
                shutil.copyfile(path, destination / path.name)

    def minimum_glibc(self) -> str:
        requirements = []
        for binary in self.elfs:
            text = run(["readelf", "--version-info", str(binary)])
            requirements.extend(tuple(map(int, value.split("."))) for value in re.findall(r"GLIBC_([0-9.]+)", text))
        return ".".join(map(str, max(requirements)))


def tool_file(config: dict, directory: Path) -> Path:
    directory.mkdir(parents=True, exist_ok=True)
    path = directory / config["url"].rsplit("/", 1)[1]
    if not path.exists():
        temporary = path.with_name(path.name + ".part")
        try:
            with urllib.request.urlopen(config["url"], timeout=90) as response, temporary.open("wb") as output:
                shutil.copyfileobj(response, output)
            if file_sha256(temporary) != config["sha256"]:
                raise PackagingError(f"Downloaded tool checksum mismatch: {path.name}")
            temporary.replace(path)
        finally:
            temporary.unlink(missing_ok=True)
    if file_sha256(path) != config["sha256"]:
        raise PackagingError(f"Cached tool checksum mismatch: {path}")
    path.chmod(0o755)
    return path


def stage(args, build: Path) -> tuple[Path, dict]:
    appdir = build / "Forma.AppDir"
    if appdir.exists():
        shutil.rmtree(appdir)
    appdir.mkdir(parents=True)
    native = Bundle(args.sysroot, appdir, args.debs_dir)
    binary = ROOT / "bin/forma-studio"
    validate_elf(binary)
    (appdir / "usr/bin").mkdir(parents=True)
    shutil.copyfile(binary, appdir / "usr/bin/forma-studio")
    (appdir / "usr/bin/forma-studio").chmod(0o755)
    native.elfs.add(appdir / "usr/bin/forma-studio")
    query = args.sysroot / "usr/lib/x86_64-linux-gnu/gdk-pixbuf-2.0/gdk-pixbuf-query-loaders"
    native.copy(query, "usr/bin/gdk-pixbuf-query-loaders")
    loaders = "usr/lib/x86_64-linux-gnu/gdk-pixbuf-2.0/2.10.0/loaders"
    native.tree(loaders, "usr/lib/gdk-pixbuf-2.0/2.10.0/loaders")
    native.dependencies([binary, query] + sorted((args.sysroot / loaders).glob("*.so")))
    for directory in ("usr/share/glib-2.0/schemas", "usr/share/icons/Adwaita", "usr/share/fonts/truetype/dejavu"):
        native.tree(directory)
    for language in ("ru", "en", "en_GB"):
        for catalog in ("gtk40", "libadwaita", "glib20", "gdk-pixbuf", "gsettings-desktop-schemas"):
            relative = f"usr/share/locale/{language}/LC_MESSAGES/{catalog}.mo"
            if (args.sysroot / relative).is_file():
                native.copy(args.sysroot / relative, relative)
    run([str(args.sysroot / "usr/bin/glib-compile-schemas"), str(appdir / "usr/share/glib-2.0/schemas")], env=native.library_env)
    native.notices()
    for relative in collect_files(ROOT, source=True):
        destination = appdir / "usr/share/forma/source" / relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(ROOT / relative, destination)
    config = ROOT / "packaging/appimage"
    shutil.copyfile(config / "runtime-NOTICES.txt", appdir / "usr/share/doc/forma/native-licenses/runtime-NOTICES.txt")
    for source, relative in ((config / "AppRun", "AppRun"), (config / "io.forma.Studio.desktop", "io.forma.Studio.desktop"),
                             (ROOT / "assets/io.forma.Studio.svg", "io.forma.Studio.svg"), (config / "fonts.conf", "etc/fonts/fonts.conf")):
        destination = appdir / relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, destination)
    (appdir / "AppRun").chmod(0o755)
    (appdir / ".DirIcon").symlink_to("io.forma.Studio.svg")
    icons = appdir / "usr/share/icons/hicolor/scalable/apps"
    icons.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(ROOT / "assets/io.forma.Studio.svg", icons / "io.forma.Studio.svg")
    tools = json.loads((config / "tools.json").read_text())
    manifest = {"format": 1, "application": "Forma", "version": version(ROOT), "architecture": "x86_64",
                "minimum_glibc": native.minimum_glibc(), "runtime": tools["runtime"], "appimagetool": tools["appimagetool"],
                "packages": [native.packages[name] for name in sorted(native.used)],
                "files": [native.files[name] for name in sorted(native.files)]}
    text = json.dumps(manifest, ensure_ascii=False, indent=2) + "\n"
    (build / "bundle-manifest.json").write_text(text)
    (appdir / "usr/share/doc/forma/bundle-manifest.json").write_text(text)
    (appdir / "usr/share/doc/forma/APPIMAGE-README.txt").write_text(
        f"Forma {version(ROOT)} — x86-64 Linux AppImage\n\n"
        "AI assistance disclosure: Forma's own code, documentation, and release\n"
        "materials were written with the help of artificial intelligence (AI).\n\n"
        f"Requires glibc {manifest['minimum_glibc']} or newer and an X11/Wayland desktop.\n"
        "GTK, Libadwaita, image loaders, icons, schemas, and a fallback font are included.\n"
        "The host supplies glibc, the dynamic loader and graphics drivers. Cairo is the\n"
        "default renderer; GSK_RENDERER may override it. Rust/Cargo, Python, and native\n"
        "development packages are still required for user code and exported builds.\n\n"
        f"Without FUSE: ./Forma-{version(ROOT)}-x86_64.AppImage --appimage-extract-and-run\n"
        f"Or: ./Forma-{version(ROOT)}-x86_64.AppImage --appimage-extract; ./squashfs-root/AppRun\n\n"
        "Forma source: usr/share/forma/source (including LICENSE and Rust notices).\n"
        "Native licenses: usr/share/doc/forma/native-licenses. The matching release\n"
        f"also provides Forma-{version(ROOT)}-AppImage-sources.tar.xz with native-library sources,\n"
        "Debian patches and runtime source/build information. See bundle-manifest.json\n"
        "for exact binary package versions and checksums.\n", encoding="utf-8")
    return appdir, manifest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", nargs="?", type=Path, default=ROOT / "dist" / f"Forma-{version(ROOT)}-x86_64.AppImage")
    parser.add_argument("--sysroot", type=Path, default=Path("/"))
    parser.add_argument("--debs-dir", type=Path, help="Cached .deb files which populated a non-installed sysroot")
    parser.add_argument("--tools-dir", type=Path, default=ROOT / "build/appimage-tools")
    parser.add_argument("--build-dir", type=Path, default=ROOT / "build/appimage")
    parser.add_argument("--stage-only", action="store_true", help="Prepare AppDir/manifest without producing SquashFS")
    args = parser.parse_args()
    args.sysroot = args.sysroot.resolve()
    args.build_dir = args.build_dir.resolve()
    args.build_dir.mkdir(parents=True, exist_ok=True)
    try:
        appdir, manifest = stage(args, args.build_dir)
        print(f"AppDir: {appdir}\nNative packages: {len(manifest['packages'])}\nMinimum glibc: {manifest['minimum_glibc']}", flush=True)
        if args.stage_only:
            return
        tools = json.loads((ROOT / "packaging/appimage/tools.json").read_text())
        packager = tool_file(tools["appimagetool"], args.tools_dir.resolve())
        runtime = tool_file(tools["runtime"], args.tools_dir.resolve())
        epoch = int(os.environ.get("SOURCE_DATE_EPOCH", DEFAULT_EPOCH))
        for path in sorted(appdir.rglob("*"), reverse=True) + [appdir]:
            os.utime(path, (epoch, epoch), follow_symlinks=False)
        output = args.output.resolve()
        output.parent.mkdir(parents=True, exist_ok=True)
        environment = os.environ.copy()
        environment.update({"APPIMAGE_EXTRACT_AND_RUN": "1", "ARCH": "x86_64", "SOURCE_DATE_EPOCH": str(epoch)})
        with tempfile.TemporaryDirectory(prefix=".forma-appimage-", dir=output.parent) as temporary:
            candidate = Path(temporary) / output.name
            subprocess.run([str(packager), "--no-appstream", "--runtime-file", str(runtime), "--comp", "zstd",
                            "--mksquashfs-opt", "-processors", "--mksquashfs-opt", "2", str(appdir), str(candidate)],
                           env=environment, check=True)
            candidate.chmod(0o755)
            validate_elf(candidate)
            checksum = file_sha256(candidate)
            candidate.replace(output)
        output.with_name(output.name + ".sha256").write_text(f"{checksum}  {output.name}\n")
        print(f"Created {output} ({output.stat().st_size} bytes)\nSHA256 {checksum}")
    except (PackagingError, OSError, subprocess.CalledProcessError, ValueError) as error:
        details = f"\n{error.output[-4000:]}" if isinstance(error, subprocess.CalledProcessError) and error.output else ""
        parser.exit(1, f"AppImage packaging failed: {error}{details}\n")


if __name__ == "__main__":
    main()
