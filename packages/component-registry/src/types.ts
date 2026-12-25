export interface BrandAdapterTokens {
  projectName: string;
  primaryBg: string;
  primaryText: string;
  accentColor: string;
  radiusPx: number;
}

export interface ComponentManifest {
  id: string;
  name: string;
  version: string;
  category: 'button' | 'hero' | 'card' | 'modal' | 'nav' | 'metric';
  props: string[];
  dependencies: string[];
  confidenceScore: number;
}

export interface NormalizedButtonProps {
  label: string;
  variant?: 'primary' | 'secondary';
  onClick?: () => void;
}
