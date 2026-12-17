# Architecture

The system is intended to connect digital participation to [net shelter funding](objectives.md). The specific product interaction and model remain open.

## Implemented foundation

| Component | Current behavior |
|---|---|
| `apps/web` | Leptos/WASM status page; checks the API through the Trunk proxy |
| `apps/api` | Actix liveness, database readiness, foundation status and metrics |
| `crates/core` | Integer accounting with explicit overflow handling and signed losses |
| `crates/analytics` | Dataset-independent aggregation of net funds |
| `crates/inference` | ONNX manifest path, checksum metadata and tensor shape validation |
| `crates/ml` | Burn CPU tensor smoke test; no trained model |
| PostgreSQL / SQLx | Embedded foundation metadata migration; integration test requires a dedicated database |
| Browser adapter | Checksum verification and local WebGPU/WASM session selection with an injected runtime |

The browser adapter is not connected to a real model or bundled ONNX Runtime Web yet. Polars ingestion follows dataset selection. Payments are not implemented; status explicitly reports simulation.

## Intended product flow

```mermaid
flowchart LR
    User[User interaction] --> Web[Leptos / WASM]
    Web --> Local[ONNX Runtime Web / local inference]
    Web --> API[Actix Web]
    API --> DB[SQLx / PostgreSQL]
    API --> Payment[Payment provider or simulation]
    Data[Permitted data] --> Research[Polars / Burn / Python research]
    Research --> Model[Validated ONNX artifact]
    Model --> Local
```

The backend, rather than a model or browser prediction, will confirm payment state. Simulated and received funds must remain distinguishable.

## Model integration boundary

Record preprocessing, input/output names, dimensions, types, checksum and version. Compare reference, ONNX and browser outputs on fixed inputs before assessing performance.

[Burn's ONNX integration](https://burn.dev/books/burn/onnx-import.html) includes an experimental export path; test compatibility before choosing it. [ONNX Runtime Web](https://onnxruntime.ai/docs/get-started/with-javascript/web.html) provides the browser runtime. A small [Leptos JavaScript adapter](https://book.leptos.dev/web_sys.html) will connect it to Rust/WASM.

Tracing records API requests. The metrics endpoint exposes Prometheus text. Criterion covers native accounting arithmetic; browser model latency needs a separate workload.

See [development](development.md) for commands and [validation status](foundation.md) for observed results and blockers.
