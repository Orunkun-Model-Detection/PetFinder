# PetFinder — AI Fur Good

Projet de l’organisation [Orunkun-Model-Detection](https://github.com/Orunkun-Model-Detection) pour [PetFinder.my — AI Fur Good sur Kaggle](https://www.kaggle.com/competitions/petfinder-ai-fur-good).

## Objectif

Concevoir un système numérique utilisant l’intelligence artificielle ou la data science pour générer des revenus durables destinés aux refuges et aux sauveteurs d’animaux, avec des coûts de fonctionnement minimaux.

Notre question de recherche : **comment exploiter les interactions numériques des passionnés d’animaux pour maximiser les fonds nets collectés par les refuges, grâce à un système intelligent dont les coûts opérationnels sont minimaux ?**

Les [objectifs métier](docs/objectives.md) guident le produit ; les exigences du concours sont suivies dans le [cadrage](docs/competition.md).

## État actuel

Le dépôt contient la documentation de préparation et quatre répertoires réservés aux notebooks. Aucun modèle entraîné, notebook exécutable, application, résultat expérimental ou déploiement n’est encore livré.

La stack retenue privilégie Rust : Leptos/WASM, Actix Web, Burn, Polars, PostgreSQL/SQLx et inférence locale avec ONNX Runtime Web et WebGPU. Python et Kaggle servent à la validation scientifique. La [stack technique](docs/stack.md) précise les responsabilités, la structure cible et les objectifs d’ingénierie.

Le produit précis, les données, le modèle et le mécanisme de revenu restent à choisir. Les composants décrits ne sont pas encore implémentés ; les performances annoncées sont des cibles à valider.

## Documentation

| Document | Utilité |
|---|---|
| [Objectifs](docs/objectives.md) | Problème métier, fonds nets et preuves d’impact |
| [Stack technique](docs/stack.md) | Technologies retenues, structure cible et objectifs d’ingénierie |
| [Concours](docs/competition.md) | Sources, exigences provisoires et points à vérifier |
| [Feuille de route](docs/roadmap.md) | Étapes et critères de réussite |
| [Architecture](docs/architecture.md) | Parcours utilisateur, rôle du modèle et intégration envisagée |
| [Expériences](docs/experiments.md) | Données, validation et journal de mesures |
| [Soumission](docs/submission.md) | Préparation de la démonstration et du dossier |
| [Contribution](CONTRIBUTING.md) | Organisation du travail et revue des changements |

## Organisation du dépôt

| Chemin | Usage |
|---|---|
| `docs/` | Documentation du projet et de l’équipe |
| `eda/` | Exploration des données — répertoire réservé |
| `baselines/` | Méthodes de référence — répertoire réservé |
| `experiments/` | Comparaisons de modèles — répertoire réservé |
| `kaggle/` | Notebook de présentation et de reproduction — répertoire réservé |

## Première étape

Confirmer le règlement officiel, choisir une interaction numérique et son mécanisme de revenu, puis identifier des données utilisables. Définir une référence sans personnalisation et une mesure des fonds nets avant de développer le modèle ou l’application.

Le nom du dépôt identifie notre projet ; aucune affiliation officielle avec PetFinder.my ou Kaggle n’est revendiquée.
