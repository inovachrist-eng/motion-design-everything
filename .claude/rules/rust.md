---
paths:
  - "crates/**"
---
# Code Rust

- `ms-films` porte la logique. Une interface l'appelle, elle ne la recopie pas.
- Le port d'abord, la base ensuite : une seconde copie du programme ne doit rien toucher.
- « Quitter » arrête le programme proprement. Fermer une fenêtre n'arrête jamais un rendu.
- `ms-scene` : garder le lissage 4x. L'essai à un point par pixel a abîmé les bords et a été retiré.
- Un changement de shader se prouve par des images comparées, pas par la compilation.
