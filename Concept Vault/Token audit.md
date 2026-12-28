# Token audit
[[Verification]] · [[Frog routing]]

Snapshot from the local thread counters before this vault was written, 2026-12-18. Main thread plus its 49 descendant threads. Cached inputs are a subset of total input.

| Context | Fresh input | Cached input | Output |
| --- | ---: | ---: | ---: |
| Main | 3,669,806 | 473,983,438 | 716,736 |
| Frogs | 4,241,927 | 359,201,732 | 866,917 |

99.06% of input was cached. Repeated context transmission makes the raw total look enormous. These are cumulative token counters, with no direct conversion to plan usage, dollars or quota. Frogs consumed 53.6% of fresh input. Some 3,400 calls contained file-reading patterns and 2,600 contained searches. They can overlap. These are approximate local pattern counts.

## Local measurements

Run `python game/tools/usage.py` inside Codex to count this thread and descendants. Use --thread UUID for a different thread or --turn UUID for one root turn. The meter scans local session headers and sums unique per-response counters only. It reports separate fresh input, cached input and output. First input is already included. No prompts or logs are copied. Missing or archived sessions and legacy logs without response records can make totals incomplete. Live totals exclude requests still running.

The animation chat before its first audit processed 60,605,492 tokens across 488 calls including three frogs. Fresh input was 488,792 and output was 142,665. Those frogs started around 187,000 input tokens each. For future comparisons check first input per new frog and fresh input per comparable feature. Report measured changes separately from estimated savings.

The compact --resume command preserves pending checkpoints and shows up to three topic matches. A plain lookup still returns up to six. For visual checks use `./game/tools/review-frames.ps1 -Frames "game/vault*.png"` with the appropriate frame glob. It samples up to six images into work/ in filename order. Use zero-padded names and inspect relevant frames individually when timing or details matter.

## How to spend less
1. Start a fresh thread at a feature boundary with [[Current handoff]] and one specific request. Reference files by path. Leave the full earlier thread out.
2. Search by symbol using [[Source map]]. Avoid dumping large files and base64 image data. Review only the relevant screenshot.
3. Assign one owner to each file or function. Use short briefs without inherited chat history where supported. Keep verification centralized.
4. Use the targeted test script. Run the full replay only when shared behavior or release readiness changes.
5. Update one affected page in place. Do not append build logs to this vault.

Use [[Agent lookup]] for a six-result search, [[Visual atlas]] for named captures and [[Verification]] for one-command testing and packaging. Keep raw usage records and chat logs out of the repository.
