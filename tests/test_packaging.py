"""Archive regressions: no build/session data, correct metadata and exact hashes."""
import hashlib
from pathlib import Path
import stat
import struct
import sys
import tempfile
import unittest
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import package_release as packaging

PIN = b'[toolchain]\nchannel="1.100.1"\nprofile="minimal"\ncomponents=["rustfmt"]\n'


def elf(machine=62):
    header = bytearray(64)
    header[:7] = b"\x7fELF\x02\x01\x01"
    struct.pack_into("<HHI", header, 16, 3, machine, 1)
    struct.pack_into("<QQ", header, 24, 0x400000, 64)
    struct.pack_into("<HHH", header, 52, 64, 56, 1)
    segment = struct.pack("<IIQQQQQQ", 1, 5, 0, 0x400000, 0, 120, 120, 4096)
    return bytes(header) + segment


class PackagingTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.root = Path(self.temporary.name) / "repository"
        self.root.mkdir()
        for name in packaging.COMMON_REQUIRED:
            self.write(name, "source\n")
        self.write("rust-toolchain.toml", PIN)
        self.write("Cargo.toml", '[package]\nname="forma"\nversion="1.0.0"\n')
        for directory in packaging.TREE_SUFFIXES:
            (self.root / directory).mkdir(parents=True, exist_ok=True)

    def tearDown(self):
        self.temporary.cleanup()

    def write(self, name, data, mode=0o644):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data.encode() if isinstance(data, str) else data)
        path.chmod(mode)
        return path

    def binary_inputs(self, machine=62):
        for name in packaging.BINARY_FILES:
            self.write(name, elf(machine), 0o755)

    def test_source_preserves_github_modes_and_excludes_binaries_and_session_data(self):
        self.binary_inputs()
        self.write(".github/workflows/ci.yml", "name: CI\n")
        self.write(".github/ISSUE_TEMPLATE/bug.md", "Bug report\n")
        self.write("packaging/appimage/AppRun", "#!/bin/sh\nexec forma \"$@\"\n", 0o755)
        self.write("packaging/appimage/forma.desktop", "[Desktop Entry]\nType=Application\n")
        self.write("packaging/appimage/old.AppImage", "MUST NOT SHIP")
        self.write(".gitignore", "target/\n")
        self.write("scripts/launch.sh", "#!/bin/sh\nexit 0\n", 0o751)
        self.write("src/main.rs", "fn main() {}\n", 0o640)
        for name in (".git/config", "target/debug/forma", "dist/old.zip", ".getagent/receipt.json",
                     "src/target/cache.rs", "scripts/__pycache__/tool.pyc", "docs/build.log",
                     "docs/settings.json", "tests/recovery.json", "private.md"):
            self.write(name, "MUST NOT SHIP")
        destination = self.root / "dist" / "source.zip"
        packaging.write_archive(self.root, destination, source=True, epoch=1700000001)
        with zipfile.ZipFile(destination) as archive:
            prefix = "Forma-1.0.0-source/"
            names = {name.removeprefix(prefix) for name in archive.namelist()}
            self.assertIn(".github/workflows/ci.yml", names)
            self.assertIn(".github/ISSUE_TEMPLATE/bug.md", names)
            self.assertIn("packaging/appimage/AppRun", names)
            self.assertIn("packaging/appimage/forma.desktop", names)
            self.assertIn(".gitignore", names)
            self.assertIn("rust-toolchain.toml", names)
            self.assertNotIn("rust-toolchain.release.toml", names)
            self.assertEqual(archive.read(prefix + "rust-toolchain.toml"), PIN)
            self.assertNotIn("bin/forma-studio", names)
            self.assertNotIn("example/forma_output", names)
            for name in names:
                self.assertNotIn(b"MUST NOT SHIP", archive.read(prefix + name))
            for name, mode in (("scripts/launch.sh", 0o751), ("src/main.rs", 0o640), ("packaging/appimage/AppRun", 0o755)):
                self.assertEqual(archive.getinfo(prefix + name).external_attr >> 16 & 0o777, mode)
            self.assertTrue(all(info.date_time == packaging.archive_time(1700000001) for info in archive.infolist()))

    def test_archives_are_reproducible_and_both_checksum_manifests_match(self):
        self.binary_inputs()
        self.write(".github/workflows/ci.yml", "name: CI\n")
        first, digest, _ = packaging.write_archive(self.root, self.root / "dist/a.zip", source=False)
        second, second_digest, _ = packaging.write_archive(self.root, self.root / "dist/b.zip", source=False)
        self.assertEqual(first.read_bytes(), second.read_bytes())
        self.assertEqual(digest, second_digest)
        self.assertEqual(first.with_name("a.zip.sha256").read_text(), f"{hashlib.sha256(first.read_bytes()).hexdigest()}  a.zip\n")
        with zipfile.ZipFile(first) as archive:
            prefix = "Forma-1.0.0-linux-x86_64/"
            # Keep the exact release pin without changing the user's active Rust.
            self.assertNotIn(prefix + "rust-toolchain.toml", archive.namelist())
            self.assertNotIn(prefix + "rust-toolchain", archive.namelist())
            self.assertIn(prefix + "rust-toolchain.release.toml", archive.namelist())
            self.assertEqual(archive.read(prefix + "rust-toolchain.release.toml"), PIN)
            self.assertIn(prefix + ".github/workflows/ci.yml", archive.namelist())
            manifest = archive.read(prefix + "SHA256SUMS").decode()
            for line in manifest.splitlines():
                expected, name = line.split("  ", 1)
                self.assertEqual(hashlib.sha256(archive.read(prefix + name)).hexdigest(), expected)
            for name in packaging.BINARY_FILES:
                mode = archive.getinfo(prefix + name).external_attr >> 16
                self.assertTrue(stat.S_ISREG(mode))
                self.assertEqual(mode & 0o777, 0o755)

    def test_extracted_binary_can_be_repacked_and_recover_the_source_pin(self):
        self.binary_inputs()
        # ZIP files omit empty directories; include an allowed file in every
        # required source directory so this fixture can be packaged after extraction.
        for directory, suffixes in packaging.TREE_SUFFIXES.items():
            suffix = sorted(suffixes)[0] if suffixes else ".txt"
            self.write(f"{directory}/fixture{suffix}", "fixture\n")
        self.write(".github/workflows/ci.yml", "name: CI\n")
        destination = Path(self.temporary.name) / "original.zip"
        source = Path(self.temporary.name) / "source.zip"
        packaging.write_archive(self.root, destination, source=False, epoch=1700000000)
        packaging.write_archive(self.root, source, source=True, epoch=1700000000)
        extracted = Path(self.temporary.name) / "extracted"
        with zipfile.ZipFile(destination) as archive:
            archive.extractall(extracted)
            for info in archive.infolist():
                (extracted / info.filename).chmod(info.external_attr >> 16 & 0o777)
        bundle = extracted / "Forma-1.0.0-linux-x86_64"
        self.assertFalse((bundle / "rust-toolchain.toml").exists())
        self.assertEqual((bundle / "rust-toolchain.release.toml").read_bytes(), PIN)
        repacked = Path(self.temporary.name) / "repacked.zip"
        recovered = Path(self.temporary.name) / "recovered-source.zip"
        packaging.write_archive(bundle, repacked, source=False, epoch=1700000000)
        packaging.write_archive(bundle, recovered, source=True, epoch=1700000000)
        self.assertEqual(repacked.read_bytes(), destination.read_bytes())
        self.assertEqual(recovered.read_bytes(), source.read_bytes())
        with zipfile.ZipFile(recovered) as archive:
            prefix = "Forma-1.0.0-source/"
            self.assertEqual(archive.read(prefix + "rust-toolchain.toml"), PIN)
            self.assertNotIn(prefix + "rust-toolchain.release.toml", archive.namelist())
            for line in archive.read(prefix + "SHA256SUMS").decode().splitlines():
                expected, name = line.split("  ", 1)
                self.assertEqual(hashlib.sha256(archive.read(prefix + name)).hexdigest(), expected)
        # Recovering source must not reactivate a pin in the user's binary bundle.
        self.assertFalse((bundle / "rust-toolchain.toml").exists())

    def test_missing_conflicting_or_symlinked_release_pin_is_rejected(self):
        pin = self.root / "rust-toolchain.toml"
        pin.unlink()
        with self.assertRaisesRegex(packaging.PackagingError, "Missing release toolchain"):
            packaging.collect_files(self.root, source=True)
        self.write("rust-toolchain.release.toml", PIN)
        self.assertIn(Path("rust-toolchain.release.toml"), packaging.collect_files(self.root, source=True))
        self.write("rust-toolchain.toml", '[toolchain]\nchannel="different"\n')
        with self.assertRaisesRegex(packaging.PackagingError, "Conflicting release toolchain"):
            packaging.collect_files(self.root, source=True)
        self.write("rust-toolchain.toml", PIN)
        files = packaging.collect_files(self.root, source=True)
        self.assertIn(Path("rust-toolchain.toml"), files)
        self.assertNotIn(Path("rust-toolchain.release.toml"), files)
        pin.unlink()
        pin.symlink_to("rust-toolchain.release.toml")
        with self.assertRaisesRegex(packaging.PackagingError, "Symlink"):
            packaging.collect_files(self.root, source=True)

    def test_release_requires_both_valid_x86_64_executables_and_required_docs(self):
        self.write("bin/forma-studio", elf(), 0o755)
        with self.assertRaisesRegex(packaging.PackagingError, "example/forma_output"):
            packaging.collect_files(self.root, source=False)
        self.write("example/forma_output", elf(183), 0o755)
        with self.assertRaisesRegex(packaging.PackagingError, "non-x86-64"):
            packaging.collect_files(self.root, source=False)
        self.write("example/forma_output", elf(), 0o755)
        (self.root / "README.md").unlink()
        with self.assertRaisesRegex(packaging.PackagingError, "README.md"):
            packaging.collect_files(self.root, source=False)

    def test_symlink_files_and_parent_directories_are_never_followed(self):
        outside = Path(self.temporary.name) / "outside"
        outside.mkdir()
        (outside / "secret.rs").write_text("PRIVATE")
        link = self.root / "src/link.rs"
        link.symlink_to(outside / "secret.rs")
        with self.assertRaisesRegex(packaging.PackagingError, "Symlink"):
            packaging.collect_files(self.root, source=True)
        link.unlink()
        (self.root / "docs/outside").symlink_to(outside, target_is_directory=True)
        with self.assertRaisesRegex(packaging.PackagingError, "Symlink directory"):
            packaging.collect_files(self.root, source=True)
        (self.root / "docs/outside").unlink()
        (outside / "config.toml").write_text("PRIVATE")
        (self.root / ".cargo").symlink_to(outside, target_is_directory=True)
        with self.assertRaisesRegex(packaging.PackagingError, "Symlink"):
            packaging.collect_files(self.root, source=True)

    def test_disguised_compiled_source_is_rejected_and_zip_epoch_is_validated(self):
        self.write("src/not_source.rs", elf())
        with self.assertRaisesRegex(packaging.PackagingError, "Compiled binary"):
            packaging.collect_files(self.root, source=True)
        with self.assertRaises(packaging.PackagingError):
            packaging.archive_time(0)
        with self.assertRaises(packaging.PackagingError):
            packaging.regular_file(self.root, "../outside.txt")


if __name__ == "__main__":
    unittest.main()
