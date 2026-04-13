---
name: self-improvement
description: Use when an issue, regression, root cause, repeated friction, or product or technical direction change reveals durable guidance that future agents should inherit in this repo.
---

# Self Improvement

## Overview
Turn durable lessons into repo guidance. Prefer `docs/superpowers/project-learning.md` for most learnings and reserve `AGENTS.md` for short, stable rules that should govern future tasks broadly.

## When to Use
Use this skill when:
- an issue, bug, regression, or root cause has been resolved
- the user changes gameplay, product, technical, or scope direction
- repeated friction exposes missing repo guidance
- a spec or plan assumption is now invalid and future agents need to know

Do not use this skill for:
- typo fixes or trivial edits with no durable lesson
- transient debugging observations
- autobiographical notes about how a task was completed

## Workflow
1. Classify the trigger as `issue-resolution`, `direction-change`, or `recurring-friction`.
2. Decide whether the lesson is durable:
   - durable means it should change future agent behavior in this repo
   - non-durable means it only mattered for the just-finished task
3. If the lesson is not durable, stop without changing repo guidance.
4. If durable, update `docs/superpowers/project-learning.md`:
   - keep `Active Rules` limited to current durable guidance
   - append a structured `Learning Log` entry
   - mark superseded entries when a newer rule replaces them
5. Promote only short, cross-task rules into `AGENTS.md`.
6. If direction changed, reconcile affected files under `docs/superpowers/` by updating or clearly marking stale assumptions before continuing.
7. Verify the new guidance does not conflict with explicit user instructions, `GDD.md`, or existing stable repo rules.

## Promotion Rules
- Default destination: `docs/superpowers/project-learning.md`
- Promote to `AGENTS.md` only when the rule is stable, recurring, and should apply to most future tasks
- Update specs and plans only when the new learning changes current implementation truth
- Keep rationale and historical detail out of `AGENTS.md`

## Learning Log Format
Each new entry in `docs/superpowers/project-learning.md` must include:
- `Date`
- `Trigger`
- `Context`
- `Previous assumption`
- `New rule / learning`
- `Required doc or process updates`
- `Status`

Use `Status: active` for current learnings and `Status: superseded` when replaced later.

## Guardrails
- Never let this skill overrule explicit user instructions.
- Never let this skill overrule `GDD.md` on gameplay or product truth.
- Do not broaden scope unless the user asks for broader improvements.
- Do not create repo noise for one-off fixes.
- Keep `AGENTS.md` concise.

## Verification
Before finishing, check the guidance against these scenarios:
- bug fix with a durable lesson: learning doc changes, `AGENTS.md` changes only if broadly stable
- direction change: learning doc changes and affected spec or plan assumptions are reconciled
- trivial task: no repo-learning update
- repeated clarification: learning doc captures the rule so future agents stop rediscovering it
- conflict with `GDD.md`: `GDD.md` wins and the learning is not promoted as a governing rule
