# Agent Instructions

Before starting any task:

1. Search for relevant skills and use them when they apply.
2. Read and follow `README.md`.
3. Read and follow `GDD.md`.
4. Read and follow `docs/superpowers/project-learning.md` if it exists.
5. Look for any other relevant project documents before making changes.

Working rules:

- Treat `GDD.md` as the gameplay and product source of truth for prototype decisions.
- If instructions conflict, prefer explicit user instructions, then this file, then the rest of the repo docs.
- Keep changes aligned with the current prototype scope unless the user asks to expand it.
- Use the `self-improvement` skill after resolving an issue, regression, or root cause when the work reveals durable guidance future agents should inherit.
- Use the `self-improvement` skill when the user changes product, gameplay, technical, or scope direction in a way that invalidates current assumptions.
- Record most durable lessons in `docs/superpowers/project-learning.md`; update `AGENTS.md` only for short, stable rules that should govern most future tasks.
- When direction changes invalidate an existing spec or plan, update or clearly mark the affected `docs/superpowers/` assumptions before continuing.
