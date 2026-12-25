import type { SceneBackgroundSpec } from './backgrounds.ts';
import type { CameraRigSpec } from './camera.ts';
import type {
  ComparisonArenaSpec,
  CycleLoopSpec,
  FlowDiagramSpec,
  TimelineRailSpec,
} from './diagrams.ts';
import type { SceneComposition } from './scene-graph.ts';
import type { SceneAudioSpec, TimelineSpec } from './timeline.ts';

export interface TimedCue {
  text: string;
  startSec: number;
  endSec: number;
}

export interface SceneTimingMetadata {
  durationSec: number;
  sentences: TimedCue[];
  words: TimedCue[];
}

export type ArtistiqueTheme = 'light-editorial' | 'dark-studio' | 'mapper-editorial';
export type ArtistiqueMood =
  | 'light-editorial'
  | 'dark-studio'
  | 'mapper-editorial'
  | 'nostalgia-warm'
  | 'oxide-rust'
  | 'midnight-blue';
export type ArtistiqueFormat = '16:9' | '9:16' | '1:1';

export interface SceneTrigger {
  onWord?: string;
  onBeat?: number;
  atSec?: number;
  action: 'reveal' | 'focus' | 'strike' | 'stamp' | 'pan' | 'camera-punch';
  target?: string;
  sfx?: string;
}

export interface MdeMacroSpec {
  template: Record<string, unknown>;
  defaults?: Record<string, unknown>;
}

export interface MdeMacroCall {
  use: string;
  [key: string]: unknown;
}

export interface MdeVariantSpec {
  id: string;
  format?: ArtistiqueFormat;
  lang?: string;
  voice?: string;
  i18nRef?: string;
  stylePack?: string;
}

export type MdeI18nMap = Record<
  string,
  Record<string, { title?: string; subtitle?: string; voiceover?: string }>
>;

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
  | 'flow-diagram'
  | 'cycle-loop'
  | 'timeline-rail'
  | 'comparison-arena'
  | 'chapter-card'
  | 'punchline'
  | 'decomposition-tree'
  | 'before-after'
  | 'strikethrough-stamp'
  | 'editorial-data'
  | 'comparison-matrix'
  | 'isometric-voxel'
  | 'spatial-3d'
  | 'migration-grid'
  | 'hybrid-tool-cards'
  | 'inline-char-diff'
  | 'latency-brace'
  | 'custom-tailwind';

export interface FontConfigSpec {
  display?: string;
  body?: string;
  mono?: string;
  weights?: number[];
  source?: 'google' | 'system';
}

export interface PaletteOverrideSpec {
  canvas?: string;
  cardLight?: string;
  cardDark?: string;
  accent?: string;
  ink?: string;
  muted?: string;
  danger?: string;
  success?: string;
  amber?: string;
}

export interface SceneBeatEvent {
  atSec: number;
  action: 'reveal' | 'focus' | 'strike' | 'stamp' | 'pan';
  target?: string;
  sfx?: string;
}

export type MotionVerb =
  | 'reveal'
  | 'spring-pop'
  | 'drift'
  | 'focus'
  | 'snap'
  | 'trace'
  | 'orbit'
  | 'counter'
  | 'glide'
  | 'hold';

export type MotionBlurMode = 'off' | 'directional' | 'ghosting' | 'shader' | 'auto';

export type NarrationMode = 'voiceover' | 'silent' | 'clip-audio';

export interface SceneClipAudioSpec {
  src?: string;
  mediaRef?: string;
  trimStart?: number;
  volume?: number;
  fadeIn?: number;
  fadeOut?: number;
  keepAudio?: boolean;
}

export interface SoundbedSpec {
  id?: string;
  fromScene: string;
  toScene: string;
  src?: string;
  ref?: string;
  volume?: number;
  fadeSec?: number;
}

export interface SceneCueEvent {
  atSec: number;
  atWord?: string;
  reveal?: string | number;
  focus?: number;
  action?: 'reveal' | 'focus' | 'strike' | 'stamp' | 'pan';
  motionVerb?: MotionVerb;
  sfx?: string;
}

export type CameraMoveDirection =
  | 'pan-up'
  | 'pan-down'
  | 'pan-left'
  | 'pan-right'
  | 'zoom-in'
  | 'zoom-out';

export type TransitionType =
  | 'dissolve'
  | 'fadeblack'
  | 'smoothleft'
  | 'smoothright'
  | 'wipeleft'
  | 'circleopen'
  | 'zoomin'
  | 'whip-pan-left'
  | 'whip-pan-right'
  | 'zoom-punch'
  | 'split-curtain'
  | 'glitch-cut'
  | 'luma-matte';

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
  narrationMode?: NarrationMode;
  clipAudio?: SceneClipAudioSpec;
  leadInSec?: number;
  tailSec?: number;
  minDuration?: number;
  transition?: ArtistiqueTransitionSpec;
  mediaRef?: string;
  imagePath?: string;
  browserUrl?: string;
  browserScroll?: boolean;
  browserWaypoints?: number[];
  subtitleStyle?: 'editorial' | 'minimal' | 'off';
  background?: SceneBackgroundSpec;
  camera?: CameraRigSpec;
  cameraMove?: CameraMoveDirection;
  durationSec?: number;
  sourceTag?: string;
  layoutZone?: 'center' | 'left-anchor' | 'top-left' | 'split-asymmetric';
  beats?: SceneBeatEvent[];
  cues?: SceneCueEvent[];
  triggers?: SceneTrigger[];
  macros?: MdeMacroCall[];
  content?: Record<string, unknown>;
  motionVerb?: MotionVerb;
  motionBlur?: MotionBlurMode;
  archetypeData?: Record<string, unknown>;
  flowDiagram?: FlowDiagramSpec;
  cycleLoop?: CycleLoopSpec;
  timelineRail?: TimelineRailSpec;
  comparisonArena?: ComparisonArenaSpec;
  composition?: SceneComposition;
  timeline?: TimelineSpec;
  audio?: SceneAudioSpec;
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
  bpm?: number;
  filmGrain?: number;
  syncMode?: 'voice' | 'fixed';
  captions?: boolean;
  hideFooter?: boolean;
  sfx?: boolean;
  fonts?: FontConfigSpec;
  palette?: PaletteOverrideSpec;
  safeZone?: { top: number; right: number; bottom: number; left: number };
  motion?: { enterEase?: string; panEase?: string };
  motionBlur?: MotionBlurMode;
  autoDirector?: boolean;
  audioTrack?: string;
  voice?: string | { voice?: string; id?: string; lang?: string; rate?: string; provider?: string };
  voiceRate?: string;
  defaultTransition?: ArtistiqueTransitionSpec;
  music?: { path?: string; ref?: string; volume?: number };
  soundbeds?: SoundbedSpec[];
}

/**
 * Unified V3/V4/V5 (.mde.json) contract.
 */
export interface ArtistiqueVideoSpec {
  $schema?: string;
  schemaVersion?: string;
  revision?: number;
  tokensRef?: string;
  visionRef?: string;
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
  macros?: Record<string, MdeMacroSpec>;
  variants?: MdeVariantSpec[];
  i18n?: MdeI18nMap;
  i18nRef?: string;
  scenes: ArtistiqueSceneSpec[];
}

export type MdeProjectSpec = ArtistiqueVideoSpec;
