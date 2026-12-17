# Roadmap

Initial state: documentation and reserved notebook directories are prepared. The following steps remain to be completed. Competition dates are tracked in the [competition brief](competition.md).

The [project objectives](objectives.md) and [Rust stack](stack.md) have been adopted. No application component or benchmark has been delivered yet.

## 1. Choose the problem and data

- [ ] Confirm the official rules and record the requirements.
- [ ] Choose a target user, a digital interaction, and a revenue mechanism for the prototype.
- [ ] Describe who contributes, who receives the funds, and the value provided.
- [ ] Inventory the data, usage rights, and limitations.
- [ ] Define net funds, repeated contributions, and the baseline without personalization.

Acceptance criterion: a specific scenario, a usable dataset, and a defined evaluation protocol.

## 2. Evaluate an initial approach

- [ ] Explore the data in `eda/`.
- [ ] Build a reference method in `baselines/`.
- [ ] Test a model and analyze its errors.
- [ ] Verify ONNX export and parity with the reference model.
- [ ] Test ONNX Runtime Web with WebGPU and the local WASM fallback.
- [ ] Measure quality, latency, and resource use.
- [ ] Update the [experiment log](experiments.md).

Acceptance criterion: a reproducible experiment with a documented comparison and limitations.

## 3. Build the demonstration

- [ ] Initialize the Rust workspace according to the [target structure](stack.md).
- [ ] Connect Leptos/WASM, Actix Web, and PostgreSQL/SQLx.
- [ ] Define model inputs and outputs.
- [ ] Connect the model to the user journey.
- [ ] Show the fundraising steps and identify simulated ones.
- [ ] Test new, invalid, and incomplete inputs.
- [ ] Compare application and notebook outputs.
- [ ] Confirm Stripe eligibility and the beneficiary flow, or retain the simulation.
- [ ] Set up Docker, GitHub Actions, Tracing, and Prometheus.
- [ ] Measure performance with Criterion and the browser protocol.
- [ ] Compare results against local inference, latency, and cost targets.
- [ ] Evaluate the intelligent journey's effect on net funds; distinguish real results from simulations.
- [ ] Estimate the monthly cost for 1,000 active users with explicit assumptions.

Acceptance criterion: an executable end-to-end journey and observed measurements.

## 4. Prepare the submission

- [ ] Verify the current official requirements.
- [ ] Reproduce the notebook from a clean session.
- [ ] Deploy and verify the demo.
- [ ] Prepare the deliverables in the [submission guide](submission.md).
- [ ] Publish actual results and their limitations.

Acceptance criterion: a complete package, accessible links, and verified reproduction.
