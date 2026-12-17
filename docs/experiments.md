# Données et expériences

Aucune expérience n’a encore été exécutée dans ce dépôt. Aucun score ni gain financier n’est revendiqué.

## Fiche d’un jeu de données

Pour chaque source envisagée, renseigner :

- URL, version, date d’accès et conditions d’utilisation ;
- unité d’observation, colonnes, volume et valeurs manquantes ;
- cible mesurée et rapport avec le parcours de collecte ;
- doublons, biais et informations susceptibles de révéler la cible ;
- séparation entraînement, validation et test ;
- statut public, privé ou synthétique des données.

Les autorisations du concours restent à confirmer dans le [cadrage](competition.md). Ne pas publier des données dont les droits de redistribution ne sont pas établis.

## Protocole d’évaluation

Définir la métrique après le choix du problème. Utiliser une méthode de référence simple et conserver la même séparation pour les comparaisons. Si plusieurs observations concernent le même animal ou la même campagne, éviter leur présence dans plusieurs jeux.

Rapporter la qualité, les erreurs, la latence et les ressources consommées. Distinguer les résultats observés des simulations et des hypothèses de collecte.

Chaque notebook indiquera ses dépendances, ses sources, sa configuration, sa graine aléatoire et les étapes nécessaires à sa reproduction.

## Parité, benchmarks et impact

Relier chaque expérience aux [fonds nets et indicateurs métier](objectives.md), puis aux [objectifs techniques](stack.md). Présenter séparément gains du modèle et gains éventuels de revenus.

Comparer des entrées fixes entre la référence Burn ou Python, ONNX Runtime et ONNX Runtime Web. Fixer les tolérances numériques avant la comparaison et vérifier le prétraitement. Consigner versions du modèle, de l’opset, des runtimes et des dépendances.

Criterion mesurera les composants Rust natifs. Pour le navigateur, consigner appareil, navigateur, mode WebGPU ou WASM, répétitions, médiane et p95. Séparer téléchargement, initialisation, prétraitement et inférence à chaud. La cible de moins de 100 ms concerne le p95 de cette dernière sur les appareils de référence à définir.

Mesurer la taille du modèle, la mémoire et la part des scénarios exécutés localement. Un repli WASM reste local, mais ses performances seront mesurées séparément.

## Journal

| Date | Question | Données / version | Référence | Méthode | Résultat | Coût / latence | Limites |
|---|---|---|---|---|---|---|---|
| — | Aucune expérience exécutée | — | — | — | — | — | — |

## Coût d’exploitation

Estimer le coût mensuel pour 1 000 utilisateurs actifs à partir de l’hébergement, du stockage et du volume d’inférences ou d’appels externes. Indiquer la monnaie, les tarifs datés, les quotas, le nombre d’actions par utilisateur et l’incertitude de l’estimation.

Inclure PostgreSQL, l’observabilité et le trafic de distribution des modèles. Présenter séparément le budget mensuel initial, le coût à 1 000 utilisateurs et les frais de paiement ; intégrer les charges attribuables dans le calcul des fonds nets.
