import type { ComponentDescriptor, ComponentManifest } from './types.ts';

const BUILTIN_COMPONENTS: ComponentDescriptor[] = [
  {
    id: 'text',
    version: '1.0.0',
    name: 'EditorialText',
    family: 'visual',
    category: 'text',
    description: 'Balanced kinetic typography block with French non-breaking punctuation and highlight spans.',
    capabilities: ['typography', 'balance', 'highlight', 'fade', 'slide'],
    properties: {
      content: { type: 'string', required: true, description: 'Text content to display.' },
      highlight: { type: 'string', description: 'Substring accented with the active palette.' },
    },
    constraints: ['Keep titles under 90 characters for 16:9 readability.'],
    animations: ['opacity', 'y', 'scale'],
    dependencies: ['tailwindcss'],
    examples: [{ title: 'Hero Title', config: { type: 'text', content: 'L évolution du CSS' } }],
    limitations: ['No rich Markdown tables inside a single text node.'],
    confidenceScore: 98,
  },
  {
    id: 'shape',
    version: '1.0.0',
    name: 'GeometricShape',
    family: 'visual',
    category: 'card',
    description: 'Background panel, gradient canvas, or geometric divider.',
    capabilities: ['background', 'gradient', 'mask', 'container'],
    properties: {
      style: { type: 'object', description: 'CSS style properties (background, borderRadius, border).' },
    },
    constraints: ['Avoid full-screen CSS blur-3xl for performance on low-end CPUs.'],
    animations: ['opacity', 'x', 'y', 'scale', 'rotate'],
    dependencies: [],
    examples: [{ title: 'Dark Backdrop', config: { type: 'shape', style: { background: '#090B12' } } }],
    limitations: ['Complex vector paths should use inline SVG.'],
    confidenceScore: 96,
  },
  {
    id: 'code',
    version: '1.0.0',
    name: 'SyntaxCodeBlock',
    family: 'visual',
    category: 'code',
    description: 'Syntax-highlighted code block with line numbers for CSS, HTML, JSX, TS, and Tailwind.',
    capabilities: ['syntax-highlighting', 'line-numbers', 'code-diff'],
    properties: {
      filename: { type: 'string', required: true, description: 'Displayed file name.' },
      lines: { type: 'array', required: true, description: 'Array of source code lines.' },
    },
    constraints: ['Keep under 12 lines per block for 1080p legibility.'],
    animations: ['opacity', 'y', 'rotateY'],
    dependencies: ['@motion-studio/artistique'],
    examples: [{ title: 'Tailwind v4 CSS', config: { filename: 'app.css', lines: ['@import "tailwindcss";'] } }],
    limitations: ['Single-pass regex highlighter (no full Tree-sitter AST).'],
    confidenceScore: 95,
  },
  {
    id: 'chart',
    version: '1.0.0',
    name: 'AnimatedDataChart',
    family: 'visual',
    category: 'chart',
    description: 'Animated SVG line chart or horizontal bar chart with external labels for short bars.',
    capabilities: ['data-visualization', 'bar-chart', 'line-chart', 'timeline-chart'],
    properties: {
      type: { type: 'string', required: true, enum: ['bar', 'line', 'timeline'], description: 'Chart type.' },
      title: { type: 'string', required: true, description: 'Chart title.' },
      points: { type: 'array', required: true, description: 'Array of { label, value, highlight?, note? }.' },
    },
    constraints: ['Keep between 2 and 8 data points for visual clarity.'],
    animations: ['widthPct', 'opacity'],
    dependencies: ['gsap'],
    examples: [{ title: 'Build Speed', config: { type: 'bar', title: 'Oxide', points: [{ label: 'v4', value: 100 }] } }],
    limitations: ['No 3D pie charts.'],
    confidenceScore: 94,
  },
  {
    id: 'browser-tour',
    version: '1.0.0',
    name: 'BrowserTour3D',
    family: 'production',
    category: 'browser',
    description: '3D tilted browser frame displaying a live SSRF-safe Playwright web capture with scroll waypoints.',
    capabilities: ['scroll', 'zoom', 'camera-movement', 'web-capture', '3d-tilt'],
    properties: {
      url: { type: 'string', required: true, description: 'Displayed browser URL.' },
      waypoints: { type: 'array', default: [0, -14, -26], description: 'Scroll yPercent waypoints.' },
    },
    constraints: ['Requires public http/https URL (private IPs blocked by SSRF guard).'],
    animations: ['rotateY', 'rotateX', 'scale', 'y'],
    dependencies: ['playwright-core', 'gsap'],
    examples: [{ title: 'Site Showcase', config: { url: 'https://tailwindcss.com/', waypoints: [0, -10, -22] } }],
    limitations: ['Static full-page capture animated via smooth scroll; no live WebGL video recording yet.'],
    confidenceScore: 92,
  },
  {
    id: 'caption-bar',
    version: '1.0.0',
    name: 'SyncedCaptionBar',
    family: 'storytelling',
    category: 'story',
    description: 'Editorial lower-third caption pill synchronized to TTS sentence/word timestamps.',
    capabilities: ['subtitles', 'audio-sync', 'accessibility'],
    properties: {
      style: { type: 'string', default: 'editorial', enum: ['editorial', 'minimal', 'off'], description: 'Caption style.' },
    },
    constraints: ['Keep sentences concise (<= 140 chars) to avoid 3-line wrapping.'],
    animations: ['opacity'],
    dependencies: ['msedge-tts'],
    examples: [{ title: 'Editorial Captions', config: { style: 'editorial' } }],
    limitations: ['Word-level karaoke highlighting planned for next iteration.'],
    confidenceScore: 95,
  },
];

