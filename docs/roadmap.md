# Feuille de route

État initial : documentation et répertoires de notebooks préparés. Les étapes suivantes restent à réaliser. Les dates du concours sont suivies dans le [cadrage](competition.md).

## 1. Choisir le problème et les données

- [ ] Confirmer le règlement officiel et consigner les exigences.
- [ ] Choisir un utilisateur cible et un parcours de collecte.
- [ ] Décrire qui contribue, qui reçoit les fonds et la valeur apportée.
- [ ] Inventorier les données, les droits d’utilisation et les limites.
- [ ] Choisir une mesure de réussite et une méthode de référence.

Critère de sortie : un scénario précis, un jeu de données utilisable et une évaluation définie.

## 2. Évaluer une première approche

- [ ] Explorer les données dans `eda/`.
- [ ] Construire une référence dans `baselines/`.
- [ ] Tester un modèle et analyser ses erreurs.
- [ ] Mesurer qualité, latence et ressources consommées.
- [ ] Renseigner le [journal d’expériences](experiments.md).

Critère de sortie : une expérience reproductible, avec comparaison et limites documentées.

## 3. Construire la démonstration

- [ ] Définir les entrées et sorties du modèle.
- [ ] Relier le modèle au parcours utilisateur.
- [ ] Montrer les étapes de collecte, en indiquant celles qui sont simulées.
- [ ] Tester les entrées nouvelles, invalides ou incomplètes.
- [ ] Comparer les sorties de l’application et du notebook.
- [ ] Estimer le coût mensuel pour 1 000 utilisateurs actifs avec des hypothèses explicites.

Critère de sortie : un parcours exécutable de bout en bout et des mesures observées.

## 4. Préparer la soumission

- [ ] Vérifier les exigences officielles à jour.
- [ ] Reproduire le notebook depuis une session vierge.
- [ ] Déployer et vérifier la démonstration.
- [ ] Préparer les livrables du [guide de soumission](submission.md).
- [ ] Publier les résultats réellement obtenus et leurs limites.

Critère de sortie : dossier complet, liens accessibles et reproduction vérifiée.
