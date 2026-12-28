"""Coordinate one local Hearth release across overlapping Codex threads."""
import argparse
import msvcrt
import os
from pathlib import Path
import sqlite3
import subprocess
from contextlib import closing

ROOT = Path(__file__).resolve().parent.parent
STATE = ROOT / "work" / "hearth-batch"


def run_script(name, *args):
    # Let Windows PowerShell discover its own modules. An inherited PowerShell
    # 7 module path can shadow Windows' Get-FileHash during packaging.
    env = dict(os.environ, HEARTH_BATCH_OWNER="1")
    env.pop("PSMODULEPATH", None)
    subprocess.run(["powershell.exe", "-NoProfile", "-ExecutionPolicy", "Bypass",
                    "-File", str(ROOT / "tools" / name), *args], cwd=ROOT, check=True,
                   env=env)


def pending(db):
    return db.execute("SELECT id, state FROM jobs ORDER BY id").fetchall()


def coordinate(action, thread, folder=STATE, run=run_script):
    folder.mkdir(parents=True, exist_ok=True)
    db = sqlite3.connect(folder / "batch.sqlite", timeout=60, isolation_level=None)
    with closing(db), db, open(folder / "release.lock", "a+b") as lock:
        db.execute("BEGIN IMMEDIATE")
        db.execute("CREATE TABLE IF NOT EXISTS jobs(id TEXT PRIMARY KEY, state TEXT)")
        db.execute("CREATE TABLE IF NOT EXISTS revision(n INTEGER)")
        db.execute("INSERT INTO revision SELECT 0 WHERE NOT EXISTS (SELECT 1 FROM revision)")
        if action in ("status", "guard"):
            rows = pending(db)
            if rows:
                for key, state in rows:
                    print(key, state)
                if action == "guard":
                    raise SystemExit("Shared batch pending. Use python game/tools/batch.py ready after your edits.")
            elif action == "status":
                print("No pending changes.")
            return
        if action == "begin":
            db.execute("INSERT OR REPLACE INTO jobs VALUES (?, 'working')", (thread,))
            db.execute("UPDATE revision SET n=n+1")
            db.commit()
            print("Registered", thread)
            return
        if action in ("blocked", "ready"):
            if not db.execute("UPDATE jobs SET state=? WHERE id=?", (action, thread)).rowcount:
                raise SystemExit("No registration for this thread. Check batch.py status.")
        rows = pending(db)
        if not rows or any(state != "ready" for _, state in rows):
            db.commit()
            print("Combined release deferred." if rows else "Nothing pending.")
            return
        lock.seek(0)
        try:
            msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
        except OSError as exc:
            if exc.errno != 13:
                raise
            db.commit()
            print("Combined release already running.")
            return
        while True:
            version = db.execute("SELECT n FROM revision").fetchone()
            db.commit()
            failure = None
            try:
                run("verify.ps1", "-Suite", "Build")
            except subprocess.CalledProcessError as exc:
                failure = exc
            db.execute("BEGIN IMMEDIATE")
            if version != db.execute("SELECT n FROM revision").fetchone():
                if any(state != "ready" for _, state in pending(db)):
                    print("New edits registered. Combined release deferred.")
                    return
                continue
            if failure:
                raise failure
            # Keep registration atomic with the final source check and install.
            run("package.ps1", "-Main")
            db.execute("DELETE FROM jobs")
            print("Combined release installed and hash checked.")
            return


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["begin", "ready", "blocked", "status", "retry", "guard"])
    parser.add_argument("--thread", default=os.getenv("CODEX_THREAD_ID"))
    args = parser.parse_args()
    if args.action in ("begin", "ready", "blocked") and not args.thread:
        parser.error("Provide --thread with a unique stable chat ID")
    coordinate(args.action, args.thread)
