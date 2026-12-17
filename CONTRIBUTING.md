# Contributing to PetFinder

This project is maintained by [Orunkun-Model-Detection](https://github.com/Orunkun-Model-Detection) for the AI Fur Good competition. Read the [README](README.md) and [competition brief](docs/competition.md) before getting started.

The [project objectives](docs/objectives.md) and [technical stack](docs/stack.md) define the selected direction. The model, data, and revenue mechanism remain to be chosen. Document changes to these decisions with their rationale and measurements.

## Workflow

1. Describe the problem and expected outcome.
2. Create a branch from `main`.
3. Make a change focused on that objective.
4. Verify the result using the available tools.
5. Open a pull request describing the changes, checks, and limitations.
6. Have the changes reviewed before merging.

## Documentation and notebooks

- Write all repository documentation in English, including diagram labels, comments, and notebook explanations; retain official resource names.
- Update links when moving a file.
- State whether a feature is proposed, implemented, or verified.
- Attach a source and date to claims about the competition.
- Record measurements in the [experiment log](docs/experiments.md).
- Keep notebooks reproducible and identify their dependencies.
- Do not commit secrets, private data, or large artifacts.

## Verification

For documentation changes, review the content, check relative links, and ensure that descriptions match the files present.

Run `sh scripts/check.sh` for documentation, formatting, lint, native tests, browser loader contracts and WASM compilation. Run PostgreSQL and HTTP integration checks as described in the [development guide](docs/development.md).

Describe only checks actually executed. Record environment blockers in [validation status](docs/foundation.md). A technology smoke test is not model validation or evidence of fundraising impact.
