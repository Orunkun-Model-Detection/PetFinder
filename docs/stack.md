# Stack technique retenue

Décision de l’équipe du **17 décembre 2026** : privilégier Rust, l’inférence locale et les faibles coûts d’exploitation. Cette décision fixe l’orientation technique ; les composants restent à implémenter.

## Technologies

| Couche | Technologie | Responsabilité prévue |
|---|---|---|
| Frontend | Leptos + WebAssembly | Interface et interactions dans le navigateur |
| Backend | Actix Web | API et opérations métier |
| Intelligence artificielle | Burn | Modèles et calcul en Rust |
| Analyse de données | Polars | Préparation et analyse des données |
| Échange et import des modèles | ONNX | Artefact d’échange ; import vers Burn via `burn-onnx` |
| Inférence navigateur | ONNX Runtime Web | Exécution locale du modèle ONNX |
| Accélération | WebGPU | GPU de l’appareil compatible |
| Base de données | PostgreSQL | Persistance des campagnes et contributions |
| Accès aux données | SQLx | Requêtes et migrations |
| Paiements | Stripe, sous réserve d’éligibilité | Parcours de paiement et confirmation des contributions |
| Observabilité | Tracing + Prometheus | Traces et mesures d’exploitation |
| Benchmarking | Criterion | Mesures des composants Rust natifs |
| Conteneurisation | Docker | Déploiement reproductible |
| CI/CD | GitHub Actions | Vérifications, construction et livraison |
| Validation scientifique | Kaggle Notebook + Python | Référence et reproduction des résultats |

Le modèle, les données et le mécanisme de revenu dépendront du problème métier retenu. Stripe restera conditionnel à l’éligibilité de l’entité et des bénéficiaires et au parcours choisi ; voir la [disponibilité officielle](https://stripe.com/global). Le prototype peut conserver un parcours simulé clairement identifié.

## Objectifs d’ingénierie

Ces chiffres sont des **cibles non mesurées**, et non des performances acquises.

| Indicateur | Cible | Validation prévue |
|---|---|---|
| Inférence côté client | 100 % lorsque possible | Mesurer la part locale et les appareils ou scénarios exclus |
| Latence d’inférence | Moins de 100 ms | Viser le p95 à chaud sur les appareils de référence ; mesurer séparément chargement et prétraitement |
| Coût d’inférence serveur | Proche de zéro | Mesurer le calcul facturé et comptabiliser aussi la distribution du modèle |
| Hébergement mensuel initial | Moins de 10 USD | Estimation puis facture : API, PostgreSQL, stockage, trafic et observabilité |
| Reproductibilité scientifique | Complète | Rejouer avec versions, données, graines et artefacts identifiés |
| Code source | Open source | Choisir et publier une licence compatible avec le règlement confirmé |

Les frais de paiement sont suivis séparément de l’hébergement et déduits des [fonds nets](objectives.md). Documenter la charge, les tarifs et les hypothèses ; aucun hébergeur précis n’est retenu.

## Organisation cible du dépôt

La structure suivante est prévue. Aujourd’hui, seuls la documentation et les répertoires de notebooks décrits dans le [README](../README.md) existent.

```text
PetFinder/
├── apps/
│   ├── web/                  # Leptos / WASM
│   └── api/                  # Actix Web
├── crates/
│   ├── core/                 # Types et règles métier
│   ├── ml/                   # Modèles Burn
│   ├── inference/            # Contrats et intégration d’inférence
│   └── analytics/            # Analyse Polars
├── research/
│   └── kaggle.ipynb          # Validation scientifique
├── models/                   # Manifestes et références d’artefacts
├── tests/
├── benchmarks/
├── docs/
├── Cargo.toml
├── Dockerfile
└── README.md
```

Lors de l’initialisation du workspace, organiser les notebooks existants sans perdre leur contenu ni leurs références. Préfixer les noms des packages Cargo, par exemple `petfinder-core`, en conservant les chemins proposés. Distribuer les poids volumineux comme artefacts versionnés.

## Complexité différée

Kubernetes, Redis, Kafka, les microservices, les LLM payants, une infrastructure GPU permanente et les bases vectorielles sont écartés du périmètre initial. Un besoin mesuré pourra justifier une réévaluation.
