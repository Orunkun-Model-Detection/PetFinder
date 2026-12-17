# Selected technical stack

Team decision dated **December 17, 2026**: prioritize Rust, local inference, and low operating costs. The Rust foundation now exists. Product-specific data, modeling and payment integrations remain open.

## Technologies

| Layer | Technology | Planned responsibility |
|---|---|---|
| Frontend | Leptos + WebAssembly | Browser interface and interactions |
| Backend | Actix Web | API and business operations |
| Artificial intelligence | Burn | Models and computation in Rust |
| Data analysis | Polars | Data preparation and analysis |
| Model exchange and import | ONNX | Exchange artifact; import into Burn through `burn-onnx` |
| Browser inference | ONNX Runtime Web | Local execution of the ONNX model |
| Acceleration | WebGPU | GPU on a compatible device |
| Database | PostgreSQL | Campaign and contribution persistence |
| Data access | SQLx | Queries and migrations |
| Payments | Stripe, subject to eligibility | Payment flow and contribution confirmation |
| Observability | Tracing + Prometheus | Traces and operational measurements |
| Benchmarking | Criterion | Measurements of native Rust components |
| Containerization | Docker | Reproducible deployment |
| CI/CD | GitHub Actions | Checks, builds, and delivery |
| Scientific validation | Kaggle Notebook + Python | Reference results and reproducibility |

The model, data, and revenue mechanism will depend on the selected business problem. Stripe remains conditional on the eligibility of the entity and beneficiaries and the chosen flow; see [official availability](https://stripe.com/global). The prototype may retain a clearly identified simulated flow.

## Implementation boundary

The workspace contains Actix, Leptos, SQLx and Burn dependencies. The API exposes tracing and Prometheus-compatible text; no Prometheus server is required to run it. Criterion has a native accounting benchmark.

Polars is selected but not added to the build before dataset selection. The browser loader accepts an injected ONNX Runtime Web module; a runtime bundle and trained artifact are not included. Stripe is not integrated. See [validation status](foundation.md) for checks actually executed.

## Engineering goals

These figures are **unmeasured targets**, not achieved performance.

| Metric | Target | Planned validation |
|---|---|---|
| Client-side inference | 100% whenever possible | Measure the local share and excluded devices or scenarios |
| Inference latency | Less than 100 ms | Target warm p95 on reference devices; measure loading and preprocessing separately |
| Server inference cost | Close to zero | Measure billed computation and account for model distribution |
| Initial monthly hosting | Less than USD 10 | Estimate, then check invoices: API, PostgreSQL, storage, traffic, and observability |
| Scientific reproducibility | Complete | Reproduce with identified versions, data, seeds, and artifacts |
| Source code | Open source | Foundation licensed under MIT; detailed competition obligations still require review |

Payment fees are tracked separately from hosting and deducted from [net funds](objectives.md). Document load, prices, and assumptions; no specific hosting provider has been selected.

## Workspace structure

The following structure is present. Research notebooks are grouped under `research/`. The [development guide](development.md) describes executable entry points.

```text
PetFinder/
├── apps/
│   ├── web/                  # Leptos / WASM
│   └── api/                  # Actix Web
├── crates/
│   ├── core/                 # Business types and rules
│   ├── ml/                   # Burn models
│   ├── inference/            # Inference contracts and integration
│   └── analytics/            # Polars analysis
├── research/
│   └── kaggle.ipynb          # Scientific validation
├── models/                   # Manifests and artifact references
├── tests/
├── benchmarks/
├── docs/
├── Cargo.toml
├── Dockerfile
└── README.md
```

Cargo package names are prefixed, for example `petfinder-core`. Large model weights belong in external versioned artifacts, not Git.

## Deferred complexity

Kubernetes, Redis, Kafka, microservices, paid LLMs, permanent GPU infrastructure, and vector databases are excluded from the initial scope. A measured need may justify reconsideration.
