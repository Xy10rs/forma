#!/usr/bin/env python3
"""Package the exact native sources and notices for the pinned Forma AppImage.

This is a source collector, not a compiler or a dependency resolver. The checked-in
manifest pins every download. A changed AppImage dependency/version must receive
an explicitly updated source manifest before this helper can produce an archive.
"""
from __future__ import annotations

import argparse
import hashlib
import io
import json
import os
from pathlib import Path, PurePosixPath
import re
import tarfile
import tempfile
import tomllib
import urllib.parse
import urllib.request

ROOT = Path(__file__).resolve().parent.parent
MAX_JSON = 8 * 1024 * 1024
MAX_NOTICE = 2 * 1024 * 1024
MAX_DOWNLOAD = 2 * 1024 * 1024 * 1024
HASH = re.compile(r"[0-9a-f]{64}\Z")
DOWNLOAD_HOSTS = {
    "deb.debian.org", "security.debian.org", "snapshot.debian.org",
    "github.com", "codeload.github.com", "raw.githubusercontent.com",
    "musl.libc.org", "zlib.net", "distfiles.alpinelinux.org",
}
PACKAGE_FIELDS = ("name", "version", "source_package", "source_version")


class SourceError(ValueError):
    """An input cannot substantiate the sources for this AppImage."""


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def read_json(path: Path) -> dict:
    with path.open("rb") as stream:
        payload = stream.read(MAX_JSON + 1)
    if len(payload) > MAX_JSON:
        raise SourceError(f"JSON input exceeds 8 MiB: {path}")
    value = json.loads(payload)
    if not isinstance(value, dict):
        raise SourceError(f"Expected a JSON object: {path}")
    return value


def relative_path(value: str) -> str:
    if not isinstance(value, str) or not value or "\\" in value:
        raise SourceError(f"Invalid archive path: {value!r}")
    path = PurePosixPath(value)
    if path.is_absolute() or any(part in {"", ".", ".."} for part in value.split("/")):
        raise SourceError(f"Unsafe archive path: {value!r}")
    if any(ord(char) < 32 or ord(char) == 127 for char in value):
        raise SourceError(f"Control character in archive path: {value!r}")
    return value


def regular_below(root: Path, relative: str) -> Path:
    relative_path(relative)
    path = root / relative
    try:
        resolved = path.resolve(strict=True)
    except OSError as error:
        raise SourceError(f"Required file is missing: {relative}") from error
    if not resolved.is_relative_to(root.resolve()) or not resolved.is_file():
        raise SourceError(f"File escapes its input directory: {relative}")
    return resolved


def package_key(package: dict) -> tuple[str, ...]:
    values = tuple(package.get(field) for field in PACKAGE_FIELDS)
    if any(not isinstance(value, str) or not value for value in values):
        raise SourceError("Every package needs binary and source names and versions")
    return values


def validate_coverage(manifest: dict, bundle: dict) -> None:
    if manifest.get("format") != 1:
        raise SourceError("Unsupported native source-manifest format")
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(?:[-+][0-9A-Za-z.-]+)?", manifest.get("version", "")):
        raise SourceError("Invalid Forma version in source manifest")
    if manifest.get("version") != bundle.get("version"):
        raise SourceError("Forma versions in the source and bundle manifests differ")
    expected = {package_key(p) for p in manifest["packages"]}
    actual = {package_key(p) for p in bundle["packages"]}
    if len(expected) != len(manifest["packages"]) or len(actual) != len(bundle["packages"]):
        raise SourceError("Duplicate package entries in a manifest")
    if expected != actual:
        missing = sorted(actual - expected)
        extra = sorted(expected - actual)
        raise SourceError(f"Source coverage differs from the AppImage; uncovered={missing}, extra={extra}")
    sources = {(p["name"], p["version"]) for p in manifest["debian_sources"]}
    if len(sources) != len(manifest["debian_sources"]):
        raise SourceError("Duplicate Debian source package entries")
    if sources != {(p[2], p[3]) for p in expected}:
        raise SourceError("The source package list does not cover every bundled native package")
    for field in ("version", "commit", "sha256"):
        if manifest["runtime"].get(field) != bundle["runtime"].get(field):
            raise SourceError(f"AppImage runtime {field} does not match its source record")


