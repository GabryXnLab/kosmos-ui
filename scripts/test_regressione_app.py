"""La cartella delle catture di regressione-app.sh è la stessa per il checkout principale e per una sua worktree (C-03)."""
import os, subprocess, tempfile, unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("regressione-app.sh")


def git(cwd, *a):
    subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", *a], cwd=cwd, check=True, capture_output=True)


def cartella(repo):
    r = subprocess.run(
        [str(SCRIPT), "--app", f"{repo}:pkg", "--schermate", "a", "--etichetta", "x", "--a-secco"],
        check=True, capture_output=True, text=True, env={**os.environ, "KOSMOS_REGRESSIONE_CACHE": "/c"})
    return r.stdout.strip()


class Cartella(unittest.TestCase):
    def test_worktree_come_principale(self):
        with tempfile.TemporaryDirectory() as t:
            main = Path(t) / "app"
            main.mkdir()
            git(main, "init", "-q")
            git(main, "commit", "-q", "--allow-empty", "-m", "i")
            wt = main / ".claude" / "worktrees" / "n7"
            git(main, "worktree", "add", "-q", str(wt))
            self.assertEqual(cartella(main), "/c/app-pkg")
            self.assertEqual(cartella(wt), "/c/app-pkg")


if __name__ == "__main__":
    unittest.main()
