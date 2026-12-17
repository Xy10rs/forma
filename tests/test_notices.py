"""Offline notice provenance and locked graph-selection regressions."""
import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import generate_notices as notices


def package(name, version="1.0.0", macro=False):
    return {"id": name + "@" + version, "name": name, "version": version,
            "source": "registry+https://example.invalid/index", "license": "MIT",
            "authors": [], "repository": None, "manifest_path": "/unused/Cargo.toml",
            "targets": [{"kind": ["proc-macro" if macro else "lib"]}]}


def edge(name, kind=None):
    return {"pkg": name + "@1.0.0", "dep_kinds": [{"kind": kind, "target": None}]}


def graph(root, packages, edges):
    own = package(root)
    own["source"] = None
    all_packages = [own] + packages
    return {"packages": all_packages, "workspace_members": [own["id"]],
            "resolve": {"root": own["id"], "nodes": [
                {"id": p["id"], "deps": edges.get(p["name"], [])} for p in all_packages]}}


class NoticesTests(unittest.TestCase):
    def test_root_and_example_union_excludes_dev_and_tracks_build_roles(self):
        packages = [package("runtime"), package("shared"), package("builder"),
                    package("macro", macro=True), package("dev-only"), package("example-only")]
        root = graph("forma", packages, {
            "forma": [edge("runtime"), edge("builder", "build"), edge("macro"), edge("dev-only", "dev")],
            "runtime": [edge("shared")], "builder": [edge("shared")],
        })
        example = graph("forma-example", packages, {"forma-example": [edge("runtime"), edge("example-only")], "runtime": [edge("shared")]})
        selected = notices.selected_packages([("Cargo.toml", root), ("example/Cargo.toml", example)])
        records = {item["package"]["name"]: item for item in selected}
        self.assertEqual(set(records), {"runtime", "shared", "builder", "macro", "example-only"})
        self.assertEqual(records["shared"]["roles"], {"runtime", "build"})
        self.assertEqual(records["macro"]["roles"], {"build"})
        self.assertEqual(records["runtime"]["selected_by"], {"Cargo.toml", "example/Cargo.toml"})
        self.assertEqual(records["example-only"]["selected_by"], {"example/Cargo.toml"})

    def test_alternatives_unicode_and_llvm_text_are_preserved_or_fail_closed(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            (directory / "Cargo.toml").write_text("[package]\n")
            item = package("unicode-ident")
            item.update(manifest_path=str(directory / "Cargo.toml"), license="(MIT OR Apache-2.0) AND Unicode-3.0")
            originals = {"LICENSE-MIT": b"Original MIT text\n", "LICENSE-APACHE": b"Original Apache text\n",
                         "LICENSE-UNICODE": b"UNICODE LICENSE V3\noriginal Unicode terms\n"}
            for name, data in originals.items():
                (directory / name).write_bytes(data)
            self.assertEqual(notices.package_notices(item), originals)
            (directory / "LICENSE-UNICODE").unlink()
            with self.assertRaisesRegex(notices.NoticeError, "Unicode"):
                notices.package_notices(item)
            item["license"] = "Apache-2.0 WITH LLVM-exception"
            (directory / "LICENSE-APACHE").write_text("Original Apache license\nLLVM Exceptions\nOriginal exception text\n")
            self.assertIn("LLVM Exceptions", notices.package_notices(item)["LICENSE-APACHE"].decode())
            (directory / "LICENSE-APACHE").unlink()
            with self.assertRaisesRegex(notices.NoticeError, "LLVM"):
                notices.package_notices(item)
            (directory / "LICENSE-MIT").unlink()
            with self.assertRaisesRegex(notices.NoticeError, "No original"):
                notices.package_notices(item)

    def test_minimal_rust_toolchain_reuses_only_exact_verified_bundle(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            directory = root / "licenses/rust-standard-library"
            directory.mkdir(parents=True)
            compiler = "rustc 1.100.1 (20ddd0171 2026-11-25)"
            records = []
            for name in notices.RUST_FILES:
                data = ("Original " + name + "\n").encode()
                (directory / name).write_bytes(data)
                records.append({"path": "licenses/rust-standard-library/" + name, "sha256": notices.sha256(data)})
            index = {"rust_standard_library": {"toolchain": compiler, "files": records}}
            (root / "licenses/index.json").write_text(json.dumps(index))
            record, files = notices.rust_notices(root, compiler, root / "minimal-sysroot")
            self.assertEqual(record["toolchain"], compiler)
            self.assertEqual(len(files), 3)
            with self.assertRaisesRegex(notices.NoticeError, "stale notices"):
                notices.rust_notices(root, "rustc 1.101.0 (other build)", root / "minimal-sysroot")
            (directory / "MIT.txt").write_text("Modified notice")
            with self.assertRaisesRegex(notices.NoticeError, "SHA-256"):
                notices.rust_notices(root, compiler, root / "minimal-sysroot")

    def test_declared_license_cannot_escape_package_and_check_does_not_write(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            package_root = root / "crate"
            package_root.mkdir()
            (root / "outside").write_text("Private")
            item = package("example")
            item.update(manifest_path=str(package_root / "Cargo.toml"), license_file="../outside")
            with self.assertRaisesRegex(notices.NoticeError, "Unsafe notice"):
                notices.package_notices(item)
            (root / "licenses").mkdir()
            (root / "licenses/original").write_bytes(b"unchanged")
            with self.assertRaises(notices.NoticeError):
                notices.check_bundle(root, {"licenses/original": b"new", "THIRD_PARTY_NOTICES.md": b"new"})
            self.assertEqual((root / "licenses/original").read_bytes(), b"unchanged")
            self.assertFalse((root / "THIRD_PARTY_NOTICES.md").exists())


if __name__ == "__main__":
    unittest.main()
