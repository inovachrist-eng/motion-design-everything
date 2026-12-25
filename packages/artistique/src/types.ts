export type ArtistiqueTheme = 'light-editorial' | 'dark-studio';
export type ArtistiqueFormat = '16:9' | '9:16';

export interface ArtistiqueFeatureItem {
  icon: string;
  label: string;
  detail?: string;
}

export interface ArtistiqueStatItem {
  icon: string;
  value: string;
  label: string;
  accent?: 'blue' | 'emerald' | 'ink';
}

export interface ArtistiqueSceneSpec {
  id: string;
  badge?: { icon: string; text: string };
  title: string;
  highlight?: string;
  subtitle?: string;
  voiceover: string;
  minDuration?: number;
  features?: ArtistiqueFeatureItem[];
  stats?: ArtistiqueStatItem[];
  code?: { filename: string; badge?: string; lines: string[] };
  cta?: { command: string; note?: string };
}

export interface ArtistiqueVideoSpec {
  id: string;
  format: ArtistiqueFormat;
  theme: ArtistiqueTheme;
  fps?: number;
  voice?: {
    voice?: string;
    lang?: string;
    rate?: string;
    provider?: string;
  };
  music?: {
    path?: string;
    volume?: number;
  };
  scenes: ArtistiqueSceneSpec[];
}
