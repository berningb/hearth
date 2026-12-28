import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase
from batch import coordinate


class BatchTests(TestCase):
    def setUp(self):
        temp = TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.path = Path(temp.name)
        self.calls = []

    def job(self, action, key="a", run=None):
        coordinate(action, key, self.path, run or (lambda *args: self.calls.append(args[0])))

    def test_parallel(self):
        with ThreadPoolExecutor(5) as pool:
            list(pool.map(lambda i: self.job("begin", str(i)), range(5)))
            list(pool.map(lambda i: self.job("ready", str(i)), range(5)))
        self.job("retry")
        self.assertEqual(self.calls, ["verify.ps1", "package.ps1"])

    def test_blocked(self):
        self.job("begin")
        self.job("begin", "b")
        self.job("blocked")
        self.job("ready", "b")
        self.job("retry")
        self.assertEqual(self.calls, [])
        with self.assertRaises(SystemExit):
            self.job("guard")
        self.job("ready")
        self.job("guard")
        self.assertEqual(self.calls, ["verify.ps1", "package.ps1"])

    def test_edit_during_build(self):
        self.job("begin")
        def edit(name, *args):
            self.assertEqual(name, "verify.ps1")
            self.job("begin", "b")
        self.job("ready", run=edit)
        self.job("ready", "b")
        self.assertEqual(self.calls, ["verify.ps1", "package.ps1"])

    def test_fast_edit_during_build(self):
        self.job("begin")
        def edit(name, *args):
            self.calls.append(name)
            if len(self.calls) == 1:
                self.job("begin", "b")
                self.job("ready", "b")
        self.job("ready", run=edit)
        self.assertEqual(self.calls, ["verify.ps1", "verify.ps1", "package.ps1"])

    def test_failures(self):
        for script in ("verify.ps1", "package.ps1"):
            def fail(name, *args):
                if name == script:
                    raise subprocess.CalledProcessError(1, name)
                self.assertEqual(name, "verify.ps1")
            self.job("begin")
            with self.assertRaises(subprocess.CalledProcessError):
                self.job("ready", run=fail)
            self.job("retry")
            self.assertEqual(self.calls, ["verify.ps1", "package.ps1"])
            self.calls.clear()

class IntegrationTests(TestCase):
    def test_real_powershell_dispatch(self):
        import batch
        from unittest.mock import patch
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name in ("verify.ps1", "package.ps1"):
                (root / name).write_text(
                    "if ($env:HEARTH_BATCH_OWNER -ne '1') {exit 2}\n"
                    "Add-Content -Path calls.txt -Value ($args -join ' ') -Encoding ascii\n")
            with patch.object(batch, "ROOT", root):
                coordinate("begin", "a", root)
                coordinate("begin", "b", root)
                coordinate("ready", "a", root)
                self.assertFalse((root / "calls.txt").exists())
                coordinate("ready", "b", root)
                self.assertEqual((root / "calls.txt").read_text().splitlines(),
                                 ["-Suite Build", "-Main"])

    def test_separate_progress(self):
        import handbook
        from unittest.mock import patch
        with TemporaryDirectory() as tmp:
            for key in ("a", "b"):
                with patch.dict("os.environ", CODEX_THREAD_ID=key * 36):
                    handbook.checkpoint("Lead", "working", key, Path(tmp))
            self.assertEqual(len(list((Path(tmp) / "Progress").glob("Lead-*.md"))), 2)
