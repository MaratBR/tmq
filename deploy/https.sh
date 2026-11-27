#!/bin/sh
# Start tmq from a dist folder behind Caddy on https://localhost:8443.
# Needs caddy on PATH. Stops both on Ctrl-C.
cd "$(dirname "$0")" || exit 1
command -v caddy >/dev/null || { echo "caddy not found: install it (e.g. dnf install caddy)." >&2; exit 1; }
LEPTOS_SITE_ADDR=127.0.0.1:4040 ./run.sh &
tmq=$!
trap 'kill "$tmq" 2>/dev/null' EXIT INT TERM
caddy run --config Caddyfile --adapter caddyfile
