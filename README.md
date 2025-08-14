# RustBackendWebtransport

Fast Rust backend scaffold using Actix Web, plus a WebTransport server and test client.

## Why Actix Web

Actix Web is one of the fastest production-grade Rust web frameworks in independent benchmarks, providing excellent throughput and low latency.

## Layout

- `src/main.rs`: Actix Web HTTP server with `/health` route.
- `src/lib.rs`: Feature-gated module wiring.
- `src/wt.rs`: WebTransport server (feature `webtransport`).
- `src/bin/wt_client.rs`: Minimal Rust client to verify echo over WebTransport.
- `Cargo.toml`: Dependencies and optional feature.

## Run HTTP server

- Default bind address is `0.0.0.0:8080`.
- Override with `HTTP_ADDR=127.0.0.1:8080`.

PowerShell (Windows):

```
# from the RustBackendWebtransport directory
cargo run
# or with a custom address
$env:HTTP_ADDR = "127.0.0.1:3000"; cargo run
```

Then hit `GET /health` to check liveness.

## WebTransport (server)

WebTransport (HTTP/3 over QUIC) requires TLS and HTTP/3-capable stack. This project uses the `wtransport` crate when feature `webtransport` is enabled.

- Enable with: `--features webtransport`
- Configure via env vars:
  - `WT_CERT`: path to certificate (PEM)
  - `WT_KEY`: path to private key (PEM)
  - `WT_ADDR`: bind address (default `0.0.0.0:4433`)

PowerShell (Windows):

```
# Recommended: bind IPv4 explicitly
$env:WT_CERT = ".\certs\dev\cert.pem"
$env:WT_KEY  = ".\certs\dev\key.pem"
$env:WT_ADDR = "127.0.0.1:4433"
cargo run --features webtransport
```

Note: Browsers require valid certificates for WebTransport. For local dev, use a domain with a real cert or a trusted dev CA; self-signed certs are typically rejected by browsers.

## Next steps

- Add observability (metrics, structured logs) and graceful shutdown.
- Add routes, middleware, and error handling as needed.

## Dev certificates

You can generate self-signed dev certs with OpenSSL (for non-browser testing):

- macOS/Linux: `bash scripts/gen-dev-cert.sh`
- Windows PowerShell: `powershell -ExecutionPolicy Bypass -File scripts/gen-dev-cert.ps1`

Files will be created under `certs/dev/cert.pem` and `certs/dev/key.pem`.

PowerShell (Windows) server run:

```
$env:WT_CERT = ".\certs\dev\cert.pem"
$env:WT_KEY  = ".\certs\dev\key.pem"
$env:WT_ADDR = "127.0.0.1:4433"
cargo run --features webtransport
```

Important: Most browsers will not accept self-signed certs for WebTransport. Use these only with non-browser clients or a trusted local CA setup (e.g., mkcert) if you intend to test in a browser.
## Test with the Rust client

Build and run the included client binary to verify the echo flow:

PowerShell (Windows):

```
# Terminal 1: run the server (IPv4)
$env:WT_CERT = ".\certs\dev\cert.pem"; $env:WT_KEY = ".\certs\dev\key.pem"; $env:WT_ADDR = "127.0.0.1:4433"; cargo run --features webtransport

# Terminal 2: run the client (use IPv4 URL)
$env:WT_URL = "https://127.0.0.1:4433"; cargo run --bin wt_client --features webtransport
```

Expected output includes "Received echo: hello from wt_client".

### Windows firewall (UDP)

WebTransport/QUIC uses UDP. If you encounter timeouts, allow UDP on the chosen port:

```
# Run in an elevated (Administrator) PowerShell
New-NetFirewallRule -DisplayName "WebTransport UDP 4433 In"  -Direction Inbound  -Protocol UDP -LocalPort 4433 -Action Allow
New-NetFirewallRule -DisplayName "WebTransport UDP 4433 Out" -Direction Outbound -Protocol UDP -LocalPort 4433 -Action Allow
```

### Certificate trust on Windows

The client uses the OS trust store. Self-signed OpenSSL certs are not trusted by default and may cause connection timeouts. Either:
- Use a trusted dev CA like `mkcert` and generate a cert for `127.0.0.1`/`localhost`, or
- Import your dev certificate into Windows Trusted Root store (for development only).
```ps1
$env:WT_URL = "https://127.0.0.1:4433"; cargo run --bin wt_client --features webtransport
```
```ps1
$env:WT_CERT="C:\Users\robin.sculac\Documents\Ai_Generation\RustBackendWebtransport\certs\mkcert\dev.pem"; $env:WT_KEY="C:\Users\robin.sculac\Documents\Ai_Generation\RustBackendWebtransport\certs\mkcert\dev-key.pem"; $env:WT_ADDR="127.0.0.1:4433"; cargo run --bin rustbackendwebtransport --features webtransport
```
