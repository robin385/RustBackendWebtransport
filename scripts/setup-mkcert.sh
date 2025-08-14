#!/usr/bin/env bash
set -euo pipefail

# Hosts can be overridden with HOSTS env (comma-separated), default: 127.0.0.1,localhost
HOSTS=${HOSTS:-127.0.0.1,localhost}
ROOT_DIR="$(cd "$(dirname "$0")"/.. && pwd)"
OUT_DIR=${OUT_DIR:-"$ROOT_DIR/certs/mkcert"}
mkdir -p "$OUT_DIR"

if ! command -v mkcert >/dev/null 2>&1; then
  echo "mkcert not found. Install it (e.g., 'brew install mkcert nss' or see https://github.com/FiloSottile/mkcert)" >&2
  exit 1
fi

echo "Installing mkcert local CA (if not already installed)..."
mkcert -install >/dev/null

IFS=',' read -r -a hosts <<< "$HOSTS"
CERT="$OUT_DIR/dev.pem"
KEY="$OUT_DIR/dev-key.pem"

echo "Generating certificate for: ${hosts[*]}"
mkcert -key-file "$KEY" -cert-file "$CERT" "${hosts[@]}" >/dev/null

echo "Wrote cert: $CERT"
echo "Wrote key : $KEY"
echo
echo "To run the WebTransport server with these certs:"
echo "WT_CERT=\"$CERT\" WT_KEY=\"$KEY\" WT_ADDR=127.0.0.1:4433 cargo run --features webtransport"

