# Architecture proposée

Ce document décrit une piste de réalisation. Aucun composant applicatif n’est encore implémenté et aucune technologie n’est imposée.

## Parcours à concevoir

1. Un refuge ou une personne chargée du secours prépare une campagne.
2. Le système analyse les informations disponibles.
3. Il fournit une recommandation compréhensible qui aide à préparer ou à présenter la collecte.
4. Le responsable relit la recommandation et décide de son utilisation.
5. Un contributeur découvre la campagne et suit le parcours de contribution.
6. Le responsable consulte un récapitulatif des contributions et de leur destination.

Le choix précis de la recommandation reste ouvert : aide à la qualité d’une présentation, classement pertinent de campagnes ou autre fonction justifiée par les données. Il sera consigné avant l’implémentation.

## Responsabilités envisagées

| Composant | Responsabilité | Preuve attendue |
|---|---|---|
| Préparation des données | Nettoyer, documenter et séparer les jeux | Inventaire et séparation reproductibles |
| Notebook | Entraîner ou analyser, comparer à une référence | Résultats et erreurs consultables |
| Modèle | Produire une sortie utile au parcours choisi | Mesure adaptée au problème |
| Application | Afficher les campagnes et les recommandations | Parcours vérifié avec des entrées nouvelles |
| Contribution | Représenter le montant, le bénéficiaire et le statut | Étapes simulées identifiables |
| Suivi | Mesurer usage, latence et coût | Rapport fondé sur des mesures |

## Intégration et choix techniques

La recherche pourra utiliser Python et des notebooks. Le langage de l’application, le stockage, l’hébergement et le mode d’inférence seront choisis après une première expérience.

Pour chaque modèle, documenter les champs d’entrée, le prétraitement, le format de sortie, la version et le comportement en cas d’erreur. Comparer les sorties du notebook et de l’application sur des exemples fixes.

Le déploiement devra être dimensionné à partir de mesures de latence, de mémoire et de coût. Une technologie ne sera retenue pour ses performances qu’après comparaison sur le même scénario.

## Limites des preuves

Un résultat sur la popularité d’une photo ou sur l’adoption ne mesure pas directement les dons. Toute utilisation d’une telle variable comme indicateur indirect devra être expliquée. Les revenus et l’impact annoncés resteront des estimations tant qu’ils n’auront pas été mesurés.
