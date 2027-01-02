import { autoDirectMdeSpec } from './autopilot.ts';
import { getStylePack } from './style-packs.ts';
import type { ArtistiqueFormat, ArtistiqueSceneSpec, MdeProjectSpec } from './types.ts';

export interface VideoTemplateSpec {
  id: string;
  name: string;
  description: string;
  defaultFormat: ArtistiqueFormat;
  defaultStylePack: string;
  sceneCount: number;
  buildScenes: (topic: string) => ArtistiqueSceneSpec[];
}

export const VIDEO_TEMPLATES: VideoTemplateSpec[] = [
  {
    id: 'saas-launch',
    name: 'SaaS Launch',
    description: '5-scene product launch film with title, problem/solution, features, stats, and closing CTA.',
    defaultFormat: '16:9',
    defaultStylePack: 'mapper-tech',
    sceneCount: 5,
    buildScenes: (topic) => [
      {
        id: 'saas-01',
        layout: 'cinema-title',
        title: `${topic} est là`,
        subtitle: 'Une nouvelle façon de travailler sans friction.',
        voiceover: `Découvrez ${topic}, conçu pour éliminer la friction au quotidien.`,
      },
      {
        id: 'saas-02',
        layout: 'before-after',
        title: 'Du chaos à la clarté',
        voiceover: `Avant, chaque tâche prenait trop d'étapes. Avec ${topic}, tout devient immédiat.`,
        archetypeData: {
          before: { label: 'Avant', items: ['Outils dispersés', 'Actions manuelles'] },
          after: { label: topic, items: ['Un seul flux clair', 'Automatisation native'] },
        },
      },
      {
        id: 'saas-03',
        layout: 'features',
        title: 'Trois piliers essentiels',
        voiceover: `${topic} mise sur la vitesse, la simplicité et une intégration directe.`,
        features: [
          { icon: 'zap', label: 'Rapide par défaut', detail: 'Prise en main immédiate.' },
          { icon: 'shield', label: 'Fiable', detail: 'Validation à chaque étape.' },
        ],
      },
      {
        id: 'saas-04',
        layout: 'stats',
        title: 'Un impact mesurable',
        voiceover: `Les équipes gagnent des heures chaque semaine dès le premier jour.`,
        stats: [
          { icon: 'clock', value: '×4', label: 'Vitesse d’exécution', accent: 'blue' },
          { icon: 'check', value: '99%', label: 'Fiabilité', accent: 'emerald' },
        ],
      },
      {
        id: 'saas-05',
        layout: 'punchline',
        title: `Essayez ${topic}`,
        subtitle: 'Prêt pour la production dès aujourd’hui.',
        voiceover: `Passez à l'action et lancez votre premier projet avec ${topic}.`,
      },
    ],
  },
  {
    id: 'tech-explainer',
    name: 'Tech Explainer',
    description: '6-scene technical explainer mixing editorial cards, flow diagram, code, and 3D overview.',
    defaultFormat: '16:9',
    defaultStylePack: 'editorial-paper',
    sceneCount: 6,
    buildScenes: (topic) => [
      {
        id: 'exp-01',
        layout: 'cinema-title',
        title: `Comprendre ${topic}`,
        subtitle: 'De l’idée de base jusqu’à la mise en production.',
        voiceover: `Dans cette vidéo, nous allons décortiquer simplement le fonctionnement de ${topic}.`,
      },
      {
        id: 'exp-02',
        layout: 'strikethrough-stamp',
        title: 'L’idée reçue',
        voiceover: `On croit souvent que ${topic} est réservé aux experts, ce qui est faux.`,
        archetypeData: {
          claim: `${topic} est trop complexe`,
          stamp: 'MYTHE RÉFUTÉ',
          reality: 'La bonne abstraction rend le système simple.',
        },
      },
      {
        id: 'exp-03',
        layout: 'flow-diagram',
        title: 'Le flux de données',
        voiceover: `Voici comment les entrées traversent le moteur jusqu'au résultat final.`,
        flowDiagram: {
          sources: [
            { id: 's1', label: 'Source', icon: 'database' },
            { id: 's2', label: 'Règles', icon: 'layers' },
          ],
          target: { id: 't1', label: 'Sortie', icon: 'rocket' },
        },
      },
      {
        id: 'exp-04',
        layout: 'code',
        title: 'Un exemple concret',
        voiceover: `En quelques lignes propres, toute la logique devient lisible et testable.`,
        code: {
          filename: 'demo.ts',
          lines: ['export function run(input: string) {', '  return input.trim().toUpperCase();', '}'],
        },
      },
      {
        id: 'exp-05',
        layout: 'spatial-3d',
        mood: 'dark-studio',
        title: 'Vue d’ensemble 3D',
        voiceover: `Chaque module reste indépendant mais communique dans une architecture claire.`,
        archetypeData: {
          nodes: [
            { label: 'Core', x: 0, y: 0, z: 0, size: 32 },
            { label: 'API', x: -180, y: -50, z: 90, size: 22 },
            { label: 'UI', x: 180, y: 50, z: -90, size: 22 },
          ],
        },
      },
      {
        id: 'exp-06',
        layout: 'punchline',
        title: 'Simple, propre, durable',
        voiceover: `Vous maîtrisez désormais les bases essentielles de ${topic}.`,
      },
    ],
  },
  {
    id: 'github-changelog',
    name: 'GitHub Changelog',
    description: '5-scene release video highlighting new features, code diff, metrics, and upgrade command.',
    defaultFormat: '16:9',
    defaultStylePack: 'oxide-terminal',
    sceneCount: 5,
    buildScenes: (topic) => [
      {
        id: 'chg-01',
        layout: 'cinema-title',
        title: `${topic} — Release Notes`,
        voiceover: `Voici les nouveautés majeures apportées par cette nouvelle version de ${topic}.`,
      },
      {
        id: 'chg-02',
        layout: 'features',
        title: 'Ajouts principaux',
        voiceover: `Nous avons livré des améliorations ciblées sur la rapidité et la stabilité.`,
        features: [
          { icon: 'sparkles', label: 'Nouvelles APIs', detail: 'Plus simples à piloter.' },
          { icon: 'cpu', label: 'Moteur optimisé', detail: 'Moins de mémoire utilisée.' },
        ],
      },
      {
        id: 'chg-03',
        layout: 'code-evolution',
        title: 'Avant / Après en code',
        voiceover: `La nouvelle syntaxe réduit nettement le code nécessaire pour démarrer.`,
        codeDiff: {
          beforeLabel: 'old.ts',
          beforeLines: ['const engine = initLegacy({ debug: false });', 'engine.boot();'],
          afterLabel: 'new.ts',
          afterLines: ['export const engine = createEngine();'],
        },
      },
      {
        id: 'chg-04',
        layout: 'stats',
        title: 'Gains mesurés',
        voiceover: `Les benchmarks confirment une exécution nettement plus fluide.`,
        stats: [
          { icon: 'zap', value: '-40%', label: 'Latence', accent: 'emerald' },
          { icon: 'award', value: '100%', label: 'Tests verts', accent: 'blue' },
        ],
      },
      {
        id: 'chg-05',
        layout: 'cta',
        title: 'Mettre à jour maintenant',
        voiceover: `Lancez la mise à jour dès maintenant pour profiter de ${topic}.`,
        cta: { command: 'npm install @motion-studio/artistique@latest' },
      },
    ],
  },
  {
    id: 'product-comparison',
    name: 'Product Comparison',
    description: '5-scene head-to-head comparison with arena, matrix, benchmarks, and clear verdict.',
    defaultFormat: '16:9',
    defaultStylePack: 'product-keynote',
    sceneCount: 5,
    buildScenes: (topic) => [
      {
        id: 'cmp-01',
        layout: 'cinema-title',
        title: `${topic} : le duel`,
        voiceover: `Comparons objectivement les approches autour de ${topic}.`,
      },
      {
        id: 'cmp-02',
        layout: 'comparison-arena',
        title: 'Face-à-face rapide',
        voiceover: `Voici les deux options les plus utilisées aujourd'hui.`,
        comparisonArena: {
          mode: 'metrics',
          items: [
            { label: 'Classique', value: '1×', detail: 'Configuration manuelle' },
            { label: topic, value: '5×', detail: 'Flux automatisé', highlight: true },
          ],
        },
      },
      {
        id: 'cmp-03',
        layout: 'comparison-matrix',
        title: 'Matrice des garanties',
        voiceover: `Sur la fiabilité et la maintenance, l'écart devient évident.`,
        archetypeData: {
          columns: ['Vitesse', 'Fiabilité', 'IA-Ready'],
          rows: [
            { name: 'Approche manuelle', cells: ['na', 'err', 'na'] },
            { name: topic, dark: true, cells: ['ok', 'ok', 'ok'] },
          ],
        },
      },
      {
        id: 'cmp-04',
        layout: 'data-chart',
        title: 'Coût en temps',
        voiceover: `Plus le projet grandit, plus le gain de temps se creuse.`,
        chart: {
          type: 'bar',
          title: 'Temps moyen par livraison',
          unit: 'min',
          points: [
            { label: 'Manuel', value: 45 },
            { label: topic, value: 8, highlight: true },
          ],
        },
      },
      {
        id: 'cmp-05',
        layout: 'punchline',
        title: `Verdict : choisissez ${topic}`,
        voiceover: `Pour produire régulièrement sans sacrifier la qualité, ${topic} s'impose.`,
      },
    ],
  },
  {
    id: 'short-9-16',
    name: 'Vertical Short (9:16)',
    description: '4 fast-paced vertical scenes designed for Shorts, Reels, and TikTok.',
    defaultFormat: '9:16',
    defaultStylePack: 'dark-studio-3d',
    sceneCount: 4,
    buildScenes: (topic) => [
      {
        id: 'sh-01',
        layout: 'cinema-title',
        title: `${topic} en 30s`,
        voiceover: `Voici pourquoi tout le monde parle de ${topic} cette année.`,
      },
      {
        id: 'sh-02',
        layout: 'stats',
        title: 'Le chiffre clé',
        voiceover: `En un seul changement, vous divisez le travail répétitif par cinq.`,
        stats: [{ icon: 'zap', value: '5×', label: 'Plus rapide', accent: 'blue' }],
      },
      {
        id: 'sh-03',
        layout: 'quote-cinema',
        title: 'À retenir',
        voiceover: `La clé n'est pas de travailler plus vite, mais d'automatiser l'ennuyeux.`,
        quote: { text: 'Automatisez la mécanique, gardez la créativité.', author: topic },
      },
      {
        id: 'sh-04',
        layout: 'punchline',
        title: 'Teste-le aujourd’hui',
        voiceover: `Abonne-toi pour d'autres astuces autour de ${topic}.`,
      },
    ],
  },
  {
    id: 'mini-documentary',
    name: 'Mini Documentary',
    description: '6-scene narrative arc with timeline, quote, chart, 3D scene, and editorial conclusion.',
    defaultFormat: '16:9',
    defaultStylePack: 'warm-documentary',
    sceneCount: 6,
    buildScenes: (topic) => [
      {
        id: 'doc-01',
        layout: 'cinema-title',
        title: `L’histoire de ${topic}`,
        voiceover: `Comment ${topic} a transformé sa discipline en quelques années.`,
      },
      {
        id: 'doc-02',
        layout: 'timeline-rail',
        title: 'Trois tournants majeurs',
        voiceover: `Tout part d'une intuition simple avant une adoption rapide.`,
        timelineRail: {
          milestones: [
            { year: '2020', label: 'Idée initiale' },
            { year: '2023', label: 'Adoption large' },
            { year: '2026', label: 'Standard', highlight: true },
          ],
        },
      },
      {
        id: 'doc-03',
        layout: 'quote-cinema',
        title: 'Le déclic',
        voiceover: `Les pionniers ont compris très tôt qu'il fallait repenser la base.`,
        quote: { text: 'Repenser les fondations change toute la suite.', author: 'Archive' },
      },
      {
        id: 'doc-04',
        layout: 'data-chart',
        title: 'Progression observée',
        voiceover: `L'évolution des usages montre une accélération nette.`,
        chart: {
          type: 'bar',
          title: 'Adoption relative',
          unit: '%',
          points: [
            { label: 'Début', value: 15 },
            { label: 'Milieu', value: 48 },
            { label: 'Aujourd’hui', value: 86, highlight: true },
          ],
        },
      },
      {
        id: 'doc-05',
        layout: 'spatial-3d',
        mood: 'dark-studio',
        title: 'L’écosystème actuel',
        voiceover: `Aujourd'hui, des briques spécialisées gravitent autour d'un noyau stable.`,
        archetypeData: {
          nodes: [
            { label: topic, x: 0, y: 0, z: 0, size: 32 },
            { label: 'Outils', x: -190, y: -50, z: 90, size: 22 },
            { label: 'Agents', x: 190, y: 50, z: -90, size: 22 },
          ],
        },
      },
      {
        id: 'doc-06',
        layout: 'punchline',
        title: 'Et maintenant ?',
        voiceover: `La prochaine étape de ${topic} est entre les mains des créateurs.`,
      },
    ],
  },
];

