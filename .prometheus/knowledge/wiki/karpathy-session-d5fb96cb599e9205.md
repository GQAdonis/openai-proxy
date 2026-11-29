---
type: SessionRecord
id: karpathy-session-d5fb96cb599e9205
title: Karpathy session d5fb96cb599e
tags:
- karpathy
- session-learning
sources:
- resource: session:c459fdd0-a434-40e1-9c58-911768f70941
generated:
  by: pk/1.11.0
  at: 2026-11-29T12:48:20.260309+00:00
created_at: 2026-11-29T12:48:20.260309+00:00
updated_at: 2026-11-29T12:48:20.260309+00:00
revision: 0
---

## Delta

The new release is running and every installed tool now uses the openai-proxy MCP server. The opencode plugin is installed and loads, but real chat turns through it fail because your opencode prompt is too large for the proxy.

**Release build and service**
- `cargo build --release --locked` succeeded. The 15 MB binary, with the console embedded, is at `~/.local/bin/openai-proxy` (sha256 `5bf09a74…`).
- The launch agent `tools.know-me.openai-proxy` was restarted on port 8181. A direct chat to `gpt-6.1-sol` replied "ok", the console loads at `/ui/`, and the Codex driver reports ready.
- I added four settings to the launch agent. The new release needs them to run Codex for the console and the opencode plugin:
  - where the SDK workers are (`~/.local/lib/openai-proxy/workers`);
  - which Bun runs them;
  - the Codex CLI 0.169.0 that comes with them;
  - a workspace folder, `~/proxy-workspace`. The console wouldn't start under launchd without it.
- The repo's deploy script couldn't be used. It expects a different launch agent setup from another machine, so I did the cutover by hand.
- I backed up the old binary, plist and every client config I touched in `~/Library/Application Support/OpenAI Proxy/rollbacks/20261129T124317Z-manual/`.

**MCP server in each tool**
- **Claude Code, Codex and Zed:** set up with the proxy's own setup command. Undo receipts are saved in the backup folder. Claude Code shows it connected; Codex and Zed have the entry written, but I didn't run a connection check there.
- **Claude Desktop:** added by editing its config file. Restart the app to pick it up.
- **opencode:** added with `opencode mcp add`, and it shows connected.
- VS Code, Cursor, Windsurf, Gemini and Goose aren't installed, so I skipped them.

**opencode plugin**
- I built it and installed it to `~/.local/share/openai-proxy/plugin`, then added it to opencode's global plugin list. The opencode background service now has the token file and was restarted.
- The plugin loads and opencode lists 10 `codex/…` models.
- **Real turns still fail** with `unsupported_or_invalid_input`. I captured the actual request: your global opencode config builds a 334 KB system prompt, even for a minimal agent, and the proxy rejects anything over 64 KiB. Short calls like title generation go through.

**Things that differ from a clean install**
- **Worker dependencies:** I installed them with npm instead of Bun's frozen install. Your Bun is 1.3.14 and can't read the newer lockfile, and npm's install-script policy blocked a separate Bun 1.4.4. The pinned SDK versions match exactly, but about 50 indirect packages got newer patch versions than the lockfile lists.
- **`gpt-5.4-mini`:** your account now rejects it upstream. The model list still includes it.
- **opencode MCP errors:** `liter-llm` and `surreal-memory` were already failing before any of this.

Nothing is committed. To get opencode turns working, should I set up a lean opencode profile for this provider, or raise the proxy's 64 KiB cap?

## Root Cause

No explicit root-cause section was captured; preserve this as a session record, not an inferred diagnosis.

## Corrective Actions

Review and promote only reusable findings.

## Session Metadata

- Harness: claude-code
- Session: c459fdd0-a434-40e1-9c58-911768f70941
- Captured: 2026-11-29T12:48:19.701207Z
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
