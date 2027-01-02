import {
  registerComponent,
  type ComponentDescriptor,
  type ComponentFamily,
} from '../../component-registry/src/index.ts';
import type { SceneBackgroundSpec } from './backgrounds.ts';
import type { CameraRigSpec } from './camera.ts';
import { resolveConstraints, type ConstraintLayoutSpec } from './constraints.ts';
import type { SceneNode, SceneNodeTransform, SceneNodeType } from './scene-graph.ts';
import type {
  AnimatableProperty,
  Keyframe,
  PropertyAnimation,
  SceneAudioSpec,
  TimelineSpec,
} from './timeline.ts';
import type {
  ArtistiqueFormat,
  ArtistiqueMood,
  ArtistiqueSceneSpec,
  ArtistiqueTheme,
  MdeProjectSpec,
} from './types.ts';

export type MotionPresetName =
  | 'cinematic-reveal'
  | 'soft-entrance'
  | 'dramatic-zoom'
  | 'parallax-depth'
  | 'data-build'
  | 'typewriter'
  | 'camera-orbit'
  | 'focus-transition';

export function compileMotionPreset(
  preset: MotionPresetName,
  startSec = 0,
  durationSec = 0.8,
): PropertyAnimation[] {
  const endSec = Number((startSec + Math.max(0.1, durationSec)).toFixed(3));
  switch (preset) {
    case 'cinematic-reveal':
      return [
        { property: 'opacity', keyframes: [{ time: startSec, value: 0 }, { time: endSec, value: 1, easing: 'easeOut' }] },
        { property: 'y', keyframes: [{ time: startSec, value: 42 }, { time: endSec, value: 0, easing: 'easeOut' }] },
      ];
    case 'soft-entrance':
      return [
        { property: 'opacity', keyframes: [{ time: startSec, value: 0 }, { time: endSec, value: 1, easing: 'easeInOut' }] },
        { property: 'scale', keyframes: [{ time: startSec, value: 0.96 }, { time: endSec, value: 1, easing: 'easeOut' }] },
      ];
    case 'dramatic-zoom':
      return [
        { property: 'opacity', keyframes: [{ time: startSec, value: 0 }, { time: endSec, value: 1, easing: 'easeOut' }] },
        { property: 'scale', keyframes: [{ time: startSec, value: 0.82 }, { time: endSec, value: 1, easing: 'backOut' }] },
      ];
    case 'parallax-depth':
      return [
        { property: 'y', keyframes: [{ time: startSec, value: 24 }, { time: endSec, value: -12, easing: 'linear' }] },
      ];
    case 'data-build':
      return [
        { property: 'widthPct', keyframes: [{ time: startSec, value: 0 }, { time: endSec, value: 100, easing: 'easeOut' }] },
        { property: 'opacity', keyframes: [{ time: startSec, value: 0.2 }, { time: endSec, value: 1, easing: 'easeOut' }] },
      ];
    case 'camera-orbit':
      return [
        { property: 'rotateY', keyframes: [{ time: startSec, value: -10 }, { time: endSec, value: 6, easing: 'easeInOut' }] },
      ];
    case 'focus-transition':
      return [
        { property: 'scale', keyframes: [{ time: startSec, value: 1 }, { time: endSec, value: 1.06, easing: 'easeInOut' }] },
      ];
    case 'typewriter':
    default:
      return [
        { property: 'opacity', keyframes: [{ time: startSec, value: 0 }, { time: endSec, value: 1, easing: 'linear' }] },
      ];
  }
}

/**
 * Level 3 — Primitive Element API
 */
export class ElementBuilder {
  private node: SceneNode;
  private timeline: TimelineSpec;

  constructor(node: SceneNode, timeline: TimelineSpec) {
    this.node = node;
    this.timeline = timeline;
  }

  transform(tr: SceneNodeTransform): this {
    this.node.transform = { ...(this.node.transform || {}), ...tr };
    return this;
  }

  style(st: Record<string, string | number>): this {
    this.node.style = { ...(this.node.style || {}), ...st };
    return this;
  }

  animate(
    presetOrAnims: MotionPresetName | PropertyAnimation[],
    opts?: { startSec?: number; durationSec?: number },
  ): this {
    const anims =
      typeof presetOrAnims === 'string'
        ? compileMotionPreset(presetOrAnims, opts?.startSec ?? 0, opts?.durationSec ?? 0.8)
        : presetOrAnims;
    let track = this.timeline.tracks.find((t) => t.target === this.node.id);
    if (!track) {
      track = { target: this.node.id, animations: [] };
      this.timeline.tracks.push(track);
    }
    track.animations.push(...anims);
    return this;
  }