def validate_artifacts(manifest: dict) -> dict[str, dict]:
    result = {}
    for artifact in manifest["artifacts"]:
        path = relative_path(artifact["path"])
        if not path.startswith("sources/") or path in result:
            raise SourceError(f"Duplicate or misplaced source artifact: {path}")
        if not HASH.fullmatch(artifact["sha256"]):
            raise SourceError(f"Missing SHA-256 for {path}")
        size = artifact["size_bytes"]
        if not isinstance(size, int) or isinstance(size, bool) or not 0 < size <= MAX_DOWNLOAD:
            raise SourceError(f"Invalid source size for {path}")
        url = urllib.parse.urlsplit(artifact["url"])
        if (url.scheme != "https" or url.hostname not in DOWNLOAD_HOSTS
                or url.username or url.password or url.fragment):
            raise SourceError(f"Source URL is not an approved public HTTPS origin: {path}")
        result[path] = artifact
    for source in manifest["debian_sources"]:
        paths = source["artifacts"]
        if not paths or len(set(paths)) != len(paths) or any(p not in result for p in paths):
            raise SourceError(f"Missing source artifact for {source['name']}")
        if len([p for p in paths if p.endswith(".dsc")]) != 1:
            raise SourceError(f"Expected one Debian .dsc for {source['name']}")
    notice_paths = {notice["path"] for notice in manifest["notices"]}
    if len(notice_paths) != len(manifest["notices"]):
        raise SourceError("Duplicate original-license notice entries")
    for component in manifest["runtime"]["components"]:
        if component["source_archive"] not in result:
            raise SourceError(f"Missing runtime component source: {component['name']}")
        if not component.get("notices") or not set(component["notices"]) <= notice_paths:
            raise SourceError(f"Missing runtime component license: {component['name']}")
    return result


def cache_path(cache: Path, artifact: dict) -> Path:
    return cache / "artifacts" / artifact["sha256"] / PurePosixPath(artifact["path"]).name


def fetch_artifact(artifact: dict, cache: Path, *, offline: bool = False) -> Path:
    target = cache_path(cache, artifact)
    if target.exists():
        if (target.is_symlink() or target.stat().st_size != artifact["size_bytes"]
                or sha256(target) != artifact["sha256"]):
            raise SourceError(f"Cached source is corrupt; remove this file and retry: {target}")
        return target
    if offline:
        raise SourceError(f"Source is not cached for offline packaging: {artifact['path']}")
    target.parent.mkdir(parents=True, exist_ok=True)
    descriptor, temporary_name = tempfile.mkstemp(prefix=".download-", dir=target.parent)
    temporary = Path(temporary_name)
    try:
        digest = hashlib.sha256()
        size = 0
        request = urllib.request.Request(artifact["url"], headers={"User-Agent": "Forma-source-collector/1.0"})
        with os.fdopen(descriptor, "wb") as output, urllib.request.urlopen(request, timeout=45) as response:
            if urllib.parse.urlsplit(response.url).scheme != "https":
                raise SourceError("A source download redirected away from HTTPS")
            for block in iter(lambda: response.read(1024 * 1024), b""):
                size += len(block)
                if size > artifact["size_bytes"]:
                    raise SourceError(f"Source exceeds its pinned size: {artifact['path']}")
                output.write(block)
                digest.update(block)
        if size != artifact["size_bytes"] or digest.hexdigest() != artifact["sha256"]:
            raise SourceError(f"Source checksum/size does not match: {artifact['path']}")
        os.replace(temporary, target)
    finally:
        temporary.unlink(missing_ok=True)
    return target


def dsc_fields(text: str) -> dict[str, str]:
    # Debian source control files are normally OpenPGP clear-signed. Their exact
    # bytes were already checked against the pinned Debian Sources SHA-256.
    text = text.split("-----BEGIN PGP SIGNATURE-----", 1)[0]
    lines = text.splitlines()
    start = next((i for i, line in enumerate(lines) if line.startswith("Format:")), None)
    if start is None:
        raise SourceError("Debian source control file has no Format field")
    fields: dict[str, str] = {}
    previous = None
    for line in lines[start:]:
        if line.startswith((" ", "\t")) and previous:
            fields[previous] += "\n" + line.strip()
        elif ":" in line:
            previous, value = line.split(":", 1)
            fields[previous] = value.strip()
    return fields


