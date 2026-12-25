import type { ComponentManifest } from './types';

export const COMPONENT_REGISTRY: ComponentManifest[] = [
  {
    id: 'shared-button-v1',
    name: 'SharedButton',
    version: '1.0.0',
    category: 'button',
    props: ['label', 'variant', 'onClick'],
    dependencies: ['lucide-react'],
    confidenceScore: 95,
  },
  {
    id: 'shared-hero-v1',
    name: 'SharedHero',
    version: '1.0.0',
    category: 'hero',
    props: ['title', 'subtitle', 'ctaLabel'],
    dependencies: ['motion'],
    confidenceScore: 88,
  },
];

export function searchRegistry(query?: string, category?: string): ComponentManifest[] {
  const q = query?.trim().toLowerCase() ?? '';
  return COMPONENT_REGISTRY.filter((item) => {
    const matchesCat = !category || item.category === category;
    const matchesQuery =
      !q ||
      item.name.toLowerCase().includes(q) ||
      item.category.toLowerCase().includes(q) ||
      item.props.some((p) => p.toLowerCase().includes(q));
    return matchesCat && matchesQuery;
  });
}
