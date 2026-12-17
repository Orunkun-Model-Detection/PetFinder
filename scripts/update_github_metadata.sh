#!/usr/bin/env sh
# Run from a network-enabled terminal with GitHub repository administration access.
set -eu
gh repo edit Orunkun-Model-Detection/PetFinder \
  --description "Rust-first AI fundraising for animal shelters and rescuers — PetFinder.my AI Fur Good" \
  --homepage "https://www.kaggle.com/competitions/petfinder-ai-fur-good"
gh repo edit Orunkun-Model-Detection/.github \
  --description "Public organization profile and community templates for PetFinder AI Fur Good"