  addKeyframe(property: AnimatableProperty, keyframe: Keyframe): this {
    let track = this.timeline.tracks.find((t) => t.target === this.node.id);
    if (!track) {
      track = { target: this.node.id, animations: [] };
      this.timeline.tracks.push(track);
    }
    let anim = track.animations.find((a) => a.property === property);
    if (!anim) {
      anim = { property, keyframes: [] };
      track.animations.push(anim);
    }
    anim.keyframes.push(keyframe);
    return this;
  }
}

/**
 * Level 2 — Composition Scene API
 */
export class SceneBuilder {
  private scene: ArtistiqueSceneSpec;

  constructor(scene: ArtistiqueSceneSpec) {
    this.scene = scene;
    if (!this.scene.composition) {
      this.scene.composition = { width: 1920, height: 1080, elements: [] };
    }
    if (!this.scene.timeline) {
      this.scene.timeline = { duration: 8, fps: 30, tracks: [] };
    }
  }

  addElement(
    type: SceneNodeType,
    opts: {
      id: string;
      content?: string;
      source?: string;
      transform?: SceneNodeTransform;
      style?: Record<string, string | number>;
      props?: Record<string, unknown>;
    },
  ): ElementBuilder {
    const node: SceneNode = { type, ...opts };
    this.scene.composition!.elements.push(node);
    return new ElementBuilder(node, this.scene.timeline!);
  }

  setBackground(bg: SceneBackgroundSpec): this {
    this.scene.background = bg;
    return this;
  }

  setCamera(rig: CameraRigSpec): this {
    this.scene.camera = rig;
    return this;
  }

  setConstraints(layout: ConstraintLayoutSpec): this {
    this.scene.composition = resolveConstraints(this.scene.composition!, layout);
    return this;
  }

  setAudio(audio: SceneAudioSpec): this {
    this.scene.audio = audio;
    return this;
  }

  spec(): ArtistiqueSceneSpec {
    return this.scene;
  }
}

/**
 * Level 1 — High-Level Studio API
 */
export function createStudioProject(opts: {
  id: string;
  title: string;
  format?: ArtistiqueFormat;
  theme?: ArtistiqueTheme;
  fps?: number;
  voice?: string;
}) {
  const project: MdeProjectSpec = {
    $schema: 'mde/v5',
    schemaVersion: '5.0',
    revision: 0,
    id: opts.id,
    title: opts.title,
    direction: {
      format: opts.format || '16:9',
      theme: opts.theme || 'dark-studio',
      fps: opts.fps || 30,
      syncMode: 'voice',
      captions: true,
      voice: opts.voice || 'fr-FR-HenriNeural',
    },
    scenes: [],
  };

  return {
    addScene(scene: ArtistiqueSceneSpec): SceneBuilder {
      project.scenes.push(scene);
      return new SceneBuilder(scene);
    },
    addDocumentaryScene(opts: { id: string; title: string; subtitle?: string; voiceover: string; mood?: ArtistiqueMood }) {
      const scene: ArtistiqueSceneSpec = {
        id: opts.id,
        layout: 'cinema-title',
        mood: opts.mood || 'dark-studio',
        title: opts.title,
        subtitle: opts.subtitle,
        voiceover: opts.voiceover,
      };
      project.scenes.push(scene);
      return scene;
    },
    build(): MdeProjectSpec {
      return structuredClone(project);
    },
  };
}

/**
 * Extensible Platform API: defineComponent() auto-registers custom components in @motion-studio/component-registry.
 */
export function defineComponent(input: {
  id: string;
  name: string;
  version?: string;
  family?: ComponentFamily;
  description: string;
  capabilities: string[];
  properties?: ComponentDescriptor['properties'];
  constraints?: string[];
  animations?: string[];
  examples?: ComponentDescriptor['examples'];
}): ComponentDescriptor {
  const descriptor: ComponentDescriptor = {
    id: input.id,
    name: input.name,
    version: input.version || '1.0.0',
    family: input.family || 'visual',
    category: 'card',
    description: input.description,
    capabilities: input.capabilities,
    properties: input.properties || {},
    constraints: input.constraints || [],
    animations: input.animations || ['opacity', 'x', 'y', 'scale'],
    dependencies: [],
    examples: input.examples || [],
    limitations: [],
    confidenceScore: 95,
  };
  registerComponent(descriptor);
  return descriptor;
}
