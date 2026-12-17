#!/usr/bin/env python3
"""Collect original notices for the locked Linux root/example dependency union.

No network requests or reconstructed license text are used. Install/fetch the
pinned tools and dependencies first. --check validates without changing files.
"""
from __future__ import annotations

import argparse
from collections import defaultdict, deque
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import stat
import subprocess
import tempfile
import tomllib
from urllib.parse import quote, urlparse

ROOT = Path(__file__).resolve().parent.parent
TARGET = "x86_64-unknown-linux-gnu"
MANIFESTS = ("Cargo.toml", "example/Cargo.toml")
NOTICE_NAME = re.compile(r"^(?:LICEN[CS]E|COPYING|COPYRIGHT|NOTICE|UNLICEN[CS]E)(?:$|[._-])", re.I)
NOTICE_DIRECTORIES = {"license", "licenses", "licence", "licences", "notices", "licensing"}
RUST_FILES = {
    "COPYRIGHT-library.html": "share/doc/rust/COPYRIGHT-library.html",
    "MIT.txt": "share/doc/rust/licenses/MIT.txt",
    "Apache-2.0.txt": "share/doc/rust/licenses/Apache-2.0.txt",
}
LICENSES_README = """# Included third-party licenses

This directory is maintained by `python3 scripts/generate_notices.py`. Files are
copied byte for byte from the local Cargo sources selected by the locked root
and example projects for `x86_64-unknown-linux-gnu`. Runtime dependencies,
build-script dependencies and procedural macros are included. Each package
version has its own directory; all supplied license alternatives and notices
are retained, including additional Unicode terms and the LLVM exception.

See [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) for the inventory and
[index.json](index.json) for declared expressions, authors, repositories,
manifest origins, lockfile hashes, source filenames and content SHA-256 hashes.
The generator stops when required original notices are missing.

`rust-standard-library/` contains the complete upstream standard-library notice
and Apache/MIT texts for the exact compiler recorded in index.json. If a minimal
installation lacks these documentation files, regeneration may reuse this
bundle only when its recorded compiler version and every stored file hash match.
For a different compiler, install its original documentation before regenerating.

Rust, Cargo and native GTK/Libadwaita libraries are not bundled. System libraries
retain the licenses supplied by their operating-system packages. Forma's own
MIT license does not replace the licenses of its dependencies.
"""


class NoticeError(ValueError):
    """Missing, ambiguous or inconsistent license provenance."""


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def read_original(base: Path, relative: str | Path) -> bytes:
    relative = Path(relative)
    if relative.is_absolute() or ".." in relative.parts or not relative.parts:
        raise NoticeError(f"Unsafe notice path: {relative}")
    current = base
    for part in relative.parts:
        current /= part
        try:
            mode = current.lstat().st_mode
        except FileNotFoundError as error:
            raise NoticeError(f"Missing original notice: {relative.as_posix()}") from error
        if stat.S_ISLNK(mode):
            raise NoticeError(f"Notice symlinks are not supported: {relative.as_posix()}")
    if not stat.S_ISREG(mode):
        raise NoticeError(f"Notice is not a regular file: {relative.as_posix()}")
    return current.read_bytes()


def run_tool(program: str, arguments: list[str], root: Path, toolchain: str | None) -> str:
    command = (["rustup", "run", toolchain, program] if toolchain else [program]) + arguments
    environment = os.environ.copy()
    environment["CARGO_NET_OFFLINE"] = "true"
    environment["RUSTUP_AUTO_INSTALL"] = "0"
    try:
        result = subprocess.run(command, cwd=root, env=environment, capture_output=True,
                                text=True, check=True, timeout=120)
    except FileNotFoundError as error:
        raise NoticeError(f"Required tool is unavailable: {command[0]}") from error
    except subprocess.TimeoutExpired as error:
        raise NoticeError(f"Tool timed out: {program}") from error
    except subprocess.CalledProcessError as error:
        detail = (error.stderr or error.stdout or "").strip()
        raise NoticeError(f"{program} failed. Install the pinned toolchain and fetch locked dependencies first.\n{detail}") from error
    return result.stdout.strip()


