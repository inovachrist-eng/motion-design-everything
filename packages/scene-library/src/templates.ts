export interface SceneTemplate {
  id: string;
  label: string;
  description: string;
  defaultDurationFrames: number;
  accentHex: string;
  engines: ('remotion' | 'gsap' | 'motion' | 'three' | 'lottie')[];
}

export const SCENE_TEMPLATES: SceneTemplate[] = [
  {
    id: 'hero-title',
    label: 'Hero Title',
    description: 'Ouverture typographique cinétique avec GSAP',
    defaultDurationFrames: 60,
    accentHex: '#3B82F6',
    engines: ['remotion', 'gsap'],
  },
  {
    id: 'feature-showcase',
    label: 'Feature Showcase',
    description: 'Présentation UI animée avec Motion & Tailwind v4',
    defaultDurationFrames: 90,
    accentHex: '#10B981',
    engines: ['remotion', 'motion'],
  },
  {
    id: 'metrics-pulse',
    label: 'Metrics Pulse',
    description: 'Chiffres clés et visualisation vectorielle Lottie',
    defaultDurationFrames: 60,
    accentHex: '#10B981',
    engines: ['remotion', 'lottie'],
  },
  {
    id: 'outro-cta',
    label: 'Outro CTA 3D',
    description: 'Clôture et appel à l action avec scène Three.js',
    defaultDurationFrames: 60,
    accentHex: '#3B82F6',
    engines: ['remotion', 'three', 'gsap'],
  },
];

export function getSceneTemplate(id: string): SceneTemplate | undefined {
  return SCENE_TEMPLATES.find((t) => t.id === id);
}
