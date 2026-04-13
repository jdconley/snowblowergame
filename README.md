# Snowblower Game

A web-based multiplayer snow-clearing territory game. See [GDD.md](GDD.md) for gameplay design.

## Prerequisites

- **Node.js** >= 22 (`node -v`)
- **pnpm** >= 10 (`pnpm -v`)

### pnpm global virtual store (required for worktrees)

Configure pnpm to use a shared global virtual store so that git worktrees don't duplicate `node_modules`:

```sh
pnpm config set global-virtual-store-dir ~/.pnpm-global-virtual-store
```

## Setup

```sh
pnpm install
```

## Running locally

Start both the game server and web client:

```sh
# Terminal 1: game server (WebSocket + HTTP on :8787)
pnpm dev:worker

# Terminal 2: web client (Vite dev server on :4173, proxies /api to :8787)
pnpm dev:web
```

Then open http://127.0.0.1:4173 in your browser.

## Tests

```sh
pnpm test
```

## Type checking

```sh
pnpm typecheck
```

## Project structure

```
apps/
  web/        - React + Three.js game client (Vite)
  worker/     - Game server (Cloudflare Worker / local Node.js dev server)
packages/
  game-core/  - Shared game simulation (ECS-style stores, systems)
  protocol/   - Client/server message encoding
  maps/       - Map data
  config/     - Shared config
tests/
  e2e/        - End-to-end tests
```

## Working with git worktrees

This project uses pnpm's global virtual store so worktrees share the package store and install fast.

### Conductor

Conductor reads [`conductor.json`](conductor.json) and runs `./scripts/setup-worktree.sh` automatically for each new workspace.

### Cursor background agents

Cursor background agents read [`.cursor/environment.json`](.cursor/environment.json) and run `./scripts/setup-worktree.sh` as the environment install step.

### Claude Code

Claude Code already has native git worktree support:

```sh
claude --worktree feature-auth
```

That creates `.claude/worktrees/feature-auth` on branch `worktree-feature-auth`. This repo keeps Claude's default git worktree flow, uses [`.claude/settings.json`](.claude/settings.json) for `worktree.symlinkDirectories`, and uses [`.worktreeinclude`](.worktreeinclude) for gitignored files like `.env`.

Do not use a `WorktreeCreate` hook here as a post-create setup hook. In Claude Code, that hook replaces the built-in git worktree creation entirely.

After Claude creates the worktree, run:

```sh
cd .claude/worktrees/feature-auth
./scripts/setup-worktree.sh
```

### Cursor / VS Code local windows

Create a new worktree and open it:

```sh
./scripts/new-worktree.sh feat/my-feature
cursor ../feat/my-feature
```

If you use VS Code instead of Cursor, open the same directory with `code ../feat/my-feature`. A manual `Setup Worktree` task is available in [`.vscode/tasks.json`](.vscode/tasks.json), but local folder-open automation is intentionally not used for worktree setup.

### Manual worktree

```sh
git worktree add -b feat/my-feature ../feat/my-feature main
cd ../feat/my-feature
./scripts/setup-worktree.sh
```

## License

MIT - see [LICENSE.md](LICENSE.md)