def metadata(root: Path, manifest: str, toolchain: str | None) -> dict:
    arguments = ["metadata", "--locked", "--offline", "--format-version", "1",
                 "--filter-platform", TARGET, "--manifest-path", manifest]
    try:
        result = json.loads(run_tool("cargo", arguments, root, toolchain))
    except json.JSONDecodeError as error:
        raise NoticeError("cargo metadata did not return valid JSON") from error
    if not result.get("resolve"):
        raise NoticeError(f"cargo metadata returned no resolution graph for {manifest}")
    return result


def selected_packages(documents: list[tuple[str, dict]]) -> list[dict]:
    """Union reachable non-dev packages, propagating host/build-only roles."""
    owned = {package for _, document in documents for package in document.get("workspace_members", [])}
    selected: dict[tuple[str, str], dict] = {}
    for manifest, document in documents:
        packages = {package["id"]: package for package in document["packages"]}
        nodes = {node["id"]: node for node in document["resolve"]["nodes"]}
        roots = ([document["resolve"]["root"]] if document["resolve"].get("root")
                 else document.get("workspace_default_members", document.get("workspace_members", [])))
        if not roots:
            raise NoticeError(f"Cannot identify the root package for {manifest}")
        queue = deque((package, "runtime") for package in roots)
        visited = set()
        while queue:
            package_id, role = queue.popleft()
            if (package_id, role) in visited:
                continue
            visited.add((package_id, role))
            package = packages[package_id]
            if package_id not in owned:
                key = (package["name"], package["version"])
                if key in selected:
                    original = selected[key]["package"]
                    if any(original.get(field) != package.get(field) for field in ("source", "license", "repository", "authors")):
                        raise NoticeError(f"Conflicting provenance for {key[0]} {key[1]} in root and example")
                    selected[key]["copies"].append(package)
                else:
                    selected[key] = {"package": package, "copies": [package], "roles": set(), "selected_by": set()}
                selected[key]["roles"].add(role)
                selected[key]["selected_by"].add(manifest)
            for dependency in nodes[package_id].get("deps", []):
                target = packages[dependency["pkg"]]
                macro = any("proc-macro" in item["kind"] for item in target.get("targets", []))
                for kind in dependency.get("dep_kinds", []) or [{"kind": None}]:
                    if kind.get("kind") == "dev":
                        continue
                    next_role = "build" if role == "build" or kind.get("kind") == "build" or macro else "runtime"
                    queue.append((dependency["pkg"], next_role))
    return [selected[key] for key in sorted(selected)]


def package_notices(package: dict) -> dict[str, bytes]:
    base = Path(package["manifest_path"]).resolve().parent
    found: set[Path] = set()
    declared = package.get("license_file")
    if declared:
        path = Path(declared)
        if path.is_absolute():
            try:
                path = path.relative_to(base)
            except ValueError as error:
                raise NoticeError(f"Declared license file is outside {package['name']} {package['version']}") from error
        # A declared file must exist even when other notices are also present.
        read_original(base, path)
        found.add(path)
    for parent, directories, filenames in os.walk(base, followlinks=False):
        parent = Path(parent)
        directories[:] = sorted(name for name in directories
                                if name not in {".git", "target", "__pycache__"} and not (parent / name).is_symlink())
        relative_parent = parent.relative_to(base)
        license_directory = any(part.lower() in NOTICE_DIRECTORIES for part in relative_parent.parts)
        for name in sorted(filenames):
            if NOTICE_NAME.match(name) or license_directory:
                found.add((parent / name).relative_to(base))
    label = f"{package['name']} {package['version']}"
    if not found:
        raise NoticeError(f"No original license or notice files found for {label}; refusing to invent license text")
    notices = {}
    for path in sorted(found, key=lambda p: p.as_posix()):
        data = read_original(base, path)
        if not data.strip():
            raise NoticeError(f"Empty original license/notice for {label}: {path}")
        notices[path.as_posix()] = data
    all_text = b"\n".join(notices.values()).lower()
    expression = package.get("license") or ""
    if "Unicode-3.0" in expression and b"unicode license" not in all_text:
        raise NoticeError(f"Required Unicode license text is missing for {label}")
    if "LLVM-exception" in expression and (b"llvm" not in all_text or b"exception" not in all_text):
        raise NoticeError(f"Required LLVM exception text is missing for {label}")
    return notices


