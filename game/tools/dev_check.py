"""Run python game/tools/dev_check.py for a shared, compile-only Hearth check."""
import argparse
import errno
import hashlib
import json
import msvcrt
import os
from pathlib import Path
import subprocess
import sys
import time
import uuid

from verify_cargo import source_hash


ROOT = Path(__file__).resolve().parent.parent


def acquire(lock):
    # Windows releases the byte range automatically if the owner dies.
    while True:
        try:
            lock.seek(0)
            msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
            return
        except OSError as exc:
            if exc.errno != errno.EACCES:
                raise
            time.sleep(0.05)


def fingerprint(root, env):
    options = {k: v for k, v in env.items() if k.startswith(("CARGO_", "RUST"))}
    digest = hashlib.sha256(json.dumps(options, sort_keys=True).encode())
    folders = [p / ".cargo" for p in (root, *root.parents)]
    folders.append(Path(env["CARGO_HOME"]))
    for folder in folders:
        for name in ("config", "config.toml"):
            config = folder / name
            if config.is_file():
                digest.update(str(config).encode())
                digest.update(config.read_bytes())
    digest.update(source_hash(root).encode())
    return digest.hexdigest()


def receipt(lock):
    # Only byte zero is locked. Read the last success ID before joining the queue.
    lock.seek(1)
    return lock.read()


def check(root, crate=None, build=False):
    rust = root / "work" / "rustlocal"
    cargo = rust / "cargo" / "bin" / "cargo.exe"
    # Checks through a junction and checks from the resolved repo produce
    # different Cargo fingerprints. Keep this cache independent of raw Cargo.
    target = root / "target"
    if not build:
        target = target / "agent-check"
    target.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, CARGO_HOME=str(rust / "cargo"), RUSTUP_HOME=str(rust / "rustup"),
               CARGO_TARGET_DIR=str(target), PATH=str(cargo.parent) + os.pathsep + os.environ["PATH"])
    args = ["build" if build else "check", "--offline", "--locked"]
    if crate:
        args += ["-p", "hearth-" + crate]
    if build:
        args += ["--config", "iteration.toml"]

    def inputs():
        key = hashlib.sha256(json.dumps(args).encode())
        key.update(fingerprint(root, env).encode())
        if build:
            key.update((root / "iteration.toml").read_bytes())
        return key.hexdigest()

    with (target / "dev-check.lock").open("a+b", buffering=0) as lock:
        seen = receipt(lock)
        acquire(lock)
        latest = receipt(lock)
        before = inputs()
        if latest != seen and latest.partition(b" ")[2] == before.encode():
            print("Shared concurrent Hearth check passed.")
            return 0
        lock.truncate(1)
        result = subprocess.run([cargo, *args], cwd=root, env=env)
        if result.returncode:
            return result.returncode
        if inputs() != before:
            print("Hearth inputs changed during compilation. Repeat dev_check.py.", file=sys.stderr)
            return 1
        lock.write(f"{uuid.uuid4().hex} {before}".encode())
        return 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--crate", choices=["simulation", "rendering", "ui", "embedded", "materials", "fixtures", "goods"])
    mode.add_argument("--build", action="store_true", help="Build incremental development binary under target/debug")
    options = parser.parse_args()
    sys.exit(check(ROOT, options.crate, options.build))
