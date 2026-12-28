# Skill index
[[Frog routing]] · [[Lighting and art]]

Local references observed during Hearth work. Open only the skill needed for the task. If a versioned plugin path changes, resolve its name in the session skill catalog.

| Task | Skill and typical owner |
| --- | --- |
| Dispatch | [frog-workers](file:///C:/Users/berni/.codex/skills/frog-workers/SKILL.md) for all frogs |
| 2D and pixel materials | [pixelcore](file:///C:/Users/berni/.codex/skills/pixelcore/SKILL.md) for Pix, Riggs and Palette |
| Creating or editing 3D models | [sculta](file:///C:/Users/berni/.codex/skills/sculta/SKILL.md) required by [AGENTS.md](../AGENTS.md). Ask before changing modeling tools |
| Motion and poses | [animation-direction](file:///C:/Users/berni/.codex/skills/animation-direction/SKILL.md) for Riggs · [[Villager running animation]] |
| UI and visual review | [frontend-design](file:///C:/Users/berni/.codex/skills/frontend-design/SKILL.md) for Palette |
| Profiling | [performance-optimization](file:///C:/Users/berni/.agents/skills/performance-optimization/SKILL.md) |
| New worker setup | [create-subagent](file:///C:/Users/berni/.agents/skills/create-subagent/SKILL.md) |
| Debug and regressions | [systematic-debugging](file:///C:/Users/berni/.codex/plugins/cache/openai-curated-remote/superpowers/7.1.0/skills/systematic-debugging/SKILL.md) for Gauge or Patch, [test-driven-development](file:///C:/Users/berni/.codex/plugins/cache/openai-curated-remote/superpowers/7.1.0/skills/test-driven-development/SKILL.md) for Patch |
| Final checks | [verification-before-completion](file:///C:/Users/berni/.codex/plugins/cache/openai-curated-remote/superpowers/7.1.0/skills/verification-before-completion/SKILL.md) and [[Verification]] |

Other historical setup and reference skills include [skill-installer](file:///C:/Users/berni/.codex/skills/.system/skill-installer/SKILL.md), [plugin-management](file:///C:/Users/berni/.codex/plugins/cache/openai-curated-remote/plugin-management/0.1.2-proactive.1/skills/plugin-management/SKILL.md), [video-understanding](file:///C:/Users/berni/.codex/plugins/cache/openai-curated-remote/video-tool/0.3.6/skills/video-understanding/SKILL.md).

## Worker status
The assigned worker claims their own display name for real work and releases it on exit, including failures. Example for Pix in PowerShell

```powershell
$workers = 'C:/Users/berni/Documents/Codex/2026-12-16/realtime-voice-chat-5/outputs/Frog-Workers/workers.py'
python $workers claim Pix
# Perform assigned work
python $workers release Pix
```
Hooks cover normal activity changes. Keep private keys and logs out of notes.
