"""Exercise packaged-directory toolchain selection with the real rustup proxy.

The linked test toolchains contain harmless scripts, so no compiler download or
compilation is needed. All rustup settings are isolated from the user's homes.
"""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
import zipfile

from test_packaging import elf

SOURCE = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SOURCE / "scripts"))
import package_release as packaging

RUSTUP = shutil.which("rustup")
DEFAULT_TOOLCHAIN = "forma-packaging-default"
CHOSEN_TOOLCHAIN = "forma-packaging-choice"


@unittest.skipUnless(RUSTUP and os.name == "posix", "real rustup is needed for toolchain-selection checks")
class RustupPackagingTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="forma rustup packaging ")
        self.addCleanup(self.temporary.cleanup)
        self.base = Path(self.temporary.name)
        self.environment = dict(os.environ)
        self.environment.pop("RUSTUP_TOOLCHAIN", None)
        self.environment.update(
            RUSTUP_HOME=str(self.base / "rustup home"),
            CARGO_HOME=str(self.base / "cargo home"),
            RUSTUP_AUTO_INSTALL="0",
            RUSTUP_TERM_COLOR="never",
            # Even an unintended download attempt must stay local and fail.
            RUSTUP_DIST_SERVER=(self.base / "no distribution server").as_uri(),
            RUSTUP_UPDATE_ROOT=(self.base / "no update server").as_uri(),
            LC_ALL="C",
        )
        self.proxies = self.base / "cargo home" / "bin"
        self.proxies.mkdir(parents=True)
        for tool in ("cargo", "rustc"):
            (self.proxies / tool).symlink_to(Path(RUSTUP).absolute())
        for name in (DEFAULT_TOOLCHAIN, CHOSEN_TOOLCHAIN):
            toolchain = self.base / name
            (toolchain / "bin").mkdir(parents=True)
            (toolchain / "lib" / "rustlib").mkdir(parents=True)
            for tool in ("cargo", "rustc"):
                program = toolchain / "bin" / tool
                program.write_text(f"#!/bin/sh\nprintf '%s\\n' '{tool} from {name}'\n")
                program.chmod(0o755)
            self.rustup("toolchain", "link", name, str(toolchain))
        self.rustup("default", DEFAULT_TOOLCHAIN)

        self.repository = self.base / "source checkout"
        self.repository.mkdir()
        for relative in packaging.COMMON_REQUIRED:
            self.write(relative, "fixture\n")
        self.write("Cargo.toml", '[package]\nname="forma"\nversion="1.0.0"\n')
        pin_path = SOURCE / "rust-toolchain.toml"
        if not pin_path.exists():
            pin_path = SOURCE / "rust-toolchain.release.toml"
        self.pin = pin_path.read_bytes()
        self.write("rust-toolchain.toml", self.pin)
        for directory in packaging.TREE_SUFFIXES:
            (self.repository / directory).mkdir(parents=True, exist_ok=True)
        for relative in packaging.BINARY_FILES:
            self.write(relative, elf(), mode=0o755)

    def write(self, relative, data, mode=0o644):
        path = self.repository / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data.encode() if isinstance(data, str) else data)
        path.chmod(mode)

    def rustup(self, *arguments, cwd=None):
        result = subprocess.run([RUSTUP, *arguments], cwd=cwd or self.base,
                                env=self.environment, capture_output=True,
                                text=True, timeout=10)
        self.assertEqual(result.returncode, 0, result.stderr)
        return result

    def extract(self, *, source):
        kind = "source" if source else "linux-x86_64"
        destination = self.base / f"{kind}.zip"
        packaging.write_archive(self.repository, destination, source=source)
        with zipfile.ZipFile(destination) as archive:
            archive.extractall(self.base / "extracted")
        return self.base / "extracted" / f"Forma-1.0.0-{kind}"

    def tool(self, tool, cwd, *, toolchain=None):
        environment = dict(self.environment)
        if toolchain is not None:
            environment["RUSTUP_TOOLCHAIN"] = toolchain
        return subprocess.run([str(self.proxies / tool), "--version"], cwd=cwd,
                              env=environment, capture_output=True,
                              text=True, timeout=10)

    def assert_toolchain(self, directory, expected, *, toolchain=None):
        for tool in ("cargo", "rustc"):
            with self.subTest(tool=tool, directory=directory, expected=expected):
                result = self.tool(tool, directory, toolchain=toolchain)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(result.stdout.strip(), f"{tool} from {expected}")

    def test_source_pin_stays_active_while_binary_and_nested_outputs_use_default(self):
        source = self.extract(source=True)
        self.assertEqual((source / "rust-toolchain.toml").read_bytes(), self.pin)
        # Negative control: the original layout selects an unavailable release
        # compiler even though a valid default toolchain is already installed.
        result = self.tool("cargo", source)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("is not installed", result.stderr)
        self.assertNotIn(DEFAULT_TOOLCHAIN, result.stderr)

        binary = self.extract(source=False)
        nested = binary / "outputs" / "generated app"
        nested.mkdir(parents=True)
        for directory in (binary, nested):
            self.assert_toolchain(directory, DEFAULT_TOOLCHAIN)

    def test_binary_bundle_respects_environment_and_directory_overrides(self):
        binary = self.extract(source=False)
        nested = binary / "outputs" / "generated app"
        nested.mkdir(parents=True)
        self.assert_toolchain(binary, CHOSEN_TOOLCHAIN, toolchain=CHOSEN_TOOLCHAIN)
        self.rustup("override", "set", CHOSEN_TOOLCHAIN, cwd=binary)
        self.assert_toolchain(nested, CHOSEN_TOOLCHAIN)
        self.assert_toolchain(nested, DEFAULT_TOOLCHAIN, toolchain=DEFAULT_TOOLCHAIN)


if __name__ == "__main__":
    unittest.main(verbosity=2)
