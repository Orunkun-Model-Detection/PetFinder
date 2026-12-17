# Objectives and impact

Business scope adopted by the team on **December 17, 2026**. Competition requirements and their sources are tracked in the [competition brief](competition.md).

## Mission and research question

Build a digital system that uses artificial intelligence or data science to generate sustainable revenue for animal shelters and rescuers while keeping operating costs to a minimum.

> How can digital interactions among animal enthusiasts maximize net funds raised for shelters through an intelligent system with minimal operating costs?

## Hypotheses to test

The project starts from the need to fund food, care, and shelter for animals. We want to test whether a useful or entertaining interaction encourages more regular participation than a simple donation flow, and whether the gain covers the solution's cost. No effect on engagement or revenue has been demonstrated yet.

The proposed journey connects: interest in animals → digital interaction → recommendation, personalization, prediction, or analysis → financial contribution → shelter funding.

Donations, paid features, and sponsorship are candidate revenue mechanisms. The first prototype will select one specific interaction and one revenue mechanism to keep evaluation clear.

## Model responsibilities

The model must improve a product decision or interaction and be compared against a simple baseline. The project does not require an LLM, chatbot, or prediction of future revenue alone. Data selection will follow confirmed competition permissions.

## Measuring value

For the same period and scope, track:

| Metric | Working definition |
|---|---|
| Net funds available to shelters | Revenue received minus refunds, payment fees, and operating costs attributable to the service |
| Funds actually disbursed | Amounts transferred to beneficiaries, tracked separately from available funds |
| Value per active user | Net funds divided by the number of active users, with activity explicitly defined |
| Engagement | Participation, return visits over time, and conversion to a contribution |
| Recurrence | Repeated contributions over a defined period |
| Service cost | Hosting, data, storage, model distribution, and inference |

Document fees and fund allocation to avoid counting an expense twice. A simulated donation or sponsorship is not revenue received.

## Expected evidence

The evaluation rubric supplied by the team is included in the [competition brief](competition.md), along with its verification status. It guides the evidence to prepare:

| Dimension | Planning weight | Intended evidence |
|---|---|---|
| Data science and modeling | 30% | Baseline, validation, error analysis, and model usefulness |
| Impact and economic viability | 30% | Revenue journey, net funds, recurrence, and beneficiaries |
| Functionality and user experience | 20% | A complete journey that works with new inputs |
| Operating costs and margin | 10% | Attributable costs and their relationship to revenue |
| Documentation and demonstration | 10% | Reproducible experiments, submission package, and accessible demo |

Compare the intelligent journey against a baseline without personalization under comparable conditions. Plan measurements before the experiment; report duration, sample size, uncertainty, and limitations. Without an experiment involving real users, describe results as simulations or estimates.

An improvement in accuracy, popularity, or click-through rate does not by itself establish an increase in net funds. The [experiment log](experiments.md) will connect model measurements to journey outcomes and costs.
