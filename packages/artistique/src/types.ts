export type ArtistiqueTheme = 'light-editorial' | 'dark-studio';
export type ArtistiqueMood =
  | 'light-editorial'
  | 'dark-studio'
  | 'nostalgia-warm'
  | 'oxide-rust'
  | 'midnight-blue';
export type ArtistiqueFormat = '16:9' | '9:16';

export type ArtistiqueLayout =
  | 'hero'
  | 'features'
  | 'stats'
  | 'code'
  | 'cta'
  | 'cinema-title'
  | 'browser-tour'
  | 'split-story'
  | 'code-evolution'
  | 'data-chart'
  | 'collage-nostalgia'
  | 'quote-cinema'
  | 'custom-tailwind';

export type TransitionType =
  | 'dissolve'
  | 'fadeblack'
  | 'smoothleft'
  | 'smoothright'
  | 'wipeleft'
  | 'circleopen'
  | 'zoomin';

export interface ArtistiqueFeatureItem {
  icon: string;
  label: string;
  detail?: string;
}

export interface ArtistiqueStatItem {
  icon: string;
  value: string;
  label: string;
  accent?: 'blue' | 'emerald' | 'ink' | 'amber';
}

export interface ArtistiqueCodeDiff {
  beforeLabel: string;
  beforeLines: string[];
  afterLabel: string;
  afterLines: string[];
}

export interface ArtistiqueChartPoint {
  label: string;
  value: number;
  highlight?: boolean;
  note?: string;
}

export interface ArtistiqueChartSpec {
  type: 'bar' | 'line' | 'timeline';
  title: string;
  unit?: string;
  points: ArtistiqueChartPoint[];
}

export interface ArtistiqueQuoteSpec {
  text: string;
  author: string;
  role?: string;
  year?: string;
}

export interface ArtistiqueCollageItem {
  title: string;
  year: string;
  subtitle?: string;
  imagePath?: string;
  mediaRef?: string;
  accent?: 'amber' | 'blue' | 'emerald' | 'rose';
}

export interface ArtistiqueTransitionSpec {
  type: TransitionType;
  duration?: number;
  sfx?: string;
}

export interface ArtistiqueSceneSpec {
  id: string;
  layout?: ArtistiqueLayout;
  mood?: ArtistiqueMood;
  act?: string;
  badge?: { icon: string; text: string };
  title: string;
  highlight?: string;
  subtitle?: string;
  voiceover: string;
  minDuration?: number;
  transition?: ArtistiqueTransitionSpec;
  mediaRef?: string;
  imagePath?: string;
  browserUrl?: string;
  browserScroll?: boolean;
  features?: ArtistiqueFeatureItem[];
  stats?: ArtistiqueStatItem[];
  code?: { filename: string; badge?: string; lines: string[] };
  codeDiff?: ArtistiqueCodeDiff;
  chart?: ArtistiqueChartSpec;
  chartRef?: string;
  quote?: ArtistiqueQuoteSpec;
  collage?: ArtistiqueCollageItem[];
  cta?: { command: string; note?: string };
  customHtml?: string;
}

export interface MdeWebImport {
  url: string;
  width?: number;
  height?: number;
  fullPage?: boolean;
  colorScheme?: 'light' | 'dark';
  actions?: Array<{ type: string; selector?: string; y?: number; ms?: number }>;
}

export interface MdeAssetImport {
  type: 'image' | 'video' | 'audio';
  src: string;
}

export interface MdeImports {
  assets?: Record<string, MdeAssetImport>;
  web?: Record<string, MdeWebImport>;
  data?: Record<string, string>;
  audio?: Record<string, string>;
}

export interface MdeDirection {
  format?: ArtistiqueFormat;
  theme?: ArtistiqueTheme;
  mood?: ArtistiqueMood;
  fps?: number;
  filmGrain?: number;
  voice?: string | { voice?: string; id?: string; lang?: string; rate?: string; provider?: string };
  voiceRate?: string;
  defaultTransition?: ArtistiqueTransitionSpec;
  music?: { path?: string; ref?: string; volume?: number };
}

/**
 * Unified V3 (ArtistiqueVideoSpec) & V4 (MdeProjectSpec / .mde.json) contract.
 */
export interface ArtistiqueVideoSpec {
  $schema?: string;
  id?: string;
  title?: string;
  format?: ArtistiqueFormat;
  theme?: ArtistiqueTheme;
  fps?: number;
  voice?: string | { voice?: string; id?: string; lang?: string; rate?: string; provider?: string };
  voiceRate?: string;
  music?: { path?: string; volume?: number };
  imports?: MdeImports;
  direction?: MdeDirection;
  scenes: ArtistiqueSceneSpec[];
}

export type MdeProjectSpec = ArtistiqueVideoSpec;
