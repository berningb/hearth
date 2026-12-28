"""Look up Hearth notes or refresh the generated Rust reference. Python 3, no dependencies."""
import argparse
import os
import re
import sys
from datetime import datetime
from tempfile import NamedTemporaryFile
from pathlib import Path
from urllib.parse import unquote

BASE = Path(__file__).resolve().parent.parent
BOOK = BASE.parent / "Concept Vault"
GENERATED = BOOK / "Reference"
ROLES = ("Gauge", "Palette", "Patch", "Pix", "Quill", "Riggs", "Scout", "Lead")


def progress_name(role):
    thread = os.getenv("CODEX_THREAD_ID", "")
    if re.fullmatch(r"[0-9a-fA-F-]{36}", thread):
        return f"{role}-{thread}.md"
    return f"{role}.md"


def checkpoint(role, status, summary, book=BOOK):
    """Keep one short, replaceable progress record per owner."""
    if role not in ROLES or status not in ("working", "blocked", "ready"):
        raise ValueError("Unknown owner or status")
    summary = " ".join(summary.split())
    if not 1 <= len(summary) <= 320:
        raise ValueError("Use 1–320 characters for the checkpoint")
    folder = book / "Progress"
    folder.mkdir(exist_ok=True)
    stamp = datetime.now().astimezone().isoformat(timespec="minutes")
    with NamedTemporaryFile(mode="w", encoding="utf8", dir=folder, delete=False) as tmp:
        tmp.write(f"# {role} · {status} · {stamp}\n{summary}\n\n[[Current handoff]]\n")
    Path(tmp.name).replace(folder / progress_name(role))


def resume(book=BOOK, *, full=False, topic=False):
    print("Library: inspect local assets in Hearth. See Catalog/Reference workflow.md.")
    handoff = (book / "Current handoff.md").read_text(encoding="utf-8-sig").strip()
    if full:
        print(handoff)
    else:
        # Prefer the verified build when handoff entries have mixed ordering.
        # Fall back to the last entry when the build proof is unavailable.
        lines = [s for s in handoff.splitlines() if s.strip() and not s.startswith(("#", "![", "[["))]
        status = [s for s in lines if not s.startswith(("**Open work**", "**Next**"))]
        pending = [s for s in lines if s.startswith(("**Open work**", "**Next**"))]
        import json
        try:
            proof = book.parent / "game/target/hearth-checks/verified.json"
            build = json.loads(proof.read_text(encoding="utf-8-sig"))["hash"][:8].casefold()
            matching = [line for line in status if build in line.casefold()]
            status = matching or status
        except (OSError, KeyError, ValueError, TypeError):
            pass
        for line in status[-1:] + ([] if topic else pending[-1:]):
            limit = 180 if topic else 420
            print(line if len(line)<=limit else line[:limit].rsplit(" ",1)[0]+"...")
        print("Full handoff: --resume --full")
    progress = book / "Progress"
    records = list(progress.rglob("*.md") if full else progress.glob("*.md"))
    def modified(path):
        try:
            return path.stat().st_mtime_ns
        except FileNotFoundError:
            return 0
    records.sort(key=modified, reverse=True)
    if not full:
        # Ready entries stay recoverable until the lead reconciles them.
        # Read only pending chat IDs, plus unscoped legacy roles.
        import sqlite3
        from contextlib import closing
        db = book.parent / "game/work/hearth-batch/batch.sqlite"
        if db.exists():
            try:
                with closing(sqlite3.connect(db.as_uri() + "?mode=ro", uri=True, timeout=0.1)) as conn:
                    pending = {row[0] for row in conn.execute("SELECT id FROM jobs")}
                pending.add(os.getenv("CODEX_THREAD_ID", ""))
                records = [p for p in records if p.stem.partition("-")[2] in pending or "-" not in p.stem]
            except sqlite3.Error:
                pass
        records = records[:5]
    for record in records:
        try:
            lines = record.read_text(encoding="utf8").splitlines()
        except FileNotFoundError:
            continue
        if full or not lines or " · ready · " not in lines[0] or "-" in record.stem:
            print("\n" + "\n".join(lines[:2]))
PATTERN = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:async )?(struct|enum|fn|const|trait|type)\s+(\w+)")


def refresh():
    GENERATED.mkdir(exist_ok=True)
    pages = {"Native modules": [], "Regression tests": []}
    src = BASE / "src"
    crates = [m.parent for m in src.glob("*/Cargo.toml")]
    for path in sorted(p for p in src.rglob("*") if p.suffix in (".rs", ".wgsl")):
        items, tests, types = [], [], []
        test = False
        for line in path.read_text(encoding="utf8").splitlines():
            if line.strip() == "#[test]":
                test = True
            match = PATTERN.match(line)
            if match:
                kind, name = match.groups()
                target = tests if test else items if kind == "fn" else types
                if name not in target:
                    target.append(name)
                test = False
        name = path.relative_to(src).as_posix()
        header = f"## {name}\n[Source](../../game/src/{name})\n"
        pages["Native modules"].append(header + "\n".join(
            f"\n**{title}** · " + ", ".join(f"‘{n}’" for n in names)
            for title, names in (("Data", types), ("Functions", items)) if names))
        if tests:
            pages["Regression tests"].append(header + "\n" + "\n".join("- " + n for n in tests))
    for name, parts in pages.items():
        text = f"# {name}\n[[Start Here]] · [[Verification]] · [[Agent lookup]]\n\nGenerated from game/src by handbook.py. Use a test name with -Filter or search a symbol with rg. Nested functions may appear here.\n\n"
        (GENERATED / (name + ".md")).write_text(text + "\n\n".join(parts) + "\n", encoding="utf8")