def verify_debian_sources(manifest: dict, artifacts: dict[str, dict], cached: dict[str, Path]) -> None:
    for source in manifest["debian_sources"]:
        dsc = next(p for p in source["artifacts"] if p.endswith(".dsc"))
        fields = dsc_fields(cached[dsc].read_text(encoding="utf-8"))
        if fields.get("Source") != source["name"] or fields.get("Version") != source["version"]:
            raise SourceError(f"Debian .dsc identity does not match {source['name']}")
        described = {}
        for line in fields.get("Checksums-Sha256", "").splitlines():
            if line.strip():
                digest, size, filename = line.split()
                described[filename] = (digest, int(size))
        included = {
            PurePosixPath(path).name: (artifacts[path]["sha256"], artifacts[path]["size_bytes"])
            for path in source["artifacts"] if path != dsc
        }
        if not described or described != included:
            raise SourceError(f"Incomplete Debian source set for {source['name']}: .dsc payload differs")


def notice_bytes(notice: dict, appdir: Path, cached: dict[str, Path]) -> bytes:
    if notice["origin"] == "appdir":
        path = regular_below(appdir, notice["source"])
        with path.open("rb") as stream:
            payload = stream.read(MAX_NOTICE + 1)
    elif notice["origin"] == "archive":
        relative_path(notice["member"])
        with tarfile.open(cached[notice["source"]], "r:*") as archive:
            member = archive.getmember(notice["member"])
            if not member.isfile() or member.size > MAX_NOTICE:
                raise SourceError(f"Invalid source license member: {notice['member']}")
            stream = archive.extractfile(member)
            if stream is None:
                raise SourceError(f"Cannot read source license: {notice['member']}")
            payload = stream.read(MAX_NOTICE + 1)
    else:
        raise SourceError(f"Unknown notice source: {notice['origin']}")
    if len(payload) > MAX_NOTICE or hashlib.sha256(payload).hexdigest() != notice["sha256"]:
        raise SourceError(f"License text differs from its pinned version: {notice['path']}")
    return payload


def build_instructions(manifest: dict) -> str:
    first = next(s for s in manifest["debian_sources"] if s["name"] == "glib2.0") if any(
        s["name"] == "glib2.0" for s in manifest["debian_sources"]
    ) else manifest["debian_sources"][0]
    dsc = next(p for p in first["artifacts"] if p.endswith(".dsc"))
    commit = manifest["runtime"]["commit"]
    return f"""# Building and replacing the included native components

This archive accompanies Forma {manifest['version']}'s Debian 13 x86-64 AppImage.
It contains original Debian source packages, including every file named by each
`.dsc`, the upstream runtime sources and its library sources, original copyright
notices, and the release build recipes/patches. These sources accompany the
binary release.

## Verify the files

From the extracted archive's top-level directory, run `sha256sum --check SHA256SUMS`.
`SOURCE_MANIFEST.json` records all source URLs, exact versions, SHA-256 and sizes.
`BUNDLE_MANIFEST.json` records the bundled native files and their binary packages.
The source archives retain their upstream contents; do not unpack all packages on
top of one another.

## Debian libraries and resources

Use a Debian 13 (trixie) development container or VM matching the amd64 target.
Install `build-essential`, `dpkg-dev`, `devscripts`, `equivs` and the appropriate
build dependencies listed in each package's `debian/control`. `mk-build-deps` can
install these from the extracted control file. For example, from this directory:

```sh
dpkg-source -x {dsc} rebuilt-source
cd rebuilt-source
sudo mk-build-deps --install --remove --tool 'apt-get --no-install-recommends --yes' debian/control
dpkg-buildpackage --build=binary --no-sign
```

Run the same procedure with another package's `.dsc` to rebuild that package.
The original upstream tarball and Debian changes are kept together; `dpkg-source`
applies the package's declared source format and patch series. The source versions
are exact, including epochs; a binary-only `+bN` rebuild does not change its source
version. Review package-specific `debian/README*` and `debian/rules` where present.
These are buildable source inputs and instructions, not a claim of bit-identical
output across different compilers, build dependencies, timestamps or machines.

To use a modified ABI-compatible library, extract the AppImage with
`./Forma-{manifest['version']}-x86_64.AppImage --appimage-extract`, replace the relevant
files below `squashfs-root/usr/lib`, and run `./squashfs-root/AppRun`. Keep library
symlinks, loader paths and resources consistent. The extracted application does
not enforce the release archive's checksums on replacement libraries.

## AppImage runtime and statically linked libraries

The runtime is AppImage/type2-runtime release {manifest['runtime']['version']},
commit `{commit}`. Its complete upstream source contains the Makefile, Docker
recipe, build scripts and the `patches/libfuse/mount.c.diff` patch. libfuse 3.15.0
and squashfuse 0.5.2 are pinned in that recipe. The other static library sources
and Alpine 3.21 build recipes/patches are supplied under `sources/runtime/`.
Original notices, including mimalloc, are copied under `licenses/runtime/`.

Extract `sources/runtime/type2-runtime-{commit}.tar.gz`. In that extracted
directory, set the version string used by the upstream build and invoke its
documented Docker build:

```sh
printf '%s\\n' 'https://github.com/AppImage/type2-runtime/commit/{commit[:7]}' > src/runtime/version
mkdir -p out
(cd out && ARCH=x86_64 ../scripts/docker/build-with-docker.sh)
```

The unmodified upstream Docker recipe obtains its build environment online.
For a controlled rebuild, use the supplied exact source archives and the supplied
Alpine APKBUILD files/patches in that recipe instead of resolving current packages.
Apply the included libfuse patch before building its static library, as shown in
`scripts/common/install-dependencies.sh`. The runtime Makefile links the resulting
static libraries; changing libfuse or another component can be followed by a fresh
runtime link. The upstream Docker image tag is not an immutable image digest, so
the original recipe alone does not promise bit-identical runtime output.

To combine a modified runtime with the extracted application, use the official
AppImage `appimagetool --runtime-file ./modified-runtime ./squashfs-root` command.
The release assembler's fixed runtime checksum is a release verification step;
it does not prevent rebuilding the open-source runtime or repacking an extracted
application with another runtime.

## Forma, Rust and system components

Forma's own code and Cargo lockfiles are in the accompanying
`Forma-{manifest['version']}-source.zip`, with Rust dependency notices. This archive
adds the native components carried inside the AppImage. Host glibc/loader and
graphics drivers are not supplied by this source bundle because they are not
copied into the AppImage. Appimagetool is a packaging tool, not an embedded binary.

Reference documentation:
- https://docs.appimage.org/packaging-guide/distribution.html
- https://manpages.debian.org/trixie/dpkg-dev/dpkg-source.1.en.html
- https://manpages.debian.org/trixie/devscripts/mk-build-deps.1.en.html
- https://github.com/AppImage/type2-runtime/tree/{commit}
"""


