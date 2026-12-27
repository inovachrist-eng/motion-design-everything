---
name: performance-optimization
description: Mesure baseline, comparaison avant/après et recommandations d'optimisation.
version: 0.1.0
---
# performance-optimization
1. Toujours relever une baseline via `get_system_metrics` et `list_renders` avant d'optimiser.
2. Exploiter le cache de scènes SHA-256 pour éviter de re-rendre les scènes inchangées.
3. Ne jamais appliquer d'optimisation risquée sans test et possibilité de rollback.
