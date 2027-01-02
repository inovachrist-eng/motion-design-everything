# Artistique en Rust : document de passation

Pour reprendre le travail sans relire toute la conversation. Tenu à jour à chaque étape.
Dernière mise à jour : 29 décembre 2026, branche `dsl-mde` (PR #10, non fusionnée).

## Le but

Artistique (`packages/artistique`, `@motion-studio/artistique`) est le SDK TypeScript qui lit, vérifie et prépare un film avant que Chrome le dessine. On en passe une partie en Rust, dans le crate du langage (`crates/ms-mde-lang`), pour trois raisons :

- **une seule vérification** au lieu de cinq (`validate.ts`, `validator-v7.ts`, `packages/mde-core`, `crates/ms-mde-core`, `ms-mde-lang`) ;
- **chaque problème à la ligne du `film.mdsl`**, avec sa règle (`mde-lang explain <code>`) ;
- **lire le film et calculer le mouvement sans Node**, pour la fenêtre Rust et le moteur `ms-scene`.

Ce qui reste en TypeScript, et n'a pas vocation à bouger : la page que Chrome dessine (React, GSAP, Tailwind, Shiki : `compiler.ts`, `scene-page.ts`, `scene-react.ts`, `backgrounds.ts`) et l'aide à la création (`autopilot.ts`, `planner.ts`, `templates.ts`…). L'étude complète est la partie 4 de [mde-dsl-suite.md](mde-dsl-suite.md).

**Ce que ça ne change pas** : la vitesse d'une vidéo. Le temps est passé à dessiner chaque image dans Chrome et dans le moteur 3D, pas dans Artistique (estimation).

## La règle de chaque étape

Rien ne remplace le TypeScript tant que Rust ne trouve pas exactement la même chose sur les mêmes films. Chaque étape :

1. porte une partie, avec les mêmes codes que le TypeScript ;
2. ajoute des films de test qui déclenchent chaque règle portée ;
3. compare Rust et TypeScript film par film, dans un test ;
4. ne change le comportement d'aucun film existant.

Note 0.7.7 : `validate.ts` donne maintenant `totalDurationSec` comme la longueur réelle de la vidéo (`filmLengthSec` de `son.ts` : les fondus se chevauchent dans chaque groupe de quatre scènes). La règle Rust qui portera ce total devra faire de même.

## État

| Étape | Contenu | État |
| --- | --- | --- |
| 1 | La vérification de `validateMdeStrict` (`validate.ts`) en Rust, à la ligne du `.mdsl` | **Fait** (25 règles sur 27) |
| 2 | Les deux règles restantes, `validator-v7.ts`, les films v6 | À faire |
| 3 | Rust devient la référence ; TypeScript l'appelle (`packages/mde-native`), garde son code en repli | À faire |
| 4 | Lire et compléter le film en Rust (`resolver.ts`, `ir.ts`, `flatten.ts`, `mde-v6.ts`, `tokens-resolver.ts`) | À faire |
| 5 | Calculer le mouvement en Rust (`timeline.ts`, `physics.ts`, `kinematics-2d.ts`, `constraints.ts`, `camera.ts`) | À faire |

### Étape 1 : ce qui est fait

- `crates/ms-mde-lang/src/artistique/validate.rs` : `validate(&Value) -> Option<Vec<Check>>`. Chaque `Check` a la gravité, le code du TypeScript (`DUPLICATE_SCENE_ID`…), l'id de la scène, le chemin dans film.json (`scenes[2]`, `imports.assets.rue`), le message et l'aide. `None` pour un film que seul le TypeScript sait lire (voir « Pièges »).
- `PORTED` : les 25 codes portés. `NOT_YET` : ce qui ne l'est pas, avec la raison.
- `compile_file` remplit `Output::checks` : les problèmes placés à la ligne qui les a écrits, grâce à la carte du langage. **Ils n'empêchent pas d'écrire film.json** : `Output::ok()` ne regarde que les erreurs du langage.
- `mde-lang compile` les affiche après les erreurs du langage ; `mde-lang check` sort en erreur (code 1) s'il y en a une bloquante, comme le rendu. En `--json`, chacun porte `"stage": "render"`.
- `/api/langage/compile` répond `{ ok, film, made, diagnostics, checks }` (`made` : le fichier interne écrit pour les moteurs).
- Le MCP (`project_write`) : quand `validate.ts` refuse le film, la réponse ajoute `at` (`film.mdsl:9 DUPLICATE_VOICEOVER`) et la règle de chaque code sous `rules`. **`validate.ts` décide toujours** ; Rust ne donne que les lignes.
- Chaque code a son explication en français dans `explain.rs` (`mde-lang explain DUPLICATE_VOICEOVER`).

Les règles portées : `DUPLICATE_SCENE_ID`, `DUPLICATE_SCENE_TITLE`, `EMPTY_VOICEOVER`, `DUPLICATE_VOICEOVER`, `NARRATION_STAGE_DIRECTION`, `SIGN_CONTRADICTION`, `CUES_WITHOUT_TARGET`, `DEAD_RHYTHM_GAP`, `STATIC_CHARACTER_POSE`, `SCENE_WITHOUT_DURATION`, `CLIP_AUDIO_SOURCE_MISSING`, `META_PROMPT_LEAK`, `OFF_TOKEN_COLOR`, `LONG_SCENE_MISSING_CUES`, `TEXT_DENSITY_HIGH`, `HALLUCINATED_FIELD`, `UNKNOWN_METAPHOR_KIND`, `MISSING_LAYOUT_PAYLOAD`, `ORPHAN_IMPORT`, `HARDCODED_HEX_IN_STORYBOARD`, `VOICE_SOURCE_CONFLICT`, `MOOD_MONOTONY`, `TRANSITION_MONOTONY`, `VISUAL_MONOTONY`, `NON_SPOKEN_SHORT`.

### La comparaison avec le TypeScript

- `scripts/artistique-attendus.mjs` fait tourner `validateMdeStrict` sur les films de test (`crates/ms-mde-lang/tests/artistique/films/`) et les films du dépôt (mêmes dossiers que `tests/corpus.rs`), et range ce qu'il trouve dans `crates/ms-mde-lang/tests/artistique/attendus.json`.
- `crates/ms-mde-lang/tests/artistique.rs` compare, film par film, (code, scène, gravité). Il vérifie aussi que chaque code de `PORTED` est déclenché par au moins un film, et qu'il a son explication.
- `packages/artistique/src/rust-parity.test.ts` échoue si `attendus.json` n'est plus ce que `validate.ts` trouve aujourd'hui : une règle changée en TypeScript se voit donc dans la CI.

Note 0.7.8 : `packages/artistique/src/validate.ts`, `validator-v7.ts` et `compiler.ts` acceptent désormais de manière opt-in `stylePreset` et `textOverlays` (définis dans `aqui-styles.ts`), sans modifier le comportement des films existants.

Au 29 décembre : 11 films comparés (4 de test, 7 du dépôt), 37 problèmes, aucune différence (mesuré).

## Ce qui reste, dans l'ordre

1. **`CONTRAST_FAIL`** : porter `buildResolvedTokens` (`tokens-resolver.ts`), `contrastRatio` et `isDarkSurface` (`contrast-guard.ts`). Petit. C'est aussi le début de l'étape 4 (les jetons).
2. **`COMPONENT_SETTING`** : `checkUses` (`scene-use.ts`) lit les `reglages.json` des composants de l'atelier. Il faut le dossier du film : passer `path.parent()` à `validate`.
3. **`ORPHAN_IMPORT` avec des pages** : `importsReadByPages` (`scene-page.ts`) lit les pages `.tsx`/`.html` et les props des scènes 3D. Aujourd'hui Rust ne signale pas `ORPHAN_IMPORT` dès qu'une scène a une page (`customHtmlRef`, `layers`, `use`), pour ne jamais se tromper.
4. **Les films v6** (`$schema mde/v6`, `macros`, une scène avec `content` ou `triggers`) : porter `hydrateV6ToRuntime` (`mde-v6.ts`), puis enlever le `None` de `validate`.
5. **`validator-v7.ts`** (`validateMdeProjectMultilevel`, appelé par `scripts/validate-mde.mjs`) : comparer ses règles à celles déjà portées, porter les autres de la même façon.
6. **Rust devient la référence** (étape 3) : `checkFilm` du MCP et `render-artistique.mjs` appellent `mde-lang check --json` par `packages/mde-native`, avec repli sur `validate.ts` si le programme n'est pas construit. À faire seulement quand `NOT_YET` est vide.
7. **Les étapes 4 et 5**, chacune avec la même méthode : un script qui range ce que TypeScript calcule, un test Rust qui compare. Pour le mouvement, comparer les valeurs à chaque image (positions, opacités), avec une tolérance écrite dans le test.

## Comment tester

```powershell
cargo test -p ms-mde-lang                          # dont tests/artistique.rs
cargo test -p ms-api                               # la réponse de /api/langage/compile
node --experimental-strip-types scripts/artistique-attendus.mjs --check
npx vitest run packages/artistique apps/mcp-server
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
npm run docs:check
```

Après un changement de `validate.ts` ou d'un film comparé : relancer le script sans `--check`, relire le diff de `attendus.json`, puis corriger Rust jusqu'à ce que `tests/artistique.rs` passe.

Pour voir les problèmes d'un film à sa ligne : `cargo run -p ms-mde-lang --bin mde-lang -- check film.mdsl`.

## Pièges

- **Copier JavaScript à l'identique.** `||` prend la première valeur « vraie », et un tableau vide est vrai ; `??` ne saute que `null` et l'absence ; `Number("abc")` donne `NaN`, et `!(NaN > 0)` est vrai. Les fonctions `truthy`, `first_truthy`, `nullish`, `number`, `js_string` de `validate.rs` font exactement ça : s'en servir plutôt que réécrire.
- **Le `\b` des expressions régulières de JavaScript ne connaît que `[A-Za-z0-9_]`.** Après « serré », il faut donc une lettre ASCII pour que `^plan\s+serré\b` réponde : « Plan serré sur… » n'est pas signalé par le TypeScript. Rust fait pareil, testé.
- **`placeUses`** donne le layout `custom-tailwind` à une scène faite de `layers` ou d'un `use` sans layout.
- **Les messages ne sont pas comparés**, seulement (code, scène, gravité). Les garder proches du TypeScript, mais ce n'est pas une erreur s'ils diffèrent un peu.
- **Fins de ligne Windows.** Les fichiers peuvent arriver en CRLF ; le script `--check` les ignore, le lecteur JSON de Rust aussi.
- **Pages du guide de l'IA : 9 000 octets au plus** par fichier de `.agents/skills/mde/references/` (test de `packages/mde-core`). `film-mdsl.md` en fait environ 8 400.
- **`docs/doc-map.json`** : un changement dans `crates/ms-mde-lang/`, `crates/ms-api/` ou `apps/mcp-server/` demande la mise à jour d'une des pages qu'il liste, sinon la CI refuse (`scripts/check-docs-drift.mjs`). Ce document est lié au module `artistique` et à `validate.ts`.
- **Tests qui demandent Chrome** : sans Chrome, `npx vitest run packages` échoue dans `mde-render`, `mde-web`, `mde-qa` et `mde-stage`. Ce n'est pas lié à ce travail.
- **Le PC de travail est petit** (2 cœurs, 8 Go) : une seule tâche lourde à la fois, pas de compilation pendant un rendu.
- **`crates/ms-agents/src/permis.rs`** demande l'accord de la personne avant que l'IA de la fenêtre écrive, crée, renomme ou efface un `*.promises.mdsl`. Écrire un `film.json` est refusé, partout : le programme le fabrique. Le MCP refuse les deux. Couverts : `..`, majuscules, liens, commandes. Limite : une IA qui n'annonce pas ses écritures à la fenêtre n'est pas arrêtée (voir [portail-rust.md](portail-rust.md)).

- **Langue des messages (0.7.2)** : les messages de `validate.rs` sont écrits en français, comme le reste du langage, et traduits par `anglais.rs` avec `--lang en`. Le TypeScript garde ses messages anglais : le test compare les codes, pas les phrases. Un test vérifie qu'un film sans voix donne « la scène « a » a une voix vide » en français et « the scene "a" has an empty voiceover » en anglais.

- **Scènes 3D/riches (0.7.6)** : `validate.ts` et `validate.rs` gardent la parité exacte : les scènes `layers`/`use`/`scene-3d`/`scene-hdr`/`customHtml`/`customHtmlRef` ne déclenchent plus `LONG_SCENE_MISSING_CUES` ni de faux positif `VISUAL_MONOTONY` lorsque les mondes visuels diffèrent.

## Version

Le numéro vient des messages de commit : `feat:` donne une version mineure, `fix:` un correctif ; `release.yml` publie après un pipeline vert sur `main`, et le niveau peut aussi être choisi à la main.

- Tout ce qui est dans la PR #10 sort ensemble. Fusionnée telle quelle, elle donne **0.6.0** : le langage `.mdsl` et cette première étape d'Artistique en Rust.
- Pour un **0.7.0 « cœur Rust »** séparé : fusionner la PR #10 d'abord, puis faire les étapes suivantes sur une nouvelle branche, ou choisir le niveau à la main à la publication.
- **1.0** quand un film est validé par de vraies IA et un vrai rendu de bout en bout.

Ordre de fusion prévu : la personne fusionne `fix/v0.5.1-overhaul` dans `main` (0.5.1), puis `main` est fusionnée dans `dsl-mde` (4 conflits connus, notés dans les notes de travail), puis la PR #10.
