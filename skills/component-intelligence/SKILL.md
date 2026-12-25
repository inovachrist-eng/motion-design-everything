---
name: component-intelligence
description: Détection de similarités multi-critères, seuils de confiance et registre partagé.
version: 0.1.0
---
# component-intelligence
1. Toujours appeler `search_components` avant de créer un nouveau composant.
2. Appliquer les seuils : ≥ 80 % (`abstract`), 55–79 % (`adapter`), < 55 % (`keep_separate`).
3. Générer un adaptateur BrandKit (`createBrandAdapter`) par projet pour préserver son identité visuelle.
