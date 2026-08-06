# 📓 RSNA Notebooks

Exploratory data analysis (EDA) notebooks and Kaggle submission notebooks for the
**RSNA Knee Abnormality Detection 2026** competition.

## Structure

```
rsna-notebooks/
├── eda/                  # Data exploration notebooks
├── baselines/            # Baseline model notebooks
├── experiments/          # Experiment notebooks
└── kaggle/               # Final Kaggle submission notebooks
```

## Rules

- Each notebook is **self-contained** (imports, config, execution).
- Submission notebooks (`kaggle/`) must fit within **≤ 9 h** on Kaggle.
- Do not commit data or checkpoints.
- Document the CV / LB score in the header of each notebook.

## Planned notebooks

| Notebook | Objective |
|---|---|
| `eda/01_labels.ipynb` | Distribution of the 12 labels, correlations |
| `eda/02_series.ipynb` | Anatomical planes, series, slices |
| `eda/03_reports.ipynb` | Report analysis (languages, length) |
| `baselines/01_text_only.ipynb` | Text-only baseline |
| `baselines/02_image_only.ipynb` | Image-only baseline |
| `baselines/03_multimodal.ipynb` | Multimodal baseline |
| `kaggle/submission.ipynb` | Final submission notebook |

## Kaggle submission

The final notebook must:
1. Load data from `/kaggle/input/rsna-knee-abnormality-detection`
2. Run the pipeline (preprocessing → inference)
3. Write `submission.csv` to `/kaggle/working/`
