# Objectifs et impact

Cadrage métier adopté par l’équipe le **17 décembre 2026**. Les exigences du concours et leurs sources sont suivies dans le [cadrage](competition.md).

## Mission et question de recherche

Concevoir un système numérique utilisant l’intelligence artificielle ou la data science pour générer des revenus durables destinés aux refuges et aux sauveteurs d’animaux, avec des coûts de fonctionnement minimaux.

> Comment exploiter les interactions numériques des passionnés d’animaux pour maximiser les fonds nets collectés par les refuges, grâce à un système intelligent dont les coûts opérationnels sont minimaux ?

## Hypothèses à tester

Le projet part du besoin de financer l’alimentation, les soins et l’hébergement des animaux. Nous voulons tester si une interaction utile ou divertissante suscite davantage de participation régulière qu’un parcours de don simple, et si le gain couvre le coût de la solution. Aucun effet sur l’engagement ou les revenus n’est encore démontré.

Le parcours envisagé relie : intérêt pour les animaux → interaction numérique → recommandation, personnalisation, prédiction ou analyse → contribution financière → financement des refuges.

Les dons, fonctionnalités payantes et sponsoring sont des mécanismes candidats. Le premier prototype retiendra une interaction précise et un mécanisme de revenu pour permettre une évaluation lisible.

## Rôle du modèle

Le modèle doit améliorer une décision ou une interaction du produit et être comparé à une référence simple. Le projet n’impose ni LLM, ni chatbot, ni prédiction des seuls revenus futurs. Le choix des données suivra les autorisations confirmées du concours.

## Mesurer la valeur

Pour une période et un périmètre identiques, suivre :

| Indicateur | Définition de travail |
|---|---|
| Fonds nets disponibles pour les refuges | Revenus encaissés moins remboursements, frais de paiement et coûts d’exploitation attribuables au service |
| Fonds effectivement versés | Montants transférés aux bénéficiaires, suivis séparément des fonds disponibles |
| Valeur par utilisateur actif | Fonds nets divisés par le nombre d’utilisateurs actifs, avec définition de l’activité |
| Engagement | Participation, retour dans le temps et passage à une contribution |
| Récurrence | Contributions répétées sur une période définie |
| Coût du service | Hébergement, données, stockage, distribution des modèles et inférence |

Documenter les frais et la répartition des fonds pour éviter de compter deux fois une charge. Une simulation de don ou de sponsoring n’est pas un revenu encaissé.

## Preuves attendues

La grille transmise par l’équipe est reprise dans le [cadrage du concours](competition.md), avec son niveau de vérification. Elle guide les preuves à préparer :

| Dimension | Poids de travail | Preuve visée |
|---|---|---|
| Data science et modélisation | 30 % | Référence, validation, analyse des erreurs et utilité du modèle |
| Impact et viabilité économique | 30 % | Parcours de revenu, fonds nets, récurrence et bénéficiaires |
| Fonctionnalité et expérience utilisateur | 20 % | Parcours complet utilisable avec de nouvelles entrées |
| Coûts opérationnels et marge | 10 % | Coûts attribuables et rapport aux revenus |
| Documentation et démonstration | 10 % | Expériences reproductibles, dossier et démo accessibles |

Comparer le parcours intelligent à une référence sans personnalisation, à conditions comparables. Prévoir les mesures avant l’expérience ; rapporter durée, échantillon, incertitudes et limites. Sans expérience avec de vrais utilisateurs, présenter les résultats comme des simulations ou des estimations.

Une amélioration de précision, de popularité ou de taux de clic ne prouve pas à elle seule une hausse des fonds nets. Le [journal d’expériences](experiments.md) reliera les mesures du modèle aux résultats du parcours et aux coûts.
