import { AQUI_STYLE_PACKS } from './aqui-styles.ts';
import type { ArtistiqueTheme, TransitionType } from './types.ts';

export interface StylePackSpec {
  id: string;
  name: string;
  description: string;
  theme: ArtistiqueTheme;
  colors: {
    canvas: string;
    surface: string;
    surfaceDark: string;
    ink: string;
    inkMuted: string;
    inkOnDark: string;
    accent: string;
    success: string;
    warning: string;
    danger: string;
    connector: string;
  };
  typography: {
    display: string;
    body: string;
    mono: string;
    source: 'google' | 'system';
  };
  motion: {
    enterEase: string;
    panEase: string;
    defaultTransition: { type: TransitionType; duration: number };
  };
  safeZone: { top: number; right: number; bottom: number; left: number };
}

export const STYLE_PACKS: StylePackSpec[] = [
  {
    id: 'mapper-tech',
    name: 'Mapper Tech',
    description: 'Clean neutral-gray canvas (#F5F5F6), deep obsidian ink (#0A0A0B), and cobalt accent (#2563EB).',
    theme: 'mapper-editorial',
    colors: {
      canvas: '#F5F5F6',
      surface: '#FFFFFF',
      surfaceDark: '#0A0A0B',
      ink: '#0A0A0B',
      inkMuted: '#5C5C62',
      inkOnDark: '#F5F5F6',
      accent: '#2563EB',
      success: '#229A52',
      warning: '#D99B26',
      danger: '#DC2626',
      connector: '#A1A1AA',
    },
    typography: {
      display: 'Bricolage Grotesque',
      body: 'Plus Jakarta Sans',
      mono: 'JetBrains Mono',
      source: 'google',
    },
    motion: {
      enterEase: 'power3.out',
      panEase: 'power2.inOut',
      defaultTransition: { type: 'dissolve', duration: 0.42 },
    },
    safeZone: { top: 64, right: 96, bottom: 64, left: 96 },
  },
  {
    id: 'editorial-paper',
    name: 'Editorial Paper',
    description: 'Warm archival paper (#FAF7F2), charcoal contrast (#1A1918), and vermilion orange (#E85D22).',
    theme: 'light-editorial',
    colors: {
      canvas: '#FAF7F2',
      surface: '#FFFFFF',
      surfaceDark: '#1A1918',
      ink: '#141413',
      inkMuted: '#57534E',
      inkOnDark: '#F5F2EB',
      accent: '#E85D22',
      success: '#229A52',
      warning: '#D99B26',
      danger: '#DC2626',
      connector: '#A8A29E',
    },
    typography: {
      display: 'Plus Jakarta Sans',
      body: 'Inter',
      mono: 'JetBrains Mono',
      source: 'google',
    },
    motion: {
      enterEase: 'power3.out',
      panEase: 'power2.inOut',
      defaultTransition: { type: 'dissolve', duration: 0.45 },
    },
    safeZone: { top: 72, right: 96, bottom: 72, left: 96 },
  },
  {
    id: 'dark-studio-3d',
    name: 'Dark Studio 3D',
    description: 'Deep studio night (#07090F) with crisp slate surfaces and cyan spotlight accent (#38BDF8).',
    theme: 'dark-studio',
    colors: {
      canvas: '#07090F',
      surface: '#111827',
      surfaceDark: '#0B0F1A',
      ink: '#F8FAFC',
      inkMuted: '#CBD5E1',
      inkOnDark: '#F8FAFC',
      accent: '#38BDF8',
      success: '#22C55E',
      warning: '#F59E0B',
      danger: '#EF4444',
      connector: '#475569',
    },
    typography: {
      display: 'Space Grotesk',
      body: 'Inter',
      mono: 'JetBrains Mono',
      source: 'google',
    },
    motion: {
      enterEase: 'expo.out',
      panEase: 'power3.inOut',
      defaultTransition: { type: 'fadeblack', duration: 0.4 },
    },
    safeZone: { top: 64, right: 96, bottom: 64, left: 96 },
  },
  {
    id: 'product-keynote',
    name: 'Product Keynote',
    description: 'Pure white stage (#FFFFFF), crisp zinc ink (#09090B), and executive indigo accent (#4F46E5).',
    theme: 'light-editorial',
    colors: {
      canvas: '#FFFFFF',
      surface: '#F4F4F5',
      surfaceDark: '#09090B',
      ink: '#09090B',
      inkMuted: '#52525B',
      inkOnDark: '#FAFAFA',
      accent: '#4F46E5',
      success: '#16A34A',
      warning: '#CA8A04',
      danger: '#DC2626',
      connector: '#A1A1AA',
    },
    typography: {
      display: 'Bricolage Grotesque',
      body: 'Inter',
      mono: 'JetBrains Mono',
      source: 'google',
    },
    motion: {
      enterEase: 'power4.out',
      panEase: 'power2.inOut',
      defaultTransition: { type: 'smoothleft', duration: 0.4 },
    },
    safeZone: { top: 64, right: 96, bottom: 64, left: 96 },
  },
  {
    id: 'warm-documentary',
    name: 'Warm Documentary',
    description: 'Soft cream film stock (#FAF6EE), espresso ink (#1C1917), and amber archival accent (#B45309).',
    theme: 'light-editorial',
    colors: {
      canvas: '#FAF6EE',
      surface: '#FFFDF9',
      surfaceDark: '#1C1917',
      ink: '#1C1917',
      inkMuted: '#57534E',
      inkOnDark: '#FAF6EE',
      accent: '#B45309',
      success: '#15803D',
      warning: '#D97706',
      danger: '#B91C1C',
      connector: '#A8A29E',
    },
    typography: {
      display: 'Fraunces',
      body: 'Plus Jakarta Sans',
      mono: 'JetBrains Mono',
      source: 'google',
    },
    motion: {
      enterEase: 'power2.out',
      panEase: 'power2.inOut',
      defaultTransition: { type: 'dissolve', duration: 0.5 },
    },
    safeZone: { top: 72, right: 96, bottom: 72, left: 96 },
  },
  {
    id: 'oxide-terminal',
    name: 'Oxide Terminal',
    description: 'Systems engineering dark canvas (#080B12), slate cards (#0F172A), and oxide orange (#F97316).',
    theme: 'dark-studio',
    colors: {
      canvas: '#080B12',
      surface: '#0F172A',
      surfaceDark: '#020617',
      ink: '#F8FAFC',
      inkMuted: '#94A3B8',
      inkOnDark: '#F8FAFC',
      accent: '#F97316',
      success: '#22C55E',
      warning: '#FBBF24',
      danger: '#EF4444',
      connector: '#334155',
    },
    typography: {
      display: 'JetBrains Mono',
      body: 'Inter',
      mono: 'JetBrains Mono',
      source: 'google',
    },
    motion: {
      enterEase: 'expo.out',
      panEase: 'power3.inOut',
      defaultTransition: { type: 'wipeleft', duration: 0.36 },
    },
    safeZone: { top: 64, right: 96, bottom: 64, left: 96 },
  },
  {
    id: 'tokyo-washi-econ',
    name: 'Tokyo Washi & Kurenai',
    description: 'Warm washi paper (#F4EFE6), sumi ink (#181A20), kurenai vermilion (#C83E2B), ai-iro indigo (#2C4A6E), and kintsugi gold (#B88A44).',
    theme: 'light-editorial',
    colors: {
      canvas: '#F4EFE6',
      surface: '#FBF8F2',
      surfaceDark: '#11151E',
      ink: '#181A20',
      inkMuted: '#5A5750',
      inkOnDark: '#F4EFE6',
      accent: '#C83E2B',
      success: '#3D6B59',
      warning: '#B88A44',
      danger: '#C83E2B',
      connector: '#B8AFA0',
    },
    typography: {
      display: 'Shippori Mincho',
      body: 'Plus Jakarta Sans',
      mono: 'IBM Plex Mono',
      source: 'google',
    },
    motion: {
      enterEase: 'power3.out',
      panEase: 'power2.inOut',
      defaultTransition: { type: 'dissolve', duration: 0.42 },
    },
    safeZone: { top: 64, right: 96, bottom: 64, left: 96 },
  },
  ...AQUI_STYLE_PACKS,
];

export function listStylePacks(): Array<{
  id: string;
  name: string;
  description: string;
  theme: ArtistiqueTheme;
  accent: string;
  canvas: string;
  displayFont: string;
}> {
  return STYLE_PACKS.map((p) => ({
    id: p.id,
    name: p.name,
    description: p.description,
    theme: p.theme,
    accent: p.colors.accent,
    canvas: p.colors.canvas,
    displayFont: p.typography.display,
  }));
}

export function getStylePack(id: string): StylePackSpec | undefined {
  return STYLE_PACKS.find((p) => p.id === id);
}