def rust_notices(root: Path, compiler: str, sysroot: Path) -> tuple[dict, dict[str, bytes]]:
    available = all((sysroot / source).is_file() and not (sysroot / source).is_symlink()
                    for source in RUST_FILES.values())
    files = {}
    if available:
        for name, source in RUST_FILES.items():
            files[f"licenses/rust-standard-library/{name}"] = read_original(sysroot, source)
    else:
        try:
            previous = json.loads(read_original(root, "licenses/index.json"))
            rust = previous["rust_standard_library"]
        except (KeyError, json.JSONDecodeError, NoticeError) as error:
            raise NoticeError("Rust standard-library notices are unavailable. Install documentation for this exact compiler before regenerating.") from error
        if rust.get("toolchain") != compiler:
            raise NoticeError(f"Rust notices belong to {rust.get('toolchain', 'an unknown compiler')}, but the selected compiler is {compiler}. Install its original Rust documentation; stale notices cannot be reused.")
        indexed = {item["path"]: item["sha256"] for item in rust.get("files", [])}
        for name in RUST_FILES:
            path = f"licenses/rust-standard-library/{name}"
            if path not in indexed:
                raise NoticeError(f"Verified Rust notice is missing from licenses/index.json: {name}")
            data = read_original(root, path)
            if sha256(data) != indexed[path]:
                raise NoticeError(f"Checked-in Rust notice failed its recorded SHA-256 check: {name}")
            files[path] = data
    records = []
    for name, source in RUST_FILES.items():
        path = f"licenses/rust-standard-library/{name}"
        if not files[path].strip():
            raise NoticeError(f"Empty Rust standard-library notice: {name}")
        records.append({"source_path": source, "path": path, "sha256": sha256(files[path])})
    record = {
        "toolchain": compiler,
        "repository": "https://github.com/rust-lang/rust",
        "files": records,
        "scope": "The upstream standard-library notice is complete and may also describe code for platforms or features not used by this Linux binary.",
    }
    return record, files


def markdown_cell(value: str) -> str:
    return value.replace("|", "\\|").replace("\n", " ").replace("\r", " ")


