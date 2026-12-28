"""Local Codex token counts. Prints numeric aggregates only, never chat content."""
import argparse
from collections import Counter
import json
import os
from pathlib import Path
from uuid import UUID


def sessions(folder, root):
    paths, children = {}, {}
    for file in folder.rglob("rollout-*.jsonl"):
        try:
            with file.open("rb") as stream:
                header = json.loads(stream.readline())
            if header.get("type") != "session_meta":
                continue
            meta = header["payload"]
            source = meta.get("source")
            spawn = source.get("subagent", {}).get("thread_spawn", {}) if isinstance(source, dict) else {}
            key = meta["id"]
            parent = spawn.get("parent_thread_id")
            paths.setdefault(key, []).append(file)
            if parent:
                children.setdefault(parent, set()).add(key)
        except (OSError, ValueError, KeyError, AttributeError, TypeError):
            continue
    if root not in paths:
        raise SystemExit("Thread not found in local session logs.")
    queue, visited = [root], set()
    while queue:
        key = queue.pop(0)
        if key in visited:
            continue
        visited.add(key)
        yield key, sorted(paths[key])
        queue.extend(sorted(children.get(key, ())))


def counts(files, thread, seen, turn=None):
    stats = Counter()
    for path in files:
        with path.open("rb") as stream:
            for raw in stream:
                if b'"token_usage_record"' not in raw:
                    continue
                try:
                    record = json.loads(raw)
                    if record["type"] != "token_usage_record":
                        continue
                    item = record["payload"]
                    if item["thread_id"] != thread or (turn and item.get("root_turn_id") != turn):
                        continue
                    response = item["response_id"]
                    if not response or response in seen:
                        continue
                    usage = item["usage"]
                    tokens, cached, output = (usage[k] for k in
                        ("input_tokens", "cached_input_tokens", "output_tokens"))
                    if not 0 <= cached <= tokens or output < 0:
                        raise ValueError()
                except (ValueError, KeyError, TypeError):
                    stats["skipped"] += 1
                    continue
                if not stats["calls"]:
                    stats["first"] = tokens
                seen.add(response)
                stats.update(calls=1, fresh=tokens-cached, cached=cached, output=output)
    return stats


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--thread", default=os.getenv("CODEX_THREAD_ID"))
    parser.add_argument("--turn", help="Optional root turn UUID")
    parser.add_argument("--sessions", type=Path, default=Path(os.getenv("CODEX_HOME", Path.home()/".codex"))/"sessions")
    args = parser.parse_args()
    if not args.thread:
        parser.error("Use --thread UUID outside Codex.")
    root = str(UUID(args.thread))
    total, seen = Counter(), set()
    print("Scope       Calls   First input       Fresh        Cached      Output")
    for i, (key, files) in enumerate(sessions(args.sessions, root)):
        row = counts(files, key, seen, args.turn)
        total.update(row)
        if row["calls"]:
            name = "Main" if not i else f"Frog {i}"
            print(f"{name:<11}{row['calls']:5,}{row['first']:14,}{row['fresh']:12,}{row['cached']:14,}{row['output']:12,}")
    if not total["calls"]:
        raise SystemExit("No matching per-response usage records.")
    print(f"Total      {total['calls']:5,}{'-':>14}{total['fresh']:12,}{total['cached']:14,}{total['output']:12,}")
    if total["skipped"]:
        print(f"Skipped {total['skipped']} incomplete usage records.")


if __name__ == "__main__":
    main()
