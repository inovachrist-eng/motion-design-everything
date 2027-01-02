import type { SceneBackgroundSpec } from './backgrounds.ts';
import type { CameraRigSpec } from './camera.ts';
import type {
  ComparisonArenaSpec,
  CycleLoopSpec,
  FlowDiagramSpec,
  TimelineRailSpec,
} from './diagrams.ts';
import type { SceneComposition } from './scene-graph.ts';
import type { SceneUse } from './scene-use.ts';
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
  | 'dark-editorial'
  | 'warm-editorial'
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
  | 'spatial-world'
  | 'migration-grid'
  | 'hybrid-tool-cards'
  | 'inline-char-diff'
  | 'latency-brace'
  | 'kinetic-text'
  | 'character-stage'
  | 'video-overlay-card'
  | 'donut-breakdown'
  | 'metaphor-diagram'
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
  secondary?: string;
  ink?: string;
  inkOnDark?: string;
  muted?: string;
  danger?: string;
  success?: string;
  amber?: string;
  connector?: string;
}

export type TokenColorRole =
  | 'canvas'
  | 'surface'
  | 'surfaceDark'
  | 'ink'
  | 'inkMuted'
  | 'inkOnDark'
  | 'accent'
  | 'secondary'
  | 'success'
  | 'warning'
  | 'danger'
  | 'connector';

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

export type CharacterPose = 'idle' | 'wave' | 'point' | 'walk' | 'celebrate';
export type CharacterExpression = 'neutral' | 'happy' | 'shock' | 'think';
export type KineticTextMode = 'word-pop' | 'char-spring' | 'mask-rise' | 'outline-draw';
export type MouthViseme = 'rest' | 'A' | 'O' | 'E' | 'M';

export interface MouthCue {
  startSec: number;
  endSec: number;
  viseme: MouthViseme;
  speaker?: string;
}

export interface CharacterAppearanceSpec {
  paletteRole?: TokenColorRole;
  secondaryRole?: TokenColorRole;
  accentRole?: TokenColorRole;
  skinColor?: string;
  hairColor?: string;
  hairStyle?: 'short' | 'wavy' | 'wavy-bun' | 'bob' | 'parted';
  glasses?: 'none' | 'round' | 'rect';
  outfit?: 'denim-jacket' | 'blazer-tie' | 'blazer-checked' | 'turtleneck' | 'shirt';
  prop?: 'none' | 'mic' | 'coffee' | 'phone' | 'tablet' | 'camera' | 'clapper';
  beard?: boolean;
  backdrop?: 'studio-warm' | 'tokyo-office' | 'washi-editorial' | 'tokyo-skyline';
}

export interface CharacterBackendsSpec {
  default?: 'editorial-svg' | 'rive-wasm';
  fallback?: 'editorial-svg';
  'editorial-svg'?: Record<string, unknown>;
  rive?: {
    assetRef?: string;
    riveSrc?: string;
    artboard?: string;
    stateMachine?: string;
  };
}

export interface CharacterRigSpec {
  key?: string;
  id?: string;
  name: string;
  role?: string;
  renderer?: 'editorial-svg' | 'rive' | 'rive-wasm';
  riveRef?: string;
  riveSrc?: string;
  stateMachine?: string;
  artboard?: string;
  voice?: string;
  voiceRate?: string;
  paletteRole?: TokenColorRole;
  secondaryRole?: TokenColorRole;
  accentRole?: TokenColorRole;
  skinColor?: string;
  primaryColor?: string;
  secondaryColor?: string;
  hairColor?: string;
  accentColor?: string;
  scale?: number;
  hairStyle?: 'short' | 'wavy' | 'wavy-bun' | 'bob' | 'parted';
  glasses?: 'none' | 'round' | 'rect';
  outfit?: 'denim-jacket' | 'blazer-tie' | 'blazer-checked' | 'turtleneck' | 'shirt';
  prop?: 'none' | 'mic' | 'coffee' | 'phone' | 'tablet' | 'camera' | 'clapper';
  beard?: boolean;
  backdrop?: 'studio-warm' | 'tokyo-office' | 'washi-editorial' | 'tokyo-skyline';
  appearance?: CharacterAppearanceSpec;
  backends?: CharacterBackendsSpec;
}

export interface DialogueTurnSpec {
  speaker: string;
  text: string;
  voice?: string;
  rate?: string;
  pose?: CharacterPose;
  expression?: CharacterExpression;
  prop?: CharacterRigSpec['prop'];
  pauseAfterSec?: number;
}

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

export type CharacterAttitude = 'neutral' | 'explain' | 'serious' | 'skeptical';
export type CharacterTrigger = 'wave' | 'point' | 'nod';

export interface SceneCueEvent {
  key?: string;
  atSec: number;
  atWord?: string;
  audioPeakRef?: number;
  target?: string;
  targetKey?: string;
  reveal?: string | number;
  focus?: number;
  attitude?: CharacterAttitude;
  trigger?: CharacterTrigger;
  action?: 'reveal' | 'hide' | 'focus' | 'highlight' | 'zoom' | 'strike' | 'stamp' | 'pan' | 'trigger' | 'attitude';
  motionVerb?: MotionVerb;
  sfx?: string;
  volume?: number;
  pitch?: number;
}