def check(notes):
    targets = {p.stem.lower() for p in notes}
    errors = []
    for path, text in notes.items():
        for dest in re.findall(r"\[\[([^\]|#]+)", text):
            if (dest.split("/")[-1].lower() not in targets and not (BOOK / dest).exists()
                    and not (BOOK / "Attachments" / dest).is_file()):
                errors.append((path.name, dest))
        for dest in re.findall(r"\]\(([^)]+)\)", text):
            dest = unquote(dest.strip("<>").split("#")[0])
            if re.fullmatch(r"hearth-preview://open/[0-9a-f]{24}",dest):continue
            if dest.startswith(("https:", "http:", "obsidian:", "file:")):
                continue
            if not (path.parent / dest).exists():
                errors.append((path.name, dest))
    for entry in errors[:12]:
        print(*entry)
    print(f"{len(notes)} notes, {len(errors)} broken local references")
    if errors:
        raise SystemExit(1)


def lookup(notes, query, limit=6):
    words = query.casefold().split()
    phrase = " ".join(words)
    matches = []
    for path, text in notes.items():
        if path.parent.name=='Assets' and path.parent.parent.name=='Catalog' and path.stem.startswith('H-'):
            # Keep template text and URLs out of normal topic lookups.
            text='\n'.join(s for s in text.splitlines() if not s.startswith(('<!--','Edit below','[[Reuse library','- [')))
        title = path.stem.casefold()
        lines = text.splitlines()
        candidates = [(line.casefold(), i) for i, line in enumerate(lines)
                      if "handbook.py" not in line]
        score, number = max(((sum(word in line for word in words) * 3
                              + 2 * (phrase in line), -i)
                             for line, i in candidates), default=(0, 0))
        if score:
            rank = 4 * score + sum(word in title for word in words) - int(path.parent == GENERATED)
            rank += min(3, text.casefold().count(phrase))
            rank += 5 * lines[-number].startswith("#")
            matches.append((-rank, path, -number, lines[-number]))
    for _, path, line, excerpt in sorted(matches)[:limit]:
        start = max(0, min(excerpt.casefold().index(w) for w in words if w in excerpt.casefold()) - 34)
        print(f"{path.relative_to(BOOK)}:{line+1}  {excerpt[start:start+112]}")
    if not matches:
        print("No match. Try a shorter term or the web reference index.")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--full", action="store_true", help="Include complete handoff and six results on resume")
    parser.add_argument("--refresh", action="store_true")
    parser.add_argument("--check", action="store_true")
    action = parser.add_mutually_exclusive_group()
    action.add_argument("--resume", action="store_true", help="Show current handoff and pending work")
    action.add_argument("--checkpoint", nargs=3, metavar=("ROLE", "STATUS", "SUMMARY"))
    action.add_argument("--clear", choices=ROLES, help="Retire one integrated checkpoint")
    parser.add_argument("query", nargs="*")
    args = parser.parse_args()
    if args.checkpoint:
        try:
            checkpoint(*args.checkpoint)
        except ValueError as exc:
            parser.error(str(exc))
    if args.clear:
        record = BOOK / "Progress" / progress_name(args.clear)
        if record.is_file():
            archive = record.parent / "Archive"
            archive.mkdir(exist_ok=True)
            record.rename(archive / f"{record.stem}-{record.stat().st_mtime_ns}.md")
    if args.resume:
        try:
            import hearth_refs
            refs=hearth_refs.refresh()
            if refs['issues']:print('Reference differences:',len(refs['issues']),str(refs['issues'][0])[:125])
        except Exception as exc:print('Reference refresh unavailable:',type(exc).__name__)
        resume(full=args.full, topic=bool(args.query))
    if not (args.refresh or args.check or args.query):
        if not (args.resume or args.checkpoint or args.clear):
            parser.print_help()
        sys.exit()
    if args.refresh:
        refresh()
    notes = {p: p.read_text(encoding="utf-8-sig") for p in BOOK.rglob("*.md")
             if not any(part.startswith(".") for part in p.relative_to(BOOK).parts)
             and (args.check or args.full or BOOK / "Progress" not in p.parents)}
    if args.check:
        check(notes)
    if args.query:
        lookup({p: v for p, v in notes.items() if args.full or BOOK / "Progress" not in p.parents}, " ".join(args.query), 3 if args.resume and not args.full else 6)
