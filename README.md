# FAT Rust Code System Proxy

> Built with assistance from [Claude Code](https://claude.com/claude-code) and [OpenAI Codex](https://openai.com/index/openai-codex/)

## Overview
This Tokio/Poem service proxies the 10 public Norwegian FAT code systems with per-system caches. Each cache is filled on first request by paging through the upstream FAT API, then served through OpenAPI-documented REST endpoints (plus Swagger/RapiDoc/ReDoc UIs).

## Requirements
- Rust nightly toolchain (the crate targets `edition = "2024"`).
- Cargo with network access to download crates.
- Access to the upstream FAT API (defaults to `https://fat.kote.helsedirektoratet.no/api/code-systems`).

## Configuration
All configuration is read from environment variables when the process starts:

| Variable | Default | Description |
| --- | --- | --- |
| `HOST` | `0.0.0.0` | Bind address for the Poem HTTP server. |
| `PORT` | `3000` | Port that exposes the REST and OpenAPI endpoints. |
| `FAT_API_BASE_URL` | `https://fat.kote.helsedirektoratet.no/api/code-systems` | Base URL for upstream code system datasets. |
| `RUST_LOG` | `info` | Tracing filter (e.g. `RUST_LOG=debug,poem=info`). |

## Running Locally
```bash
rustup toolchain install nightly
cargo +nightly run
```

The server logs the bound address plus the URLs for Swagger (`/swagger`), RapiDoc (`/rapidoc`), ReDoc (`/redoc`), and the raw spec (`/spec`). The API surface is data-driven:

- `GET /api/{code_system}?page_size=100&page_number=1` – serves any of the ten datasets (`icd10`, `icpc2`, `nkpk`, etc.) with lazy cache warmup. Page sizes cap at 5,000 by default; pass `allow_large_page_size=true` to unlock the higher internal ceiling (20,000) for trusted tooling.
- Pass `include_inactive=true` to include inactive codes (defaults to `false`, returning active entries only and adjusting pagination counts accordingly).
- For ICPC-2, pass `include_icpc2b=true` to include enriched “ICPC2b” codes; by default only non-enriched (`isEnrichedCode == false`) entries are returned.
- `POST /api/{code_system}/refresh` – forces a background reload for the selected dataset.

## Docker
```bash
docker build -t fat-rust .
docker run --rm -p 3000:3000 -e FAT_API_BASE_URL=... fat-rust
```
`docker-compose.yml` exposes the same port and env variables if you prefer compose.

## Development Workflow
```bash
cargo fmt         # formatting
cargo clippy -- -D warnings
cargo test

# Performance tooling
cargo run --bin perf_test -- --help
cargo run --bin load_test -- --help
# Example: cargo run --bin load_test -- --docker-monitor --duration 120
# With smaller page sizes: cargo run --bin load_test -- --max-page-size 5000
```

The perf/load helpers are thin wrappers around the Python scripts (`perf_test.py`, `load_test.py`) and require `python3` plus the script-specific dependencies (`requests`, `httpx`, optional `psutil`).

Tracing is already wired up via `tracing`/`tracing-subscriber`; set `RUST_LOG` when debugging cache behavior.
