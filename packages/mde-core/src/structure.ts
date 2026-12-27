import type { DiagnosticCode, Diagnostics } from './diagnostics.ts';
import { mediaManifestSchema, partsOf, projectSchema, registerOf, type Kind, type MediaManifest, type Project, type SceneObject } from './schema.ts';

export interface AssetFacts { exists: boolean; /** What the depth planes were cut from, null when they are missing. */ plansOf?: string | null; decor?: boolean; sha256?: string; durationSec?: number; manifest?: unknown }
export interface CompileInput { project: unknown; transcript: unknown; assets?: Record<string, AssetFacts> }

const PLACEHOLDER = /^(à renseigner|a renseigner|à compléter|a completer|todo|tbd|xxx+|pilot|placeholder|lorem ipsum.*|\.\.\.|…)$/i;
const HEX = /^#[0-9a-f]{3,8}$/i;

const dotted = (path: (string | number)[]) => path.reduce<string>((s, p) => (typeof p === 'number' ? `${s}[${p}]` : s ? `${s}.${p}` : p), '');

/** Phase 1-2: strict shape. Reports raw colours and placeholders with their own codes. */
export function parseProject(raw: unknown, out: Diagnostics): Project | null {
  const walk = (v: unknown, path: (string | number)[]): void => {
    if (typeof v === 'string') {
      const propertyPath = dotted(path);
      if (HEX.test(v.trim())) {
        out.add('MDE8_RAW_COLOR', { propertyPath, rootCause: `Couleur écrite en dur : ${v}.`, suggestedFix: 'Citer un rôle : ink, muted, accent, secondary, positive ou warning.' });
      } else if (PLACEHOLDER.test(v.trim())) {
        out.add('MDE8_PLACEHOLDER', { propertyPath, rootCause: `Valeur factice « ${v} ».`, suggestedFix: 'Écrire la vraie valeur, ou retirer l’élément.' });
      }
    } else if (Array.isArray(v)) v.forEach((x, i) => walk(x, [...path, i]));
    else if (v && typeof v === 'object') for (const [k, x] of Object.entries(v)) walk(x, [...path, k]);
  };
  walk(raw, []);

  const res = projectSchema.safeParse(raw);
  if (res.success) return res.data;
  for (const issue of res.error.issues) {
    const propertyPath = dotted(issue.path);
    if (issue.code === 'unrecognized_keys') {
      out.add('MDE8_UNKNOWN_FIELD', {
        propertyPath, rootCause: `Champ inconnu : ${issue.keys.join(', ')}.`,
        suggestedFix: 'Le retirer. Le temps vient du texte prononcé, la position de « place », la caméra d’une intention.',
      });
    } else if (!out.items.some((d) => d.propertyPath === propertyPath && d.code === 'MDE8_RAW_COLOR')) {
      out.add('MDE8_INVALID_FIELD', { propertyPath, rootCause: issue.message, suggestedFix: 'Respecter le type et les valeurs autorisées par le format mde/v8.' });
    }
  }
  return null;
}

interface Requirement { code: DiagnosticCode; assert: (o: any) => boolean; cause: string; fix: string }
const hasSource = (o: { source?: string }) => Boolean(o.source);
const chartRequires: Requirement[] = [
  { code: 'MDE8_CHART_MISSING_SOURCE', assert: hasSource, cause: 'Un graphique sans source ne va pas à l’écran.', fix: 'Renseigner « source » avec l’organisme et l’année.' },
  { code: 'MDE8_CHART_TOO_FEW_VALUES', assert: (o) => o.data.length >= 2, cause: 'Un graphique compare au moins deux valeurs.', fix: 'Ajouter une valeur, ou utiliser kind "number".' },
];
/** `requires` contracts, checked before resolution. They live with the kinds; authors cannot switch them off. */
export const REQUIRES: Partial<Record<Kind, Requirement[]>> = {
  'bar-chart': chartRequires, 'line-chart': chartRequires, donut: chartRequires,
  balance: [chartRequires[0]!, { code: 'MDE8_BALANCE_NEEDS_TWO', assert: (o) => o.data.length === 2, cause: 'Une balance a exactement deux plateaux.', fix: 'Garder deux valeurs, ou utiliser un bar-chart.' }],
  matrix: [chartRequires[0]!],
  quote: [{ code: 'MDE8_QUOTE_MISSING_SOURCE', assert: hasSource, cause: 'Une citation sans source ne peut pas être vérifiée.', fix: 'Indiquer où et quand la phrase a été dite.' }],
  number: [{ code: 'MDE8_NUMBER_WITHOUT_SOURCE', assert: hasSource, cause: 'Ce chiffre n’a pas de source.', fix: 'Renseigner « source ».' }],
};

