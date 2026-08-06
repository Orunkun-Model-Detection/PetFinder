# 📓 RSNA Notebooks

Notebooks d'exploration (EDA) et notebooks Kaggle de soumission pour la compétition
**RSNA Knee Abnormality Detection 2026**.

## Structure

```
rsna-notebooks/
├── eda/                  # Notebooks d'exploration des données
├── baselines/            # Notebooks de modèles de base
├── experiments/          # Notebooks d'expériences
└── kaggle/               # Notebooks finaux de soumission Kaggle
```

## Règles

- Chaque notebook est **auto-suffisant** (imports, config, exécution).
- Les notebooks de soumission (`kaggle/`) doivent tenir dans **≤ 9 h** sur Kaggle.
- Ne pas committer de données ni de checkpoints.
- Documenter le score CV / LB dans l'en-tête de chaque notebook.

## Notebooks prévus

| Notebook | Objectif |
|---|---|
| `eda/01_labels.ipynb` | Distribution des 12 labels, corrélations |
| `eda/02_series.ipynb` | Plans anatomiques, séries, coupes |
| `eda/03_reports.ipynb` | Analyse des rapports (langues, longueur) |
| `baselines/01_text_only.ipynb` | Baseline texte seul |
| `baselines/02_image_only.ipynb` | Baseline image seule |
| `baselines/03_multimodal.ipynb` | Baseline multimodal |
| `kaggle/submission.ipynb` | Notebook final de soumission |

## Soumission Kaggle

Le notebook final doit :
1. Charger les données depuis `/kaggle/input/rsna-knee-abnormality-detection`
2. Exécuter le pipeline (préprocessing → inférence)
3. Écrire `submission.csv` dans `/kaggle/working/`
