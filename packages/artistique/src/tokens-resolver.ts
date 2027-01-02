/**
 * Strict semantic color token resolver for MDE v6.4.
 * Maps role names (`accent`, `secondary`, `ink`, `warning`, `success`, etc.)
 * to concrete hex colors sourced from `tokens.mde.json`, eliminating hardcoded
 * hex strings inside storyboards and layout components.
 */
import type { ArtistiqueMood, PaletteOverrideSpec, TokenColorRole } from './types.ts';

export interface ResolvedColorTokens {
  canvas: string;
  surface: string;
  surfaceDark: string;
  ink: string;
  inkMuted: string;
  inkOnDark: string;
  accent: string;
  secondary: string;
  success: string;
  warning: string;
  danger: string;
  connector: string;
}

const TOKEN_ROLES = new Set<TokenColorRole>([
  'canvas',
  'surface',
  'surfaceDark',
  'ink',
  'inkMuted',
  'inkOnDark',
  'accent',
  'secondary',
  'success',
  'warning',
  'danger',
  'connector',
]);

export function buildResolvedTokens(
  palette?: PaletteOverrideSpec,
  mood?: ArtistiqueMood,
): ResolvedColorTokens {
  const isDarkEditorial = mood === 'dark-editorial';
  const isWarmEditorial = mood === 'warm-editorial';
  const isDark =
    isDarkEditorial || mood === 'dark-studio' || mood === 'oxide-rust' || mood === 'midnight-blue';
  const isMapper = mood === 'mapper-editorial';
  const base: ResolvedColorTokens = isDarkEditorial
    ? {
        canvas: palette?.cardDark || '#11151E',
        surface: '#1A202E',
        surfaceDark: '#0B0E16',
        ink: palette?.inkOnDark || '#F4EFE6',
        inkMuted: '#C9C3B8',
        inkOnDark: palette?.inkOnDark || '#F4EFE6',
        accent: palette?.accent ? '#E0503B' : '#E0503B',
        secondary: '#6B93C0',
        success: '#4ADE80',
        warning: '#E0B25A',
        danger: '#F87171',
        connector: '#475569',
      }
    : isWarmEditorial
      ? {
          canvas: '#ECE3D3',
          surface: '#FAF5EB',
          surfaceDark: palette?.cardDark || '#1A1714',
          ink: '#1A1714',
          inkMuted: '#464039',
          inkOnDark: '#FAF5EB',
          accent: palette?.accent || '#C83E2B',
          secondary: palette?.secondary || '#2C4A6E',
          success: palette?.success || '#3D6B59',
          warning: palette?.amber || '#B88A44',
          danger: palette?.danger || '#C83E2B',
          connector: '#B8AFA0',
        }
      : isDark
    ? {
        canvas: '#0B0F17',
        surface: '#141B29',
        surfaceDark: '#070A10',
        ink: '#F4F6FA',
        inkMuted: '#A8B3C5',
        inkOnDark: '#F4F6FA',
        accent: '#E85D22',
        secondary: '#38BDF8',
        success: '#34D399',
        warning: '#FBBF24',
        danger: '#F87171',
        connector: '#475569',
      }
    : isMapper
      ? {
          canvas: '#F5F5F6',
          surface: '#FFFFFF',
          surfaceDark: '#0A0A0B',
          ink: '#0A0A0B',
          inkMuted: '#5C5C62',
          inkOnDark: '#F5F5F6',
          accent: '#2563EB',
          secondary: '#18181B',
          success: '#229A52',
          warning: '#D99B26',
          danger: '#DC2626',
          connector: '#A1A1AA',
        }
      : {
          canvas: '#FAF7F2',
          surface: '#FFFFFF',
          surfaceDark: '#1A1918',
          ink: '#141413',
          inkMuted: '#57534E',
          inkOnDark: '#F5F2EB',
          accent: '#E85D22',
          secondary: '#2C4A6E',
          success: '#229A52',
          warning: '#D99B26',
          danger: '#DC2626',
          connector: '#A8A29E',
        };

  if (!palette) return base;
  // Dramatic dark-editorial / warm-editorial moods MUST stay visually distinct even when tokens.mde.json specifies a light paper canvas.
  if (isDarkEditorial || isWarmEditorial) {
    return base;
  }
  return {
    canvas: palette.canvas || base.canvas,
    surface: palette.cardLight || base.surface,
    surfaceDark: palette.cardDark || base.surfaceDark,
    ink: palette.ink || base.ink,
    inkMuted: palette.muted || base.inkMuted,
    inkOnDark: palette.inkOnDark || base.inkOnDark,
    accent: palette.accent || base.accent,
    secondary: palette.secondary || base.secondary,
    success: palette.success || base.success,
    warning: palette.amber || base.warning,
    danger: palette.danger || base.danger,
    connector: palette.connector || base.connector,
  };
}

export function resolveTokenColor(
  roleOrHex: string | undefined,
  tokens: ResolvedColorTokens,
  fallbackRole: TokenColorRole,
): string {
  if (!roleOrHex) return tokens[fallbackRole];
  const trimmed = roleOrHex.trim();
  if (TOKEN_ROLES.has(trimmed as TokenColorRole)) {
    return tokens[trimmed as TokenColorRole];
  }
  if (/^#[0-9a-fA-F]{3,8}$/.test(trimmed)) {
    return trimmed;
  }
  return tokens[fallbackRole];
}
