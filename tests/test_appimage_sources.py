"""Focused checks for exact AppImage source coverage and safe source archives."""
import copy
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import tarfile
import tempfile
import unittest


SPEC = importlib.util.spec_from_file_location(
    "appimage_sources", Path(__file__).resolve().parents[1] / "scripts/package_appimage_sources.py"
)
sources = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(sources)


class SourceBundleTests(unittest.TestCase):
    def fixture(self, root):
        copyright_path = "usr/share/doc/forma/native-licenses/libdemo/copyright"
        appdir = root / "AppDir"
        notice = appdir / copyright_path
        notice.parent.mkdir(parents=True)
        notice.write_bytes(b"Original demo copyright notice\n")
        runtime_license = b"Original runtime MIT notice\n"
        runtime_archive = io.BytesIO()
        with tarfile.open(fileobj=runtime_archive, mode="w:gz") as archive:
            info = tarfile.TarInfo("runtime/LICENSE")
            info.size = len(runtime_license)
            archive.addfile(info, io.BytesIO(runtime_license))
        upstream = b"Unmodified source fixture\n"
        upstream_hash = hashlib.sha256(upstream).hexdigest()
        descriptor = (
            "Format: 3.0 (quilt)\nSource: demo\nVersion: 1.0-1\nChecksums-Sha256:\n"
            f" {upstream_hash} {len(upstream)} demo_1.0.orig.tar.xz\n"
        ).encode()
        data = {
            "sources/debian/demo/demo_1.0.orig.tar.xz": upstream,
            "sources/debian/demo/demo_1.0-1.dsc": descriptor,
            "sources/runtime/type2-runtime-" + "a" * 40 + ".tar.gz": runtime_archive.getvalue(),
        }
        artifacts = [
            {"path": name, "url": "https://deb.debian.org/debian/" + Path(name).name,
             "sha256": hashlib.sha256(blob).hexdigest(), "size_bytes": len(blob)}
            for name, blob in data.items()
        ]
        cache = root / "cache"
        for artifact in artifacts:
            target = sources.cache_path(cache, artifact)
            target.parent.mkdir(parents=True)
            target.write_bytes(data[artifact["path"]])
        packages = [{"name": "libdemo", "version": "1.0-1+b1", "source_package": "demo",
                     "source_version": "1.0-1", "copyright": copyright_path}]
        runtime = {"version": "20251108", "commit": "a" * 40, "sha256": "b" * 64}
        bundle = {"version": "1.0.0", "packages": packages, "runtime": runtime}
        manifest = {
            "format": 1, "version": "1.0.0", "source_date_epoch": 1_700_000_000,
            "packages": packages,
            "debian_sources": [{"name": "demo", "version": "1.0-1", "source_record": "Source fixture\n",
                                "artifacts": list(data)[:2]}],
            "runtime": runtime | {"components": [{"name": "type2-runtime", "source_archive": list(data)[2],
                                                  "notices": ["licenses/runtime/LICENSE"]}]},
            "artifacts": artifacts,
            "notices": [
                {"origin": "appdir", "source": copyright_path, "path": "licenses/debian/libdemo/copyright",
                 "sha256": hashlib.sha256(notice.read_bytes()).hexdigest()},
                {"origin": "archive", "source": list(data)[2], "member": "runtime/LICENSE",
                 "path": "licenses/runtime/LICENSE", "sha256": hashlib.sha256(runtime_license).hexdigest()},
            ],
        }
        manifest_path = root / "source-manifest.json"
        bundle_path = root / "bundle-manifest.json"
        manifest_path.write_text(json.dumps(manifest))
        bundle_path.write_text(json.dumps(bundle))
        return manifest, bundle, manifest_path, bundle_path, appdir, cache

    def test_coverage_rejects_a_changed_native_package_or_runtime(self):
        with tempfile.TemporaryDirectory() as directory:
            manifest, bundle, *_ = self.fixture(Path(directory))
            sources.validate_coverage(manifest, bundle)
            changed = copy.deepcopy(bundle)
            changed["packages"][0]["version"] = "1.0-2"
            with self.assertRaisesRegex(sources.SourceError, "coverage differs"):
                sources.validate_coverage(manifest, changed)
            changed = copy.deepcopy(bundle)
            changed["runtime"]["sha256"] = "c" * 64
            with self.assertRaisesRegex(sources.SourceError, "runtime sha256"):
                sources.validate_coverage(manifest, changed)

    def test_incomplete_dsc_payload_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            manifest, _, _, _, _, cache = self.fixture(Path(directory))
            artifacts = sources.validate_artifacts(manifest)
            cached = {name: sources.cache_path(cache, item) for name, item in artifacts.items()}
            sources.verify_debian_sources(manifest, artifacts, cached)
            manifest["debian_sources"][0]["artifacts"].pop(0)
            with self.assertRaisesRegex(sources.SourceError, "Incomplete Debian source set"):
                sources.verify_debian_sources(manifest, artifacts, cached)

    def test_source_failure_preserves_an_existing_output(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            manifest, _, manifest_path, bundle_path, appdir, cache = self.fixture(root)
            output = root / "sources.tar.xz"
            output.write_bytes(b"previous verified archive")
            sources.cache_path(cache, manifest["artifacts"][0]).write_bytes(b"corrupt")
            with self.assertRaisesRegex(sources.SourceError, "corrupt"):
                sources.package(manifest_path, bundle_path, appdir, cache, output, offline=True)
            self.assertEqual(output.read_bytes(), b"previous verified archive")

    def test_archive_is_deterministic_and_contains_original_notices(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            _, _, manifest_path, bundle_path, appdir, cache = self.fixture(root)
            outputs = [root / "first.tar.xz", root / "second.tar.xz"]
            digests = [sources.package(manifest_path, bundle_path, appdir, cache, output, offline=True)
                       for output in outputs]
            self.assertEqual(digests[0], digests[1])
            with tarfile.open(outputs[0]) as archive:
                files = {}
                for member in archive:
                    self.assertTrue(member.isfile())
                    self.assertEqual((member.uid, member.gid, member.uname, member.gname), (0, 0, "", ""))
                    self.assertEqual(member.mtime, 1_700_000_000)
                    relative = member.name.split("/", 1)[1]
                    files[relative] = archive.extractfile(member).read()
                self.assertEqual(files["licenses/runtime/LICENSE"], b"Original runtime MIT notice\n")
                rows = files["SHA256SUMS"].decode().splitlines()
                self.assertEqual(len(rows), len(files) - 1)
                for row in rows:
                    digest, name = row.split(maxsplit=1)
                    self.assertEqual(hashlib.sha256(files[name]).hexdigest(), digest)

    def test_unsafe_paths_missing_licenses_and_unapproved_origins_fail(self):
        for value in ("../private", "/absolute", "safe/../private", "safe\\private", "name\nfile"):
            with self.assertRaises(sources.SourceError):
                sources.relative_path(value)
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            manifest, _, _, _, appdir, _ = self.fixture(root)
            unsafe = copy.deepcopy(manifest)
            unsafe["artifacts"][0]["url"] = "https://untrusted.invalid/file"
            with self.assertRaisesRegex(sources.SourceError, "approved public HTTPS"):
                sources.validate_artifacts(unsafe)
            unsafe = copy.deepcopy(manifest)
            unsafe["runtime"]["components"][0]["notices"] = []
            with self.assertRaisesRegex(sources.SourceError, "component license"):
                sources.validate_artifacts(unsafe)
            (root / "private").write_text("not a release input")
            (appdir / "escape").symlink_to(root / "private")
            with self.assertRaisesRegex(sources.SourceError, "escapes"):
                sources.regular_below(appdir, "escape")


if __name__ == "__main__":
    unittest.main()
