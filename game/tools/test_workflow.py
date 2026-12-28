import io
import json
from contextlib import redirect_stdout
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase, main

import handbook
import usage


class Workflow(TestCase):
    def test_resume(self):
        with TemporaryDirectory() as tmp:
            book = Path(tmp)
            (book / "Current handoff.md").write_text("# Title\n" + "old " * 500 + "\nLatest\n**Open work** test")
            handbook.checkpoint("Patch", "blocked", "need map", book)
            for full, topic in [(False, True), (False, False), (True, True)]:
                with redirect_stdout(io.StringIO()) as out:
                    handbook.resume(book, full=full, topic=topic)
                result = out.getvalue()
                self.assertIn("Latest", result)
                self.assertIn("need map", result)
                self.assertEqual("old " in result, full)
                self.assertEqual("Open work" in result, full or not topic)

    def test_usage(self):
        with TemporaryDirectory() as tmp:
            base = Path(tmp)
            for key, parent in [('a',None),('b','a'),('c','b'),('other',None)]:
                header = dict(id=key, source=dict(subagent=dict(thread_spawn=dict(parent_thread_id=parent))))
                record = dict(thread_id=key, root_turn_id='one', response_id=key,
                              usage=dict(input_tokens=30, cached_input_tokens=24, output_tokens=7))
                with (base / f"rollout-{key}.jsonl").open("w") as log:
                    for kind, payload in [('session_meta',header),('token_usage_record',record),
                                          ('token_usage_record',record)]:
                        print(json.dumps(dict(type=kind, payload=payload)), file=log)
                    log.write('{"type":"token_usage_record"')
            tree = list(usage.sessions(base, "a"))
            self.assertEqual([k for k,_ in tree], list("abc"))
            for key, files in tree:
                row = usage.counts(files, key, set(), "one")
                self.assertEqual((row["calls"],row["fresh"],row["cached"],row["output"],row["skipped"]), (1,6,24,7,1))
                self.assertFalse(usage.counts(files,key,set(),"two")["calls"])


if __name__ == "__main__":
    main()
