#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")"/.. && pwd)"
OUT_DIR="$ROOT_DIR/certs/dev"
mkdir -p "$OUT_DIR"

OPENSSL_CNF="$OUT_DIR/openssl.cnf"
cat > "$OPENSSL_CNF" <<'EOF'
[ req ]
default_bits       = 2048
prompt             = no
default_md         = sha256
req_extensions     = v3_req
distinguished_name = dn

[ dn ]
CN = localhost

[ v3_req ]
subjectAltName = @alt_names

[ alt_names ]
DNS.1 = localhost
IP.1  = 127.0.0.1
EOF

echo "Generating dev key and cert in $OUT_DIR"
openssl genrsa -out "$OUT_DIR/key.pem" 2048
openssl req -new -key "$OUT_DIR/key.pem" -out "$OUT_DIR/csr.pem" -config "$OPENSSL_CNF"
openssl x509 -req -in "$OUT_DIR/csr.pem" -signkey "$OUT_DIR/key.pem" -out "$OUT_DIR/cert.pem" -days 365 -extfile "$OPENSSL_CNF" -extensions v3_req
rm -f "$OUT_DIR/csr.pem"
echo "Wrote: $OUT_DIR/cert.pem and $OUT_DIR/key.pem"

