# Project Learning

This document is the repo's durable learning layer. Capture lessons here when issue resolution, direction changes, or repeated friction reveal guidance that future agents should inherit.

Use this file to:
- keep current durable rules visible without bloating `AGENTS.md`
- record why a rule changed and what docs need reconciliation
- supersede older learnings without losing history

## Active Rules
- Durable lessons belong here first. Promote a rule into `AGENTS.md` only when it is short, stable, and should govern most future tasks.
- When user direction changes invalidate current assumptions, reconcile or clearly mark stale guidance in `docs/superpowers/` before continuing implementation.
- For worktree automation, use each tool's native config surface: `conductor.json` for Conductor, `.cursor/environment.json` for Cursor background agents, and Claude Code's built-in worktree settings plus `.worktreeinclude`. Do not use Claude Code `WorktreeCreate` as a post-create setup hook unless you intentionally want to replace its default git worktree flow.
- In the simulation, derive zone scoring/ownership from authoritative per-cell state instead of accumulating counts from dirty-chunk scans, and whenever any system mutates `state.snow.depth` it must also mark the affected `dirtyChunkIds` so snapshot deltas stay in sync.

## Learning Log

### 2026-04-12 - Self-improvement system bootstrap
- Date: 2026-04-12
- Trigger: recurring-friction
- Context: The project needed a repo-local way to get better after solved issues and direction changes without turning `AGENTS.md` into a dumping ground.
- Previous assumption: Durable lessons would be carried informally in session context or rediscovered by later agents.
- New rule / learning: Store durable repo lessons in this document first, promote only broad stable rules into `AGENTS.md`, and reconcile stale specs or plans when direction changes invalidate them.
- Required doc or process updates: Add the `self-improvement` skill, require reading this file during startup, and mirror the startup checklist in `CLAUDE.md`.
- Status: active

### 2026-04-13 - Worktree setup config correction
- Date: 2026-04-13
- Trigger: issue-resolution
- Context: A prior setup pass wired worktree automation to `.vscode/tasks.json` and a Claude Code `WorktreeCreate` hook, which misrepresented how Cursor, Conductor, and Claude Code actually expect shared worktree setup to be configured.
- Previous assumption: A Claude Code `WorktreeCreate` hook could be used like a post-create setup hook, and a VS Code `folderOpen` task was an acceptable shared Cursor worktree setup mechanism.
- New rule / learning: Use `conductor.json` for Conductor workspace setup, `.cursor/environment.json` for Cursor background-agent environment setup, and Claude Code's native worktree flow with `.claude/settings.json` worktree settings plus `.worktreeinclude`. Only use Claude Code `WorktreeCreate` when intentionally replacing its default git worktree creation behavior.
- Required doc or process updates: Remove the broken Claude hook, stop using local `folderOpen` automation as the shared Cursor setup path, add `conductor.json`, add `.cursor/environment.json`, add `.worktreeinclude`, and update README plus setup summaries to match.
- Status: active

### 2026-04-13 - Authoritative snow state and dirty-chunk invariant
- Date: 2026-04-13
- Trigger: issue-resolution
- Context: PR review surfaced three linked simulation bugs: zone contributions were being over-counted from repeated dirty-chunk rescans, heated zones could melt snow without sending chunk deltas, and fresh-snow timers overflowed after long-running matches.
- Previous assumption: Dirty chunks were safe to use as the source of truth for zone contribution accumulation, and snow mutations outside the main snow step would still be reflected correctly in client snapshots.
- New rule / learning: Treat per-cell snow and ownership arrays as the authoritative simulation state. Recompute zone contribution/dominance from that authoritative state, and whenever any system changes `state.snow.depth` it must also mark the impacted `dirtyChunkIds` because snapshot deltas only serialize dirty chunks.
- Required doc or process updates: Add regression coverage for repeated dirty-chunk rescans, heated-zone melts, and long-running fresh-snow timer behavior; keep future snow-system changes aligned with the delta-snapshot contract.
- Status: active