const registryStore = new Map<string, ComponentDescriptor>(
  BUILTIN_COMPONENTS.map((c) => [c.id, c]),
);

export function registerComponent(descriptor: ComponentDescriptor): void {
  if (!descriptor.id?.trim()) {
    throw new Error('Component descriptor requires a non-empty id.');
  }
  registryStore.set(descriptor.id, descriptor);
}

export function listComponents(): ComponentDescriptor[] {
  return [...registryStore.values()];
}

export function getComponent(id: string): ComponentDescriptor | undefined {
  return registryStore.get(id);
}

export function searchComponentsByIntent(query?: string, capability?: string): ComponentDescriptor[] {
  const q = query?.trim().toLowerCase() ?? '';
  const cap = capability?.trim().toLowerCase() ?? '';
  return listComponents().filter((item) => {
    const matchesCap = !cap || item.capabilities.some((c) => c.toLowerCase().includes(cap));
    const matchesQuery =
      !q ||
      item.id.toLowerCase().includes(q) ||
      item.name.toLowerCase().includes(q) ||
      item.description.toLowerCase().includes(q) ||
      item.family.toLowerCase().includes(q) ||
      item.capabilities.some((c) => c.toLowerCase().includes(q));
    return matchesCap && matchesQuery;
  });
}

export function validateComponentConfig(
  id: string,
  config: Record<string, unknown>,
): { ok: boolean; errors: string[] } {
  const desc = getComponent(id);
  if (!desc) return { ok: false, errors: [`Unknown component "${id}".`] };
  const errors: string[] = [];
  for (const [propName, schema] of Object.entries(desc.properties)) {
    const val = config[propName];
    if (schema.required && (val === undefined || val === null || val === '')) {
      errors.push(`Missing required property "${propName}" for component "${id}".`);
      continue;
    }
    if (val !== undefined && schema.enum && !schema.enum.includes(String(val))) {
      errors.push(`Property "${propName}" must be one of: ${schema.enum.join(', ')}.`);
    }
  }
  return { ok: errors.length === 0, errors };
}

/** Backward-compatible exports */
export const COMPONENT_REGISTRY: ComponentManifest[] = listComponents().map((c) => ({
  id: c.id,
  name: c.name,
  version: c.version,
  category: c.category,
  props: Object.keys(c.properties),
  dependencies: c.dependencies,
  confidenceScore: c.confidenceScore,
}));

export function searchRegistry(query?: string, category?: string): ComponentManifest[] {
  const q = query?.trim().toLowerCase() ?? '';
  return listComponents()
    .filter((c) => {
      const matchesCat = !category || c.category === category;
      const matchesQ =
        !q ||
        c.name.toLowerCase().includes(q) ||
        c.id.toLowerCase().includes(q) ||
        c.capabilities.some((cap) => cap.toLowerCase().includes(q));
      return matchesCat && matchesQ;
    })
    .map((c) => ({
      id: c.id,
      name: c.name,
      version: c.version,
      category: c.category,
      props: Object.keys(c.properties),
      dependencies: c.dependencies,
      confidenceScore: c.confidenceScore,
    }));
}