export function listVideoTemplates(): Array<{
  id: string;
  name: string;
  description: string;
  defaultFormat: ArtistiqueFormat;
  defaultStylePack: string;
  sceneCount: number;
}> {
  return VIDEO_TEMPLATES.map((t) => ({
    id: t.id,
    name: t.name,
    description: t.description,
    defaultFormat: t.defaultFormat,
    defaultStylePack: t.defaultStylePack,
    sceneCount: t.sceneCount,
  }));
}

export function instantiateTemplate(
  id: string,
  opts: { title: string; topic?: string; stylePack?: string; format?: ArtistiqueFormat },
): MdeProjectSpec {
  const tpl = VIDEO_TEMPLATES.find((t) => t.id === id);
  if (!tpl) {
    throw new Error(`Unknown template id "${id}". Available: ${VIDEO_TEMPLATES.map((t) => t.id).join(', ')}`);
  }
  const topic = (opts.topic || opts.title).trim();
  const pack = getStylePack(opts.stylePack || tpl.defaultStylePack);
  const raw: MdeProjectSpec = {
    $schema: 'mde/v5',
    schemaVersion: '5.0.0',
    title: opts.title,
    direction: {
      format: opts.format || tpl.defaultFormat,
      theme: pack?.theme || 'light-editorial',
      fps: 30,
      syncMode: 'voice',
      captions: false,
      hideFooter: true,
      sfx: true,
      autoDirector: true,
      motionBlur: 'auto',
      palette: pack
        ? {
            canvas: pack.colors.canvas,
            cardDark: pack.colors.surfaceDark,
            ink: pack.colors.ink,
            muted: pack.colors.inkMuted,
            accent: pack.colors.accent,
          }
        : undefined,
    },
    scenes: tpl.buildScenes(topic),
  };
  return autoDirectMdeSpec(raw).spec;
}