def render_notices(index: dict) -> bytes:
    count = len(index["packages"])
    lines = [
        f"# Third-party notices — Forma {index['application']['version']}", "",
        "Forma's own application source is licensed under the [MIT license](LICENSE). This inventory records original notices for the locked Linux x86-64 root application and exported example.", "",
        "## Scope and provenance", "",
        f"The table contains **{count} distinct package/version pairs** in the union of both projects' `x86_64-unknown-linux-gnu` dependency graphs. Runtime packages, build scripts and procedural macros are included; development-only dependencies and Forma's own workspace packages are excluded. Different package versions remain separate.", "",
        "Regenerate from locally available dependencies and the pinned compiler:", "",
        "```sh", "python3 scripts/generate_notices.py", "python3 scripts/generate_notices.py --check", "```", "",
        "The script runs `cargo metadata --locked --offline --format-version 1 --filter-platform x86_64-unknown-linux-gnu --manifest-path …` for both `Cargo.toml` and `example/Cargo.toml`. It copies original files byte for byte and stops if required notices are missing. [licenses/index.json](licenses/index.json) records both lockfile hashes, manifest origins, declared license expressions, authors, repositories, source filenames and file SHA-256 hashes. No machine-specific registry paths are recorded.", "",
        "`OR` preserves the upstream license choice; `AND` identifies an additional license component; `WITH` includes its stated exception. All supplied alternatives and supplemental notices are retained, including Unicode terms and the LLVM exception.", "",
        "## Rust dependency inventory", "",
        "| Package | Declared license | Use in dependency graph | Source repository | Included notices |",
        "| --- | --- | --- | --- | --- |",
    ]
    for package in index["packages"]:
        roles = set(package["roles"])
        role = "Runtime and build" if roles == {"runtime", "build"} else "Runtime" if "runtime" in roles else "Build time"
        repository = package.get("repository") or ""
        link = f"[Repository]({quote(repository, safe=':/@#?=&+%~.-_')})" if urlparse(repository).scheme in {"https", "http"} else "—"
        notices = "<br>".join(f"[{markdown_cell(item['source_path'])}]({quote(item['path'], safe='/+.-_~')})" for item in package["files"])
        lines.append(f"| {markdown_cell(package['name'] + ' ' + package['version'])} | {markdown_cell(package.get('license') or 'Not declared; see original files')} | {role} | {link} | {notices} |")
    lines += [
        "", "Author attributions are preserved in the original notices and the `authors` entries in the JSON index. Metadata is not a substitute for the original copyright statements.", "",
        "## Rust standard library", "",
        f"The executables use the standard library supplied by **{markdown_cell(index['rust_standard_library']['toolchain'])}**. Its complete upstream [COPYRIGHT-library.html](licenses/rust-standard-library/COPYRIGHT-library.html), [MIT text](licenses/rust-standard-library/MIT.txt) and [Apache-2.0 text](licenses/rust-standard-library/Apache-2.0.txt) are included unchanged. The upstream notice contains its own component attributions and exceptions and may cover platforms beyond this release. Source: [rust-lang/rust](https://github.com/rust-lang/rust).", "",
        "A minimal toolchain may omit documentation. The generator can then reuse the included standard-library notices only if the exact compiler version and every recorded notice hash match. Changing the compiler requires its original notices. The compiler and Cargo executables are not bundled.", "",
        "## System libraries supplied by the operating system", "",
        "GTK4, Libadwaita and their native dependencies are dynamically linked system libraries, not copied into these archives. This includes GLib/GObject/GIO, Pango, Cairo, GdkPixbuf, Graphene and ordinary system runtime libraries. Their operating-system packages supply their own license and copyright notices. The Rust binding licenses listed above do not replace the separate native-library licenses.", "",
        "## Collection status", "",
        f"Original notice files were found for all {count} selected package versions. The exact compiler's standard-library notices are included. No missing files were identified in this collection.", "",
    ]
    return "\n".join(lines).encode("utf-8")


def generate(root: Path, toolchain: str | None = None) -> dict[str, bytes]:
    root = root.resolve()
    application = tomllib.loads(read_original(root, "Cargo.toml").decode("utf-8"))["package"]
    documents = []
    locks = []
    for manifest in MANIFESTS:
        read_original(root, manifest)
        lock_path = str(Path(manifest).with_name("Cargo.lock").as_posix())
        locks.append({"path": lock_path, "sha256": sha256(read_original(root, lock_path))})
        documents.append((manifest, metadata(root, manifest, toolchain)))
    output: dict[str, bytes] = {}
    inventory = []
    for selected in selected_packages(documents):
        package = selected["package"]
        directory = f"{package['name']}-{package['version']}"
        if not re.fullmatch(r"[A-Za-z0-9_.+-]+", directory):
            raise NoticeError(f"Unsafe package name or version: {directory}")
        notices = package_notices(package)
        for copy in selected["copies"]:
            if copy["manifest_path"] != package["manifest_path"] and package_notices(copy) != notices:
                raise NoticeError(f"Conflicting original notice files for {directory}")
        records = []
        for original, data in notices.items():
            destination = f"licenses/{directory}/{original}"
            output[destination] = data
            records.append({"source_path": original, "path": destination, "sha256": sha256(data)})
        inventory.append({
            "name": package["name"], "version": package["version"],
            "license": package.get("license"), "repository": package.get("repository"),
            "homepage": package.get("homepage"), "authors": package.get("authors", []),
            "source": package.get("source"), "roles": sorted(selected["roles"]),
            "selected_by": sorted(selected["selected_by"]), "files": records,
        })
    compiler = run_tool("rustc", ["--version"], root, toolchain)
    sysroot = Path(run_tool("rustc", ["--print", "sysroot"], root, toolchain))
    rust, rust_files = rust_notices(root, compiler, sysroot)
    output.update(rust_files)
    index = {
        "schema_version": 2,
        "application": {"name": "Forma", "version": application["version"], "license": application.get("license")},
        "platform": TARGET,
        "selection": "Union of reachable non-development dependencies in the root and example filtered Cargo resolution graphs, including build scripts and procedural macros. Own workspace packages are excluded; name/version pairs are deduplicated.",
        "metadata_commands": [f"cargo metadata --locked --offline --format-version 1 --filter-platform {TARGET} --manifest-path {manifest}" for manifest in MANIFESTS],
        "cargo_lock_sha256": locks[0]["sha256"],
        "cargo_locks": locks,
        "packages": inventory,
        "rust_standard_library": rust,
        "missing_files": [],
    }
    output["licenses/index.json"] = (json.dumps(index, ensure_ascii=False, indent=2) + "\n").encode("utf-8")
    output["licenses/README.md"] = LICENSES_README.encode("utf-8")
    output["THIRD_PARTY_NOTICES.md"] = render_notices(index)
    return output


