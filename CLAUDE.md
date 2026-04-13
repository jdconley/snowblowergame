# Claude Instructions

This repository's primary agent instructions live in `AGENTS.md`. Read and follow `AGENTS.md` before starting any task.

Required startup checklist:
1. Read `AGENTS.md`.
2. Read and follow `README.md`.
3. Read and follow `GDD.md`.
4. Read and follow `docs/superpowers/project-learning.md` if it exists.
5. Look for any other relevant project documents before making changes.

Working rules carried through from `AGENTS.md`:
- Treat `GDD.md` as the gameplay and product source of truth for prototype decisions.
- If instructions conflict, prefer explicit user instructions, then `CLAUDE.md`, then `AGENTS.md`, then the rest of the repo docs.
- Keep changes aligned with the current prototype scope unless the user asks to expand it.
- Use the `self-improvement` skill after issue resolution or direction changes when the work reveals durable guidance future agents should inherit.
- Keep most durable lessons in `docs/superpowers/project-learning.md`; reserve `AGENTS.md` for short, stable rules that broadly govern future tasks.
- When direction changes invalidate an existing spec or plan, update or clearly mark the affected `docs/superpowers/` assumptions before continuing.
