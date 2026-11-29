---
type: SessionRecord
id: karpathy-session-4fad897ff9f1a99a
title: Karpathy session 4fad897ff9f1
tags:
- karpathy
- session-learning
sources:
- resource: session:c459fdd0-a434-40e1-9c58-911768f70941
generated:
  by: pk/1.11.0
  at: 2026-11-29T12:53:07.289595+00:00
created_at: 2026-11-29T12:53:07.289595+00:00
updated_at: 2026-11-29T12:53:07.289595+00:00
revision: 0
---

## Delta

opencode chats through your Codex subscription now work, using a new `opencode-codex` command. In my tests the prompt is about 11 KB instead of 334 KB, which is under the proxy's 64 KiB cap. `opencode-codex run` replied "ok" on `codex/gpt-6.1-sol`, both from an empty folder and from inside this repo. Your normal `opencode` command and its global setup are unchanged.

To use it, run `opencode-codex` wherever you'd run `opencode`:

```bash
opencode-codex
```

```bash
opencode-codex run "your prompt"
```

**What the lean profile does**
- **What filled the prompt:** about 320 KB of the original 334 KB was the `<available_skills>` list, built from every skill installed on your machine. Another ~6 KB was tool listings from your MCP servers.
- **Separate home folder:** opencode runs with its home at `~/.local/share/opencode-codex-profile/home`. That profile's only config is the openai-proxy plugin and the default model `codex/gpt-6.1-sol`. This was the only thing that kept the skills out; the config-dir and config-home switches didn't.
- **Project config ignored:** without this, opening it in this repo picked a free opencode model (`seaglass-alpha-free`) instead of the proxy, because the repo's `opencode.json` loads a second copy of the plugin. Skipping project config also stops a project adding its own MCP servers or skills.
- **Its own server:** it always starts a private opencode server instead of attaching to your global background service, which still has the full setup.

**Limits**
- **Separate history:** sessions and opencode settings in this profile are kept apart from your normal ones.
- **No skills, MCP servers or project agents:** they're left out on purpose. The codex provider is text-only, so the plugin removes tools on this route anyway.
- **TUI not tested:** I only tested `opencode-codex run`. The interactive opencode-codex session (no arguments) uses the same flags but I couldn't drive it from here.
- **Listing commands:** `opencode-codex models` and `opencode-codex plugin list` show nothing, because they look for a profile background server that isn't running. Model choice inside a session isn't affected.

## Root Cause

No explicit root-cause section was captured; preserve this as a session record, not an inferred diagnosis.

## Corrective Actions

Review and promote only reusable findings.

## Session Metadata

- Harness: claude-code
- Session: c459fdd0-a434-40e1-9c58-911768f70941
- Captured: 2026-11-29T12:53:06.893434Z
- Project: /Users/gqadonis/Projects/prometheus/openai-proxy

## Changed Paths

- .claude/settings.local.json
- .prometheus/events.jsonl
- .agents/skills/source-command-opsx-apply/
- .agents/skills/source-command-opsx-archive/
- .agents/skills/source-command-opsx-bulk-archive/
- .agents/skills/source-command-opsx-continue/
- .agents/skills/source-command-opsx-explore/
- .agents/skills/source-command-opsx-ff/
- .agents/skills/source-command-opsx-new/
- .agents/skills/source-command-opsx-onboard/
- .agents/skills/source-command-opsx-sync/
- .agents/skills/source-command-opsx-verify/
- .agents/workflows/
- .cursor/