def check_bundle(root: Path, expected: dict[str, bytes]) -> None:
    mismatches = []
    for relative, data in expected.items():
        try:
            if read_original(root, relative) != data:
                mismatches.append(relative)
        except NoticeError:
            mismatches.append(relative)
    directory = root / "licenses"
    if directory.is_symlink():
        mismatches.append("licenses (symlink)")
    elif directory.exists():
        for path in directory.rglob("*"):
            if path.is_file() or path.is_symlink():
                relative = path.relative_to(root).as_posix()
                if relative not in expected:
                    mismatches.append(relative + " (stale file)")
    if mismatches:
        raise NoticeError("Notices are missing or out of date. Run python3 scripts/generate_notices.py:\n" + "\n".join(sorted(set(mismatches))))


def write_bundle(root: Path, files: dict[str, bytes]) -> None:
    licenses = root / "licenses"
    if licenses.is_symlink() or (licenses.exists() and not licenses.is_dir()):
        raise NoticeError("Refusing to replace a non-directory or symlink at licenses/")
    # Validation has completed before any existing notice is replaced.
    with tempfile.TemporaryDirectory(prefix=".forma-notices-", dir=root) as temporary:
        staging = Path(temporary)
        for relative, data in files.items():
            path = staging / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
        backup = staging / "previous-licenses"
        had_licenses = licenses.exists()
        if had_licenses:
            os.replace(licenses, backup)
        try:
            os.replace(staging / "licenses", licenses)
            os.replace(staging / "THIRD_PARTY_NOTICES.md", root / "THIRD_PARTY_NOTICES.md")
        except OSError:
            if licenses.exists():
                shutil.rmtree(licenses)
            if had_licenses:
                os.replace(backup, licenses)
            raise


def main(argv: list[str] | None = None) -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Verify the checked-in bundle without writing")
    parser.add_argument("--toolchain", help="Installed Rustup toolchain to use for Cargo and rustc")
    args = parser.parse_args(argv)
    try:
        files = generate(ROOT, args.toolchain)
        if args.check:
            check_bundle(ROOT, files)
        else:
            write_bundle(ROOT, files)
    except (NoticeError, OSError, KeyError, TypeError, tomllib.TOMLDecodeError) as error:
        raise SystemExit(f"Notice generation failed: {error}") from error
    index = json.loads(files["licenses/index.json"])
    print(f"{'Verified' if args.check else 'Generated'} notices for {len(index['packages'])} package versions from both lockfiles and {index['rust_standard_library']['toolchain']}.")


if __name__ == "__main__":
    main()
