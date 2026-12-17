# Architecture Rust du projet

La [stack technique](stack.md) est retenue ; les composants restent à implémenter. Le parcours précis et le modèle seront choisis selon les [objectifs métier](objectives.md).

## Parcours fonctionnel

Un refuge prépare une campagne. Un passionné d’animaux participe à une interaction numérique ; le système fournit une recommandation ou une personnalisation utile. Le parcours propose une contribution et rend sa destination compréhensible. Le responsable suit les contributions et les fonds destinés au refuge.

L’interface, l’inférence et le paiement doivent former un parcours vérifiable. Le modèle n’est pas responsable de confirmer un encaissement.

```mermaid
flowchart TD
    User[Utilisateur] --> Web[Leptos / WASM]
    Web --> Bridge[Adaptateur JavaScript]
    Bridge --> ORT[ONNX Runtime Web]
    ORT --> Local[WebGPU ou WASM CPU local]
    Web --> API[Actix Web]
    API --> SQL[SQLx / PostgreSQL]
    API --> Payments[Stripe si éligible ou simulation]
    API --> Obs[Tracing / Prometheus]
    Data[Polars / données] --> Train[Burn ou recherche Python]
    Train --> Validation[Validation Kaggle / Python]
    Validation --> ONNX[Artefact ONNX versionné]
    ONNX --> ORT
    ONNX --> Burn[Import Burn via burn-onnx]
```

## Frontend et inférence locale

Leptos pilote l’interface. Un adaptateur JavaScript limité à l’inférence reliera Rust/WASM à ONNX Runtime Web via `wasm-bindgen`, selon le [guide d’intégration JavaScript de Leptos](https://book.leptos.dev/web_sys.html).

Le runtime navigateur utilise des API JavaScript. Les modes WebGPU et WASM CPU sont documentés par [ONNX Runtime Web](https://onnxruntime.ai/docs/get-started/with-javascript/web.html) et son [guide WebGPU](https://onnxruntime.ai/docs/tutorials/web/ep-webgpu.html). Nous testerons le modèle et ses opérateurs, puis le repli local WASM si WebGPU est indisponible. L’indisponibilité de l’inférence aura un état explicite dans l’interface.

Burn sert aux modèles Rust ; ONNX Runtime Web exécute l’artefact ONNX côté navigateur. Une double exécution permanente du même modèle n’est pas prévue.

## Pipeline du modèle

1. Préparer et analyser les données avec Polars et les outils de recherche nécessaires.
2. Établir une référence, puis entraîner ou adapter le modèle avec Burn ou Python.
3. Valider la qualité et les erreurs dans le notebook Kaggle/Python.
4. Produire un artefact ONNX avec prétraitement, dimensions, types, version et empreinte documentés.
5. Comparer les sorties de référence, ONNX et navigateur sur les mêmes exemples.
6. Mesurer qualité, latence, mémoire et coût de distribution avant intégration.

La [documentation Burn](https://burn.dev/books/burn/onnx-import.html) décrit l’import avec `burn-onnx` et un export ONNX encore expérimental. Le prototype vérifiera opérateurs, dimensions et versions compatibles avant de retenir le chemin Burn → ONNX. Un modèle étudié en Python pourra être exporté puis importé dans Burn si compatible. L’export ne constitue pas une preuve de parité numérique.

## Backend et données

Actix Web porte les règles métier, SQLx les accès et migrations PostgreSQL. Le navigateur affiche les contributions ; le backend contrôle leur état et, avec un paiement réel, leur confirmation par le prestataire. Un paiement simulé reste identifiable dans les données et les écrans.

Tracing et Prometheus suivront les opérations serveur et les ressources. Les mesures navigateur utiliseront un protocole dédié ; Criterion couvrira les composants Rust natifs.

## Déploiement et limites

Docker et GitHub Actions serviront à construire, vérifier et livrer les composants. La première version privilégiera un backend simple et l’inférence locale, avec les [cibles de coût](stack.md) comme critères à mesurer.

Un résultat de popularité ou d’adoption ne mesure pas directement les dons. Les gains financiers resteront des hypothèses tant que les [mesures d’impact](objectives.md) ne les auront pas établis.
