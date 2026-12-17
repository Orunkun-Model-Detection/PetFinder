# Development guide

## Requirements

- Stable Rust 1.99 or newer with `rustfmt`, `clippy` and the `wasm32-unknown-unknown` target.
- Trunk 0.22.1 for frontend assets.
- Node.js 22 or newer for browser adapter contract tests.
- Python 3.12 or newer for documentation and notebook checks.
- PostgreSQL 16, or Docker Compose for a local development database.

The toolchain file selects stable Rust. Commit `Cargo.lock` and use `--locked` for repeatable dependency resolution.

## Start the API

```sh
cargo run -p petfinder-api --locked
```

The API reads process environment variables; copying `.env.example` alone does not export them. Without `DATABASE_URL`, liveness and foundation status work, but readiness correctly returns HTTP 503.

| Endpoint | Meaning |
|---|---|
| `GET /healthz` | Process liveness |
| `GET /readyz` | Database connection and foundation migration are available |
| `GET /api/v1/foundation` | Version, database configuration and truthful model/payment status |
| `GET /metrics` | Prometheus-compatible health counter and model-loaded gauge |

## Use PostgreSQL

```sh
docker compose up -d db
export DATABASE_URL=postgres://petfinder:petfinder_local@127.0.0.1:5432/petfinder
cargo run -p petfinder-api --locked
```

The API applies embedded SQLx migrations on startup. The database is currently a foundation metadata store; campaign and payment tables will follow product design. Compose credentials are local development defaults.

To run API and database together, use `docker compose up --build`. The frontend remains a separate development process.

## Start the frontend

```sh
cargo install trunk --version 0.22.1 --locked
cd apps/web
trunk serve --locked
```

Open `http://127.0.0.1:3000` and select **Check API connection**. Trunk proxies `/api/` to port 8080. This page validates the technology connection; it is not a fundraising product.

Build browser assets with `trunk build --locked` from `apps/web`. A compiler-only check is `cargo build -p petfinder-web --target wasm32-unknown-unknown --locked`.

## Run checks

```sh
sh scripts/check.sh
cargo build -p petfinder-api --locked
python3 scripts/smoke_api.py
```

Against a dedicated test database:

```sh
export DATABASE_URL=postgres://petfinder:petfinder_local@127.0.0.1:5432/petfinder_test
cargo test -p petfinder-api --test postgres --locked -- --ignored
python3 scripts/smoke_api.py --database
```

Create that test database first. Do not point integration tests at a production database.

Run the native benchmark with `cargo bench -p petfinder-core --bench funding --locked`. It measures accounting arithmetic, not model latency. Browser inference benchmarks need an actual model and reference devices.

## Research and inference

Execute the synthetic accounting notebook with `python3 scripts/check_notebook.py`. The browser loader tests use a fake runtime; see the [model artifact guide](../models/README.md). Polars ingestion, a trained model and a pinned ONNX Runtime Web bundle are still pending.

## Validation status

See the [foundation record](foundation.md) for checks actually executed and concrete environment limitations. Docker, socket-bound services and full browser execution must be verified in an environment that supports them.