export type CameraMoveDirection =
  | 'pan-up'
  | 'pan-down'
  | 'pan-left'
  | 'pan-right'
  | 'zoom-in'
  | 'zoom-out';

export type TransitionType =
  | 'cut'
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
  key?: string;
  id?: string;
  legacyId?: string;
  layout?: ArtistiqueLayout;
  backend?: string;
  mood?: ArtistiqueMood;
  act?: string;
  badge?: { icon?: string; text: string };
  title: string;
  highlight?: string;
  subtitle?: string;
  voiceover?: string;
  narration?: string;
  visualDirection?: string;
  voice?: string;
  voiceRate?: string;
  dialogue?: DialogueTurnSpec[];
  characterRef?: string;
  secondaryCharacterRef?: string;
  backdrop?: CharacterRigSpec['backdrop'];
  parallax?: boolean;
  pose?: CharacterPose;
  expression?: CharacterExpression;
  kineticMode?: KineticTextMode;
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
  contracts?: Array<Record<string, unknown>>;
  reuseFrom?: string;
  content?: Record<string, unknown>;
  data?: Record<string, unknown>;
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
  /** Page of a `custom-tailwind` scene kept in its own file, next to the project. It receives `window.MDE`. */
  customHtmlRef?: string;
  /** A ready component, set from here (see `scene-use.ts`). */
  use?: string;
  props?: Record<string, unknown>;
  /** Several components, the first one at the back. */
  layers?: SceneUse[];
  /** Optional video style preset ID (`mots_cles`, `editorial`, `podcast`, `annonce`, `cinetique`, `karaoke`). */
  stylePreset?: string;
  /** Optional native/HTML text overlays rendered over the scene. */
  textOverlays?: Array<Record<string, unknown>>;
  /** Optional cut flash transition overlay. */
  cutFlash?: { accentColor?: string; startSec?: number; durationSec?: number };
  /** Optional scene layout geometry hint (`vertical` / `horizontal`, `bulle` / `cote` / `visage` / `ecran` / `entier`). */
  sceneLayout?: { format?: string; mode?: string };
}

export interface MdeSequenceSpec {
  key: string;
  title: string;
  mood?: ArtistiqueMood;
  scenes: ArtistiqueSceneSpec[];
}

export interface MdeChapterSpec {
  key: string;
  title: string;
  actRef?: string;
  mood?: ArtistiqueMood;
  sequences?: MdeSequenceSpec[];
  scenes?: ArtistiqueSceneSpec[];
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
  type: 'image' | 'video' | 'audio' | 'modele';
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
  /** Optional global video style preset inherited by scenes without their own `stylePreset`. */
  stylePreset?: string;
  fps?: number;
  /** Beats per minute: components receive `temps`, the beat of the film. */
  bpm?: number;
  filmGrain?: number;
  syncMode?: 'voice' | 'fixed' | 'audioTrack';
  captions?: boolean;
  hideFooter?: boolean;
  sfx?: boolean;
  fonts?: FontConfigSpec;
  palette?: PaletteOverrideSpec;
  safeZone?: { top: number; right: number; bottom: number; left: number };
  motion?: { enterEase?: string; panEase?: string };
  motionBlur?: MotionBlurMode;
  autoDirector?: boolean;
  strictSync?: boolean;
  voiceSource?: 'audioTrack' | 'tts' | 'silent';
  audioTrack?: string;
  /** The sound of a film without a voice, kept as it is: no fade, no compression. */
  soundtrack?: string;
  strictMotionRules?: {
    maxStaticHoldSec?: number;
    forbidLinearEasing?: boolean;
    maxLayoutReuse?: number;
    forbidUnmotivatedCuts?: boolean;
    forbidStiffSvgCharacters?: boolean;
  };
  voice?: string | { voice?: string; id?: string; lang?: string; rate?: string; provider?: string };
  voiceRate?: string;
  defaultTransition?: ArtistiqueTransitionSpec;
  music?: { path?: string; ref?: string; volume?: number };
  soundbeds?: SoundbedSpec[];
  /** Whole-film target loudness in LUFS (-24 to -10, default -16). */
  loudness?: number;
}

/**
 * Unified V3/V4/V5/V6/V7 (compiled film) contract.
 */
export interface ArtistiqueVideoSpec {
  $schema?: string;
  schemaVersion?: string;
  key?: string;
  revision?: number;
  tokensRef?: string;
  visionRef?: string;
  audioBlueprintRef?: string;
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
  characters?: Record<string, CharacterRigSpec>;
  contracts?: Array<Record<string, unknown>>;
  variants?: MdeVariantSpec[];
  i18n?: MdeI18nMap;
  i18nRef?: string;
  chapters?: MdeChapterSpec[];
  scenes: ArtistiqueSceneSpec[];
}

export type MdeProjectSpec = ArtistiqueVideoSpec;
