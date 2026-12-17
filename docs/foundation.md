# Foundation validation

Review date: **December 17, 2026**. This is an engineering starter, not a validated fundraising product.

## Observed local checks

| Check | Result |
|---|---|
| Six-member workspace | Compiles with locked dependencies using the local Cargo cache |
| Rust formatting and Clippy | Pass, with warnings denied |
| Native tests | Seven passed; one PostgreSQL integration test requires a dedicated server |
| Leptos/WASM | Compiles for `wasm32-unknown-unknown`; wasm-bindgen generated browser bindings |
| Browser loader contracts | Four tests passed using a fake runtime |
| Starter notebook | Synthetic accounting examples executed successfully |
| PostgreSQL migration | PostgreSQL 16 executed the SQL in single-user mode and returned the project metadata |
| Docker Compose configuration | Parses successfully |
| English documentation | Local links, notebook syntax and obsolete project references checked |

Run the standard checks with `sh scripts/check.sh`. The local run uses `CARGO_NET_OFFLINE=true` because registry DNS is unavailable.

## Concrete local blockers

- PostgreSQL and API listener startup are denied socket creation by this execution environment. Networked SQLx readiness, HTTP smoke tests and full browser interaction are not locally verified.
- Docker daemon access is denied. The API image has not been built locally.
- Trunk's full metadata step needs an uncached `etcetera 0.8.0` dependency. Registry access is unavailable. WASM compilation and binding generation were checked separately.
- GitHub repository About descriptions could not be updated because the terminal cannot reach the GitHub API.

The [CI workflow](../.github/workflows/ci.yml) runs PostgreSQL, HTTP, browser-asset and container checks on a normal runner. Inspect the latest Actions results before treating those checks as verified.

## Remaining product work

Select the interaction, payer, revenue mechanism, permitted data and model. Add Polars ingestion and a real ONNX Runtime Web/model bundle, establish numerical parity, and measure impact and operating costs. No revenue, model quality, latency or hosting target is claimed as achieved.
