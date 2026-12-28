import { AudioLines, BookOpen, Component, Image, Layers, Palette, SquareTerminal, Lightbulb, type LucideIcon } from 'lucide-react';
import type { AtelierKind } from '@services/api/types/AtelierKind';

/** In the order they stand around the network. Each kind has its light, the same everywhere. */
export const kinds: { kind: AtelierKind; Icon: LucideIcon; color: string }[] = [
  { kind: 'composant', Icon: Component, color: '#4f8dff' },
  { kind: 'style', Icon: Palette, color: '#ff6fae' },
  { kind: 'image', Icon: Image, color: '#ffb04a' },
  { kind: 'son', Icon: AudioLines, color: '#35cfa6' },
  { kind: 'lecon', Icon: Lightbulb, color: '#ffe066' },
  { kind: 'skill', Icon: BookOpen, color: '#a481ff' },
  { kind: 'script', Icon: SquareTerminal, color: '#8fa3bf' },
  { kind: 'modele', Icon: Layers, color: '#ff7d5a' },
];
export const iconOf = Object.fromEntries(kinds.map((k) => [k.kind, k.Icon])) as Record<AtelierKind, LucideIcon>;
export const colorOf = Object.fromEntries(kinds.map((k) => [k.kind, k.color])) as Record<AtelierKind, string>;
