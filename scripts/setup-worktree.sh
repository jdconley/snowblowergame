#!/usr/bin/env bash
# Setup script for new git worktrees (Conductor, Claude Code, Cursor).
#
# Usage:
#   ./scripts/setup-worktree.sh [worktree-path]
#
# If no path is given, uses the current directory.
# This script is idempotent — safe to re-run.
#
# What it does:
#   1. Installs dependencies via pnpm (uses global virtual store — fast)
#   2. Verifies the build works
#
# Prerequisites:
#   - Node.js >= 22  (check with `node -v`)
#   - pnpm >= 10     (check with `pnpm -v`)
#   - Global virtual store configured:
#       pnpm config set global-virtual-store-dir ~/.pnpm-global-virtual-store

set -euo pipefail

WORKTREE_DIR="${1:-$(pwd)}"
cd "$WORKTREE_DIR"

echo "==> Setting up worktree at: $WORKTREE_DIR"

# Verify we're in the right repo
if [[ ! -f "package.json" ]] || ! grep -q '"snowblowergame"' package.json; then
  echo "ERROR: Not in the snowblowergame repo root. Aborting."
  exit 1
fi

# Install dependencies (global virtual store makes this fast for worktrees)
echo "==> Installing dependencies..."
pnpm install --frozen-lockfile 2>/dev/null || pnpm install

# Quick build check
echo "==> Type-checking..."
pnpm typecheck || echo "WARN: typecheck had errors (may be expected on new branches)"

echo ""
echo "==> Setup complete!"
echo ""
echo "To run locally:"
echo "  pnpm dev:worker   # Start game server on :8787"
echo "  pnpm dev:web      # Start web client on :4173 (proxies API to :8787)"
echo ""
echo "To run tests:"
echo "  pnpm test"
