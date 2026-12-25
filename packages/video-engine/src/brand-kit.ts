export interface BrandKitTokens {
  primaryColor: string;
  accentColor: string;
  backgroundColor: string;
  textColor: string;
  fontFamily: string;
}

export const DEFAULT_BRAND_KIT: BrandKitTokens = {
  primaryColor: '#090A0D',
  accentColor: '#3B82F6',
  backgroundColor: '#111318',
  textColor: '#F3F4F6',
  fontFamily: 'system-ui, sans-serif',
};

export function brandKitToCssVars(tokens: BrandKitTokens): Record<string, string> {
  return {
    '--ms-brand-primary': tokens.primaryColor,
    '--ms-brand-accent': tokens.accentColor,
    '--ms-brand-bg': tokens.backgroundColor,
    '--ms-brand-text': tokens.textColor,
    '--ms-brand-font': tokens.fontFamily,
  };
}
