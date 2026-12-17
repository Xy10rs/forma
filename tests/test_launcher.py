"""Exercise launch routing and the installed entry with harmless fake programs."""
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import sys
import tempfile
import unittest

SOURCE = Path(__file__).resolve().parents[1]


class LaunchTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="forma-launch-")
        self.base = Path(self.temporary.name)
        self.release = self.base / 'Forma spaces "quote" $cash `tick` %field \\backslash'
        self.release.mkdir()
        for name in ("forma", "install-desktop.sh", "uninstall-desktop.sh"):
            shutil.copy2(SOURCE / name, self.release / name)
        for name in ("scripts", "assets"):
            shutil.copytree(SOURCE / name, self.release / name)
        self.cwd = self.base / "project directory"
        self.cwd.mkdir()
        self.mockbin = self.base / "mockbin"
        self.mockbin.mkdir()
        self.log = self.base / "vso.json"
        self.env = dict(os.environ)
        for key in ("container", "CONTAINER_ID", "CONTAINER_NAME", "DISTROBOX_ENTER_PATH",
                    "FORMA_NATIVE", "FORMA_LAUNCH_CONTEXT"):
            self.env.pop(key, None)
        self.env.update(PATH=str(self.mockbin) + os.pathsep + os.environ["PATH"],
                        FORMA_VSO_LOG=str(self.log), XDG_DATA_HOME=str(self.base / "user data"))
        (self.release / "bin").mkdir()
        self.script(self.release / "bin/forma-studio", """
import json, os, sys
print(json.dumps({'args': sys.argv[1:], 'cwd': os.getcwd(),
                  'context': os.environ.get('FORMA_LAUNCH_CONTEXT')}))
""")
        self.script(self.mockbin / "vso", """
import json, os, sys
with open(os.environ['FORMA_VSO_LOG'], 'w') as stream: json.dump(sys.argv[1:], stream)
assert sys.argv[1:4] == ['native', 'run', '--'], sys.argv
os.chdir('/')
os.execv(sys.argv[4], sys.argv[4:])
""")
        # Supply mock OS files to this copy, without changing the real host.
        self.os_release = self.base / "os-release"
        self.os_release.write_text('ID=debian\n')
        launcher = self.release / "scripts/launch.sh"
        text = launcher.read_text().replace("/etc/os-release", shlex.quote(str(self.os_release)))
        text = text.replace("/run/.containerenv", shlex.quote(str(self.base / "containerenv")))
        text = text.replace("/.dockerenv", shlex.quote(str(self.base / "dockerenv")))
        launcher.write_text(text)

    def tearDown(self):
        self.temporary.cleanup()

    @staticmethod
    def script(path, text):
        path.write_text(f"#!{sys.executable}\n" + text)
        path.chmod(0o755)

    def run_forma(self, *args):
        result = subprocess.run([str(self.release / "forma"), *args], cwd=self.cwd,
                                env=self.env, capture_output=True, text=True, timeout=5)
        self.assertEqual(result.returncode, 0, result.stderr)
        return json.loads(result.stdout)

    def test_other_linux_keeps_arguments_and_cwd(self):
        args = ("--language", "en", "a project.json", "$(false); & literal", "")
        output = self.run_forma(*args)
        self.assertEqual(output["args"], list(args))
        self.assertEqual(output["cwd"], str(self.cwd))
        self.assertFalse(self.log.exists())

    def test_vanilla_host_uses_existing_vso_and_restores_cwd(self):
        self.os_release.write_text('ID="vanilla"\n')
        output = self.run_forma("--doctor", "my project.json")
        self.assertEqual(output["args"], ["--doctor", "my project.json"])
        self.assertEqual(output["cwd"], str(self.cwd))
        self.assertEqual(output["context"], "vso")
        self.assertEqual(json.loads(self.log.read_text())[:3], ["native", "run", "--"])

    def test_inside_vso_does_not_reenter(self):
        self.os_release.write_text('ID=vanilla\n')
        self.env["CONTAINER_ID"] = "apx-vso-native"
        self.run_forma("--vso", "--version")
        self.assertFalse(self.log.exists())

    def test_native_flag_and_environment_bypass_auto(self):
        self.os_release.write_text('ID=vanilla\n')
        self.assertEqual(self.run_forma("--native", "--version")["args"], ["--version"])
        self.env["FORMA_NATIVE"] = "1"
        self.run_forma("--doctor")
        self.assertFalse(self.log.exists())

    def test_explicit_vso_works_when_auto_is_uncertain(self):
        output = self.run_forma("--vso", "--language", "ru", "project.json")
        self.assertEqual(output["args"], ["--language", "ru", "project.json"])
        self.assertTrue(self.log.exists())

    def test_missing_binary_is_actionable(self):
        (self.release / "bin/forma-studio").unlink()
        result = subprocess.run([str(self.release / "forma")], env=self.env,
                                capture_output=True, text=True, timeout=5)
        self.assertEqual(result.returncode, 126)
        self.assertIn("complete release archive", result.stderr)

    def desktop_command(self, action, *args):
        result = subprocess.run([str(self.release / (action + "-desktop.sh")), *args],
                                env=self.env, capture_output=True, text=True, timeout=10)
        self.assertEqual(result.returncode, 0, result.stderr)
        return Path(self.env["XDG_DATA_HOME"]) / "applications/io.forma.Studio.desktop"

    def test_install_and_uninstall_keep_unrelated_files(self):
        desktop = self.desktop_command("install", "--vso")
        text = desktop.read_text()
        self.assertIn("Name=Forma\n", text)
        self.assertIn("Categories=Development;IDE;", text)
        self.assertIn(" --vso %f\n", text)
        unrelated = desktop.parent / "keep.desktop"
        unrelated.write_text("keep")
        self.desktop_command("uninstall")
        self.assertFalse(desktop.exists())
        self.assertEqual(unrelated.read_text(), "keep")

    @unittest.skipUnless(shutil.which("gio"), "gio is needed to validate Desktop Entry Exec parsing")
    def test_gio_launches_entry_with_exact_special_character_path(self):
        desktop = self.desktop_command("install", "--native")
        project = self.cwd / "my project.json"
        project.write_text("{}")
        result = subprocess.run([shutil.which("gio"), "launch", str(desktop), str(project)],
                                env=self.env, capture_output=True, text=True, timeout=10)
        self.assertEqual(result.returncode, 0, result.stderr)
        output = json.loads(result.stdout)
        self.assertEqual(output["args"], [str(project)])

    def test_foreign_desktop_entry_is_preserved(self):
        desktop = Path(self.env["XDG_DATA_HOME"]) / "applications/io.forma.Studio.desktop"
        desktop.parent.mkdir(parents=True)
        desktop.write_text("[Desktop Entry]\nName=Someone else's entry\n")
        result = subprocess.run([str(self.release / "install-desktop.sh")], env=self.env,
                                capture_output=True, text=True, timeout=10)
        self.assertEqual(result.returncode, 1)
        self.assertIn("Someone else's entry", desktop.read_text())


if __name__ == "__main__":
    unittest.main(verbosity=2)
