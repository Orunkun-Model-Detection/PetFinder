# Organization alignment

Review scope: the public repositories visible in Orunkun-Model-Detection on December 17, 2026.

| Repository | Visibility | Responsibility |
|---|---|---|
| [PetFinder](https://github.com/Orunkun-Model-Detection/PetFinder) | Public | Rust technology foundation, research and project documentation |
| [.github](https://github.com/Orunkun-Model-Detection/.github) | Public | Organization profile and default community templates |

The organization profile and templates are maintained in the .github repository. Application checks belong in PetFinder's own workflow; community documentation has a separate workflow.

Both repositories must describe AI Fur Good and use English. Model metrics, fundraising outcomes and simulated payments must be identified accurately.

Repository About descriptions are GitHub settings, not tracked files. The [metadata update script](../scripts/update_github_metadata.sh) contains the intended English descriptions. Applying it requires network access to the GitHub API and repository administration access; it is not run by CI.

Competition facts are tracked in the [competition brief](competition.md). The published [organizer presentation](https://www.petfinder.my/AIFurGood) now supplies a primary source; detailed Kaggle terms still need direct review.
