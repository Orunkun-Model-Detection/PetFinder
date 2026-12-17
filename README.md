# PetFinder — AI Fur Good

A project by [Orunkun-Model-Detection](https://github.com/Orunkun-Model-Detection) for [PetFinder.my — AI Fur Good on Kaggle](https://www.kaggle.com/competitions/petfinder-ai-fur-good).

## Objective

Build a digital system that uses artificial intelligence or data science to generate sustainable revenue for animal shelters and rescuers while keeping operating costs to a minimum.

Our research question: **how can digital interactions among animal enthusiasts maximize net funds raised for shelters through an intelligent system with minimal operating costs?**

The [project objectives](docs/objectives.md) guide the product; competition requirements are tracked in the [competition brief](docs/competition.md).

## Current status

The repository contains planning documentation and four directories reserved for notebooks. No trained model, executable notebook, application, experimental result, or deployment has been delivered yet.

The selected stack prioritizes Rust: Leptos/WASM, Actix Web, Burn, Polars, PostgreSQL/SQLx, and local inference with ONNX Runtime Web and WebGPU. Python and Kaggle support scientific validation. The [technical stack](docs/stack.md) describes responsibilities, the target repository structure, and engineering goals.

The specific product, data, model, and revenue mechanism remain to be selected. The components described are not yet implemented; performance figures are targets to validate.

## Documentation

| Document | Purpose |
|---|---|
| [Objectives](docs/objectives.md) | Business problem, net funds, and evidence of impact |
| [Technical stack](docs/stack.md) | Selected technologies, target structure, and engineering goals |
| [Competition](docs/competition.md) | Sources, provisional requirements, and items to verify |
| [Roadmap](docs/roadmap.md) | Milestones and acceptance criteria |
| [Architecture](docs/architecture.md) | User journey, model responsibilities, and planned integration |
| [Experiments](docs/experiments.md) | Data, validation, and measurement log |
| [Submission](docs/submission.md) | Preparing the demonstration and submission package |
| [Contributing](CONTRIBUTING.md) | Workflow and change review |

## Repository layout

| Path | Purpose |
|---|---|
| `docs/` | Project and team documentation |
| `eda/` | Data exploration — reserved directory |
| `baselines/` | Reference methods — reserved directory |
| `experiments/` | Model comparisons — reserved directory |
| `kaggle/` | Presentation and reproducibility notebook — reserved directory |

## First step

Confirm the official rules, choose a digital interaction and its revenue mechanism, then identify suitable data. Define a baseline without personalization and a measure of net funds before developing the model or application.

The repository name identifies our project; no official affiliation with PetFinder.my or Kaggle is claimed.
