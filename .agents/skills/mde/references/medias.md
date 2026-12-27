# Images, vidéos et droits

1. **Lister** les lieux, objets et personnes cités. Chacun mérite une vraie image, précise : la bonne ville, la bonne époque, le bon produit.
2. **D'abord** les fichiers fournis, puis une capture du vrai produit (`capture_webpage`), puis une banque libre (`search_stock_media`, Wikimedia Commons, Pexels).
3. **Demander l'accord** avant de télécharger : nom, source, taille, licence.
4. **Regarder** chaque image sur une planche (`node scripts/contact-sheet.mjs --dir … --out …`) avant de la choisir. Refuser : filigrane, texte incrusté, logo étranger au sujet, image hors sujet, visage sous un titre.
5. **Remplir la fiche** `nom.media.json` à côté du fichier.

```json
{ "sha256": "…", "origin": "https://…", "author": "…", "license": "CC BY-SA 4.0", "attribution": "Photo : …, CC BY-SA 4.0",
  "subjects": ["parlement japonais", "Tokyo"], "checkedBy": "vision-model", "burnedInText": false, "logo": false, "identifiablePeople": false, "generated": false }
```

- `subjects` décrit ce qu'on **voit** ; `must`, dans le film, ce qu'on veut voir. Le contrôle compare les deux.
- Image générée ou simulée : `generated: true`, et le dire à l'écran. Jamais présentée comme une archive.
- Une fiche fournie ne se modifie pas pour changer l'affichage. Si le crédit gêne, déplacer le texte, pas le crédit.
- `logo` et `burnedInText` se disent franchement. Le contrôle refuse ces images : recadrer pour sortir l'enseigne, puis refaire la fiche (nouveau `sha256`, « recadrée » dans l'attribution).
- `decor` demande une image **découpée** : un dossier `plans` avec `plans.json`, soit `{ "sourceSha256": "…", "plans": [{ "file": "loin.jpg", "depth": 0 }, { "file": "pres.png", "depth": 0.45 }], "decor": { "night": "decor-nuit.jpg" } }`. Sans découpe, montrer la photo en `place: "full"` : c'est souvent plus fort.
- Dans une page sur mesure, écrire soi-même l'attribution à l'écran, 30 px au moins.
- Ne pas modifier l'apparence d'une personne réelle ni lui prêter des propos.
- Une photo tenue plus de 4 s a besoin d'un mouvement lent, d'une découpe en plans ou d'un second cadrage.
- Une vidéo doit durer au moins autant que sa scène ; ne pas la boucler.
- Ne pas montrer deux fois la même image, sauf pour y revenir exprès.
- La voix ou la musique d'une vidéo de référence sert à s'entraîner, pas à publier.
