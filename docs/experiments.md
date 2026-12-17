# Data and experiments

No model or fundraising experiment has been run yet. The starter notebook checks synthetic accounting examples; Rust, loader and API contract tests validate engineering behavior only. No model score or financial gain is claimed.

## Dataset record

For every proposed source, record:

- URL, version, access date, and terms of use;
- unit of observation, columns, size, and missing values;
- measured target and its relationship to the fundraising journey;
- duplicates, bias, and information that could reveal the target;
- training, validation, and test split;
- whether the data is public, private, or synthetic.

Competition permissions still need confirmation in the [competition brief](competition.md). Do not publish data without established redistribution rights.

## Evaluation protocol

Define the metric after choosing the problem. Use a simple baseline and keep the same split for comparisons. If several observations concern the same animal or campaign, prevent them from appearing in different splits.

Report quality, errors, latency, and resource use. Distinguish observed results from simulations and fundraising assumptions.

Each notebook must identify its dependencies, sources, configuration, random seed, and reproduction steps.

## Parity, benchmarks, and impact

Connect each experiment to [net funds and business metrics](objectives.md), then to the [engineering goals](stack.md). Report model improvements separately from any revenue improvements.

Compare fixed inputs across the Burn or Python reference, ONNX Runtime, and ONNX Runtime Web. Set numerical tolerances before comparison and verify preprocessing. Record model, opset, runtime, and dependency versions.

Criterion will measure native Rust components. For the browser, record the device, browser, WebGPU or WASM mode, repetition count, median, and p95. Separate downloading, initialization, preprocessing, and warm inference. The target of less than 100 ms applies to the p95 of warm inference on reference devices that remain to be defined.

Measure model size, memory, and the share of scenarios executed locally. A WASM fallback still counts as local inference, but its performance will be measured separately.

## Experiment log

| Date | Question | Data / version | Baseline | Method | Result | Cost / latency | Limitations |
|---|---|---|---|---|---|---|---|
| — | No model or fundraising experiment run | — | — | — | — | — | — |

## Operating costs

Estimate the monthly cost for 1,000 active users from hosting, storage, and the volume of inference or external API calls. State the currency, dated prices, quotas, actions per user, and estimation uncertainty.

Include PostgreSQL, observability, and model distribution traffic. Report the initial monthly budget, the cost at 1,000 users, and payment fees separately; include attributable expenses when calculating net funds.
