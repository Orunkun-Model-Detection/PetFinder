# PetFinder — AI Fur Good

**Problem:** animal shelters and rescuers need recurring funding for food, care and rescue. Digital fundraising must generate more value than it costs to operate.

**Objective:** build and evaluate an intelligent digital interaction that increases net funds available to shelters.

**Primary measure:** revenue received minus refunds, payment fees and attributable operating costs. Track actual transfers to beneficiaries separately. Simulations are not collected funds.

## Current status

A Rust technology foundation is implemented: Actix API, Leptos/WASM starter, SQLx migration, accounting and inference contracts, Burn CPU smoke test, browser loader tests and CI configuration.

The product interaction, dataset, trained model and revenue mechanism remain to be selected. No fundraising impact, inference latency or hosting target has been demonstrated. Full integration checks and environment limitations are recorded in [validation status](docs/foundation.md).

## Development

```sh
cargo run -p petfinder-api --locked
# In another terminal:
cd apps/web
trunk serve --locked
```

See the [development guide](docs/development.md) for PostgreSQL, setup and checks.

## Documentation

[Objectives](docs/objectives.md) · [Competition](docs/competition.md) · [Stack](docs/stack.md) · [Architecture](docs/architecture.md) · [Roadmap](docs/roadmap.md) · [Experiments](docs/experiments.md) · [Submission](docs/submission.md) · [Organization](docs/organization.md) · [Contributing](CONTRIBUTING.md)

Public project for [PetFinder.my — AI Fur Good](https://www.kaggle.com/competitions/petfinder-ai-fur-good). Repository license: [MIT](LICENSE).
