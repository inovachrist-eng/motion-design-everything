import type { BrandAdapterTokens } from './types.ts';

/**
 * Maps a project's BrandKit onto isolated CSS custom properties so a shared
 * component can be reused across heterogeneous projects without leaking styles.
 */
export function createBrandAdapter(tokens: BrandAdapterTokens): Record<string, string> {
  return {
    '--ms-comp-bg': tokens.primaryBg,
    '--ms-comp-fg': tokens.primaryText,
    '--ms-comp-accent': tokens.accentColor,
    '--ms-comp-radius': `${tokens.radiusPx}px`,
  };
}