def write_archive(destination: Path, entries: dict[str, bytes | Path], version: str, epoch: int) -> str:
    if not destination.name.endswith(".tar.xz"):
        raise SourceError("Source bundle output must end in .tar.xz")
    for name in entries:
        relative_path(name)
    checksums = []
    for name, value in sorted(entries.items()):
        digest = sha256(value) if isinstance(value, Path) else hashlib.sha256(value).hexdigest()
        checksums.append(f"{digest}  {name}")
    entries = {**entries, "SHA256SUMS": ("\n".join(checksums) + "\n").encode()}
    destination.parent.mkdir(parents=True, exist_ok=True)
    descriptor, temporary_name = tempfile.mkstemp(prefix="." + destination.name + ".", dir=destination.parent)
    os.close(descriptor)
    temporary = Path(temporary_name)
    try:
        with tarfile.open(temporary, "w:xz", preset=1) as archive:
            for name, value in sorted(entries.items()):
                info = tarfile.TarInfo(f"Forma-{version}-AppImage-sources/{name}")
                info.mode = 0o644
                info.mtime = epoch
                info.uid = info.gid = 0
                info.uname = info.gname = ""
                info.size = value.stat().st_size if isinstance(value, Path) else len(value)
                if isinstance(value, Path):
                    with value.open("rb") as stream:
                        archive.addfile(info, stream)
                else:
                    archive.addfile(info, io.BytesIO(value))
        digest = sha256(temporary)
        os.replace(temporary, destination)
    finally:
        temporary.unlink(missing_ok=True)
    destination.with_name(destination.name + ".sha256").write_text(
        f"{digest}  {destination.name}\n", encoding="utf-8"
    )
    return digest


