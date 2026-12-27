---
name: documentation-maintenance
description: Synchronisation code/documentation et respect du workflow CI Docs Drift Check.
version: 0.1.0
---
# documentation-maintenance
1. Consulter `docs/doc-map.json` dès qu'un contrat API, schéma SQLite, outil MCP ou skill est modifié.
2. Mettre à jour `README.md`, `docs/DEVELOPMENT_CHECKLIST.md` et la spec concernée dans le même commit.
3. Vérifier que `node scripts/check-docs-drift.mjs --self-test` et le workflow CI `Docs Drift Check` passent.
