import { AudioLines, BookOpen, Component, Image, Layers, Palette, SquareTerminal, Lightbulb, type LucideIcon } from 'lucide-react';
import type { AtelierKind } from '@services/api/types/AtelierKind';

/** In the order they stand around the network. */
export const kinds: { kind: AtelierKind; Icon: LucideIcon }[] = [
  { kind: 'composant', Icon: Component },
  { kind: 'style', Icon: Palette },
  { kind: 'image', Icon: Image },
  { kind: 'son', Icon: AudioLines },
  { kind: 'lecon', Icon: Lightbulb },
  { kind: 'skill', Icon: BookOpen },
  { kind: 'script', Icon: SquareTerminal },
  { kind: 'modele', Icon: Layers },
];
export const iconOf = Object.fromEntries(kinds.map((k) => [k.kind, k.Icon])) as Record<AtelierKind, LucideIcon>;
