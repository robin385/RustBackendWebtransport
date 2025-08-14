# Repository Guidelines

## Project Structure & Module Organization
- `src/main.rs`: Actix Web HTTP server with `/health`.
- `src/lib.rs`: Feature-gated module wiring.
- `src/wt.rs`: WebTransport server (feature `webtransport`).
- `src/bin/wt_client.rs`: Minimal WebTransport echo client.
- `scripts/`: Cert generation/setup scripts (`*.sh`, `*.ps1`).
- `certs/`: Dev certificates (`dev/`, `mkcert/`).
- `Cargo.toml`: Dependencies, features; Rust 2021 edition.

## Build, Test, and Development Commands
- Build: `cargo build` (debug), `cargo build --release` (optimized).
- Run HTTP: `cargo run` (use `HTTP_ADDR=127.0.0.1:8080`).
- Run WebTransport: 
```ps1 
$env:WT_CERT="C:\Users\robin.sculac\Documents\Ai_Generation\RustBackendWebtransport\certs\mkcert\dev.pem"; $env:WT_KEY="C:\Users\robin.sculac\Documents\Ai_Generation\RustBackendWebtransport\certs\mkcert\dev-key.pem"; $env:WT_ADDR="127.0.0.1:4433"; cargo run --bin rustbackendwebtransport --features webtransport
```
- 
- Client: 
```ps1
$env:WT_URL = "https://127.0.0.1:4433"; cargo run --bin wt_client --features webtransport
```
- Test: `cargo test` (unit + integration tests).
- Lint/Format: `cargo fmt --all && cargo clippy -- -D warnings`.

## Coding Style & Naming Conventions
- Rustfmt: enforce default style; format before commit.
- Clippy: fix or justify lints; deny warnings in CI.
- Naming: modules/files `snake_case`, types/traits `CamelCase`, functions `snake_case`, constants `SCREAMING_SNAKE_CASE`.
- Imports/logging: group std, external, local; use `tracing` for logs.

## Testing Guidelines
- Unit tests inline via `#[cfg(test)] mod tests { ... }` in modules.
- Integration tests under `tests/` with `_test.rs` suffix.
- Cover critical paths: server boot, `/health`, WT handshake/echo.
- Deterministic tests; avoid network unless using local loopback.

## Commit & Pull Request Guidelines
- Commits: prefer Conventional Commits (`feat:`, `fix:`, `chore:`, `refactor:`, `docs:`). Imperative, short subject; detailed body when needed.
- PRs: clear description, linked issues, run/verify steps, relevant logs/output. Keep PRs small and focused.
- CI hygiene: build, test, fmt, and clippy must pass.

## Security & Configuration Tips
- WebTransport requires TLS and UDP. Use `scripts/gen-dev-cert.*` or trusted `mkcert` for local dev.
- Browsers reject self-signed certs; for browser tests, use a trusted local CA.
- On Windows, allow UDP on chosen port if timeouts occur.