export function checkStructure(p: Project, assets: Record<string, AssetFacts>, out: Diagnostics): Record<string, MediaManifest> {
  const dup = (seen: Set<string>, key: string, what: string, propertyPath: string) => {
    if (seen.has(key)) out.add('MDE8_DUPLICATE_KEY', { propertyPath, objectKey: key, rootCause: `La clé « ${key} » sert deux fois (${what}).`, suggestedFix: 'Donner une clé unique.' });
    seen.add(key);
  };
  const manifests: Record<string, MediaManifest> = {};
  const used = new Set<string>();
  const actKeys = new Set<string>();
  const seqKeys = new Set<string>();
  const sceneKeys = new Set<string>();

  const checkAsset = (o: Extract<SceneObject, { asset: string }>, fn: string, sceneKey: string, propertyPath: string) => {
    const at = { sceneKey, objectKey: o.key, propertyPath };
    used.add(o.asset);
    if (!p.assets[o.asset]) {
      out.add('MDE8_ASSET_UNKNOWN', { ...at, rootCause: `L’asset « ${o.asset} » n’est pas déclaré.`, suggestedFix: 'Le déclarer dans « assets » avec sa fiche.' });
      return;
    }
    const facts = assets[o.asset];
    if (!facts?.exists) {
      out.add('MDE8_ASSET_FILE_MISSING', { ...at, rootCause: `Fichier introuvable : ${p.assets[o.asset]!.src}.`, suggestedFix: 'Remettre le fichier ou choisir un autre média.' });
      return;
    }
    const parsed = mediaManifestSchema.safeParse(facts.manifest);
    if (!parsed.success || !parsed.data.license?.trim()) {
      out.add('MDE8_MEDIA_LICENSE_MISSING', { ...at, rootCause: 'Fiche absente, incomplète ou sans licence.', suggestedFix: 'Compléter la fiche .media.json, ou remplacer le média.' });
      return;
    }
    const m = parsed.data;
    manifests[o.asset] = m;
    if (facts.sha256 && facts.sha256 !== m.sha256) out.add('MDE8_MEDIA_CHANGED', { ...at, rootCause: 'Le fichier n’est plus celui que décrit sa fiche.', suggestedFix: 'Remettre le fichier d’origine, ou vérifier le nouveau et refaire sa fiche.' });
    const missing = o.must.filter((s) => !m.subjects.some((x) => x.toLowerCase() === s.toLowerCase()));
    if (missing.length) out.add('MDE8_MEDIA_SUBJECT_MISMATCH', { ...at, rootCause: `Le média ne montre pas : ${missing.join(', ')}.`, suggestedFix: 'Choisir un plan qui montre ces sujets, ou corriger « must ».' });
    if (m.logo || m.burnedInText) out.add('MDE8_MEDIA_LOGO', { ...at, rootCause: 'Logo ou texte incrusté dans l’image.', suggestedFix: 'Utiliser un média sans marque ni texte.' });
    if (m.checkedBy !== 'human') out.add('MDE8_MEDIA_UNVERIFIED', { ...at, rootCause: 'Contenu vérifié par une IA seulement.', suggestedFix: 'Faire confirmer par une personne avant le rendu final.' });
    if (m.generated && (fn === 'context' || fn === 'testimony' || o.kind === 'document')) {
      out.add('MDE8_GENERATED_AS_REAL', { ...at, rootCause: 'Une image générée est utilisée comme document réel.', suggestedFix: 'Prendre une archive réelle, ou changer la fonction du beat.' });
    }
  };

  p.acts.forEach((act, a) => {
    dup(actKeys, act.key, 'acte', `acts[${a}]`);
    const anchors: string[] = [];
    act.sequences.forEach((seq, q) => {
      const sp = `acts[${a}].sequences[${q}]`;
      dup(seqKeys, seq.key, 'séquence', sp);
      const objects = new Set<string>();
      seq.scenes.forEach((scene, s) => {
        dup(sceneKeys, scene.key, 'scène', `${sp}.scenes[${s}]`);
        const beats = new Set<string>();
        const staged = [scene.mood && 'mood', scene.decor && 'decor', scene.enter && 'enter', scene.beats.some((x) => x.show.some((o) => (o.kind === 'text' && (o.mark || o.art)) || (o.kind === 'number' && o.icon))) && 'mark/art'].filter(Boolean);
        if (p.$schema === 'mde/v8' && staged.length) out.add('MDE9_STAGING_IN_V8', { sceneKey: scene.key, propertyPath: `${sp}.scenes[${s}]`, rootCause: `« ${staged.join(', ')} » n’existe que dans le format mde/v9.`, suggestedFix: 'Écrire "$schema": "mde/v9", ou retirer ces champs.' });
        if (scene.decor) {
          used.add(scene.decor);
          if (!p.assets[scene.decor] || !assets[scene.decor]?.decor) out.add('MDE9_DECOR_UNKNOWN', { sceneKey: scene.key, propertyPath: `${sp}.scenes[${s}].decor`, rootCause: `« ${scene.decor} » n’a pas de silhouette détourée.`, suggestedFix: 'Citer un asset dont le dossier « plans » contient un décor.' });
        }
        scene.beats.forEach((beat, b) => {
          const bp = `${sp}.scenes[${s}].beats[${b}]`;
          dup(beats, beat.key, 'beat', bp);
          beat.show.forEach((o, i) => {
            const propertyPath = `${bp}.show[${i}]`;
            const at = { sceneKey: scene.key, objectKey: o.key, propertyPath };
            dup(objects, o.key, 'objet', propertyPath);
            const parts = new Set<string>();
            for (const part of partsOf(o)) dup(parts, part.id, `élément de ${o.key}`, propertyPath);
            for (const r of REQUIRES[o.kind] ?? []) {
              if (!r.assert(o)) out.add(r.code, { ...at, rootCause: r.cause, suggestedFix: r.fix });
            }
            if (o.kind === 'donut' && o.unit.trim().startsWith('%')) {
              const sum = o.data.reduce((x, d) => x + d.value, 0);
              if (sum > 100.5) out.add('MDE8_DONUT_OVER_100', { ...at, measured: { sum }, rootCause: `Les parts font ${sum} %.`, suggestedFix: 'Corriger les valeurs, ou utiliser un bar-chart si elles se recouvrent.' });
            }
            if ('links' in o) {
              for (const [from, to] of o.links) {
                const bad = [from, to].find((n) => !parts.has(n));
                if (bad) out.add('MDE8_LINK_UNKNOWN_NODE', { ...at, rootCause: `Un lien cite « ${bad} », qui n’existe pas.`, suggestedFix: 'Corriger le lien ou ajouter le nœud.' });
              }
            }
            if ('asset' in o) checkAsset(o, beat.function, scene.key, propertyPath);
            if (registerOf(o.kind) === 'actor') out.add('MDE8_ACTOR_UNAVAILABLE', { ...at, rootCause: 'Aucun personnage Rive validé n’est disponible.', suggestedFix: 'Exprimer l’idée avec un texte, une citation, un schéma ou un média réel.' });
            if (o.lifecycle === 'ephemeral' && !o.exitMotion) out.add('MDE8_EXIT_MOTION_MISSING', { ...at, rootCause: 'Rien ne dit comment cet objet sort.', suggestedFix: 'Ajouter exitMotion : recede, slide-out, collapse, dissolve ou cut-with-scene.' });
            if (o.lifecycle === 'morph-carrier' && !o.sharedKey) out.add('MDE8_CARRIER_WITHOUT_SHAREDKEY', { ...at, rootCause: 'Un objet porté doit dire en quoi il se transforme.', suggestedFix: 'Ajouter sharedKey ici et sur sa destination, ou passer en ephemeral.' });
            if (o.lifecycle === 'act-anchor') {
              if (o.place !== 'inset') out.add('MDE8_ANCHOR_PLACE', { ...at, rootCause: 'Un repère d’acte occupe la zone réservée.', suggestedFix: 'Utiliser place "inset".' });
              if (anchors.length) out.add('MDE8_ANCHOR_OVERLAP', { ...at, rootCause: `L’acte a déjà le repère « ${anchors[0]} ».`, suggestedFix: 'Garder un seul repère par acte.' });
              anchors.push(o.key);
            }
          });
        });
      });
    });
  });
  for (const [id, a] of Object.entries(p.assets)) {
    const facts = assets[id];
    if (a.plans && facts?.exists && facts.plansOf !== facts.sha256) out.add('MDE9_PLANS_OUTDATED', { propertyPath: `assets.${id}.plans`, rootCause: facts.plansOf ? 'Les plans ont été découpés dans une autre version de cette photo.' : 'Le dossier des plans est absent ou incomplet.', suggestedFix: 'Refaire la découpe de cette photo.' });
  }
  for (const id of Object.keys(p.assets)) {
    if (!used.has(id)) out.add('MDE8_ASSET_UNUSED', { propertyPath: `assets.${id}`, rootCause: `L’asset « ${id} » n’est jamais montré.`, suggestedFix: 'Le retirer ou l’utiliser.' });
  }
  return manifests;
}
