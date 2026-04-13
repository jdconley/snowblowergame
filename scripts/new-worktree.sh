#!/usr/bin/env bash
# Create a new git worktree and set it up for development.
#
# Usage:
#   ./scripts/new-worktree.sh <branch-name> [base-branch]
#
# Examples:
#   ./scripts/new-worktree.sh feat/movement          # branches from main
#   ./scripts/new-worktree.sh fix/snow-depth HEAD     # branches from current commit
#
# For Conductor workspaces:
#   Conductor creates worktrees automatically via `git worktree add`.
#   After Conductor creates the worktree, run setup-worktree.sh in it.
#
# For Cursor:
#   Run this from the main repo to create a worktree, then open
#   the worktree directory in Cursor.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

BRANCH="${1:?Usage: new-worktree.sh <branch-name> [base-branch]}"
BASE="${2:-main}"

# Determine worktree directory — sibling of current repo
REPO_NAME="$(basename "$REPO_ROOT")"
PARENT_DIR="$(dirname "$REPO_ROOT")"
WORKTREE_DIR="$PARENT_DIR/$BRANCH"

echo "==> Creating worktree for branch '$BRANCH' from '$BASE'"
echo "    Location: $WORKTREE_DIR"

cd "$REPO_ROOT"

# Create worktree
if git worktree list | grep -q "$WORKTREE_DIR"; then
  echo "Worktree already exists at $WORKTREE_DIR"
else
  git worktree add -b "$BRANCH" "$WORKTREE_DIR" "$BASE"
fi

# Run setup
"$SCRIPT_DIR/setup-worktree.sh" "$WORKTREE_DIR"

echo ""
echo "==> Worktree ready at: $WORKTREE_DIR"
echo ""
echo "Open in Cursor:  cursor $WORKTREE_DIR"
echo "Open in VS Code: code $WORKTREE_DIR"
