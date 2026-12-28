import { AudioLines, BookOpen, Component, Image, Layers, Lightbulb, Palette, SquareTerminal, type LucideIcon } from 'lucide-react';
import type { AtelierKind } from '@services/api/types/AtelierKind';

/** The sign says the kind. Colour is kept for something else: the film a thing comes from. */
export const kinds: { kind: AtelierKind; Icon: LucideIcon }[] = [
  { kind: 'composant', Icon: Component },
  { kind: 'script', Icon: SquareTerminal },
  { kind: 'lecon', Icon: Lightbulb },
  { kind: 'style', Icon: Palette },
  { kind: 'image', Icon: Image },
  { kind: 'son', Icon: AudioLines },
  { kind: 'skill', Icon: BookOpen },
  { kind: 'modele', Icon: Layers },
];
export const iconOf = Object.fromEntries(kinds.map((k) => [k.kind, k.Icon])) as Record<AtelierKind, LucideIcon>;