def package(manifest_path: Path, bundle_path: Path, appdir: Path, cache: Path,
            destination: Path, *, offline: bool = False) -> str:
    manifest = read_json(manifest_path)
    bundle = read_json(bundle_path)
    validate_coverage(manifest, bundle)
    artifacts = validate_artifacts(manifest)
    cached = {}
    for index, (path, artifact) in enumerate(artifacts.items(), 1):
        cached[path] = fetch_artifact(artifact, cache, offline=offline)
        if index % 25 == 0 or index == len(artifacts):
            print(f"Verified source artifacts: {index}/{len(artifacts)}", flush=True)
    verify_debian_sources(manifest, artifacts, cached)
    entries: dict[str, bytes | Path] = dict(cached)
    package_notices = {p["copyright"] for p in bundle["packages"]}
    covered_notices = set()
    for notice in manifest["notices"]:
        path = relative_path(notice["path"])
        if not path.startswith("licenses/") or path in entries:
            raise SourceError(f"Duplicate or misplaced license entry: {path}")
        entries[path] = notice_bytes(notice, appdir, cached)
        if notice["origin"] == "appdir":
            covered_notices.add(notice["source"])
    if not package_notices <= covered_notices:
        raise SourceError("Every bundled package must have its original copyright notice")
    entries["SOURCE_MANIFEST.json"] = (json.dumps(manifest, ensure_ascii=False, indent=2) + "\n").encode()
    entries["BUNDLE_MANIFEST.json"] = (json.dumps(bundle, ensure_ascii=False, indent=2) + "\n").encode()
    entries["BUILD_INSTRUCTIONS.md"] = build_instructions(manifest).encode()
    rows = ["archive_path\tsize_bytes\tsha256\turl"]
    rows.extend(f"{p}\t{a['size_bytes']}\t{a['sha256']}\t{a['url']}" for p, a in sorted(artifacts.items()))
    entries["SOURCES.tsv"] = ("\n".join(rows) + "\n").encode()
    rows = ["binary_package\tbinary_version\tsource_package\tsource_version"]
    rows.extend("\t".join(package_key(p)) for p in sorted(manifest["packages"], key=package_key))
    entries["PACKAGES.tsv"] = ("\n".join(rows) + "\n").encode()
    for source in manifest["debian_sources"]:
        entries[f"metadata/debian/{source['name']}.Sources"] = source["source_record"].encode()
    entries["README.md"] = (
        f"# Native sources for Forma {manifest['version']} AppImage\n\n"
        f"This archive supplies {len(manifest['debian_sources'])} exact Debian source packages for "
        f"{len(manifest['packages'])} bundled binary packages, and the AppImage runtime's sources "
        "and library sources. Original archives, Debian changes, build recipes, source URLs, "
        "SHA-256 and license notices are included.\n\n"
        "Start with **BUILD_INSTRUCTIONS.md**. Verify the complete extracted archive with "
        "`sha256sum --check SHA256SUMS`. **SOURCE_MANIFEST.json** pins the source inputs; "
        "**BUNDLE_MANIFEST.json** identifies the corresponding native binaries and data. "
        "The accompanying Forma source ZIP supplies the application and Cargo lockfiles.\n"
    ).encode()
    return write_archive(destination, entries, manifest["version"], manifest["source_date_epoch"])


def main() -> None:
    version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", nargs="?", type=Path,
                        default=ROOT / "dist" / f"Forma-{version}-AppImage-sources.tar.xz")
    parser.add_argument("--manifest", type=Path, default=ROOT / "packaging/appimage/source_manifest.json")
    parser.add_argument("--bundle-manifest", type=Path, default=ROOT / "build/appimage/bundle-manifest.json")
    parser.add_argument("--appdir", type=Path, default=ROOT / "build/appimage/Forma.AppDir")
    parser.add_argument("--cache-dir", type=Path, default=ROOT / "build/appimage/source-cache")
    parser.add_argument("--offline", action="store_true", help="Require all pinned source downloads to be cached")
    args = parser.parse_args()
    try:
        if read_json(args.manifest).get("version") != version:
            raise SourceError("Source manifest version differs from Cargo.toml")
        digest = package(args.manifest, args.bundle_manifest, args.appdir, args.cache_dir,
                         args.destination, offline=args.offline)
    except (SourceError, OSError, ValueError, KeyError, tarfile.TarError) as error:
        raise SystemExit(f"AppImage source packaging failed: {error}") from error
    print(args.destination)
    print(f"{args.destination.stat().st_size} bytes; SHA256 {digest}")
    print(args.destination.with_name(args.destination.name + ".sha256"))


if __name__ == "__main__":
    main()
