#!/bin/bash
# Runs the game server locally on :8787 in the background until it answers. Stop it with: scripts/serve.sh stop
set -euo pipefail
cd "$(dirname "$0")/../crates/server"
PID=.wrangler/serve.pid LOG=.wrangler/serve.log
mkdir -p .wrangler public
if [ -f "$PID" ]; then kill "$(cat "$PID")" 2>/dev/null || true; rm -f "$PID"; fi
[ "${1:-}" = stop ] && exit 0
WRANGLER_SEND_METRICS=false nohup pnpm exec wrangler dev --port 8787 >"$LOG" 2>&1 &
echo $! >"$PID"
for _ in $(seq 40); do
  code=$(curl -s -m 2 -o /dev/null -w '%{http_code}' localhost:8787/healthz || true)
  [ "$code" = 200 ] && { echo "serving on http://localhost:8787"; exit 0; }
  [ "$code" = 000 ] || break
  sleep 0.5
done
echo "server failed to start (last answer $code)"; tail -20 "$LOG" | cut -c1-300; exit 1
