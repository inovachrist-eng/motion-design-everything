import { describe, expect, it } from 'vitest';
import {
  getComponent,
  listComponents,
  registerComponent,
  searchComponentsByIntent,
  validateComponentConfig,
} from './index.ts';

describe('@motion-studio/component-registry (Scenario 3 — Intelligent Discovery)', () => {
  it('discovers components by intent and capability', () => {
    const browserMatches = searchComponentsByIntent(undefined, 'web-capture');
    expect(browserMatches.some((c) => c.id === 'browser-tour')).toBe(true);

    const chartMatches = searchComponentsByIntent('chart');
    expect(chartMatches.some((c) => c.id === 'chart')).toBe(true);
  });

  it('validates component configurations against declared property schemas', () => {
    const ok = validateComponentConfig('browser-tour', { url: 'https://tailwindcss.com/' });
    expect(ok.ok).toBe(true);

    const bad = validateComponentConfig('browser-tour', {});
    expect(bad.ok).toBe(false);
    expect(bad.errors[0]).toContain('url');
  });

  it('allows dynamic registration of custom components without modifying engine core', () => {
    registerComponent({
      id: 'custom-lower-third',
      version: '1.0.0',
      name: 'CustomLowerThird',
      family: 'storytelling',
      category: 'story',
      description: 'Speaker name and role banner.',
      capabilities: ['lower-third', 'speaker-intro'],
      properties: { name: { type: 'string', required: true, description: 'Speaker name' } },
      constraints: [],
      animations: ['x', 'opacity'],
      dependencies: [],
      examples: [],
      limitations: [],
      confidenceScore: 90,
    });

    expect(getComponent('custom-lower-third')?.name).toBe('CustomLowerThird');
    expect(listComponents().some((c) => c.id === 'custom-lower-third')).toBe(true);
  });
});
