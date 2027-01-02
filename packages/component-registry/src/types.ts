export interface BrandAdapterTokens {
  projectName: string;
  primaryBg: string;
  primaryText: string;
  accentColor: string;
  radiusPx: number;
}

export type ComponentFamily = 'visual' | 'motion' | 'storytelling' | 'production';

export interface ComponentPropertySchema {
  type: 'string' | 'number' | 'boolean' | 'array' | 'object';
  required?: boolean;
  default?: unknown;
  description: string;
  enum?: string[];
}

export interface ComponentDescriptor {
  id: string;
  version: string;
  name: string;
  family: ComponentFamily;
  category: 'button' | 'hero' | 'card' | 'modal' | 'nav' | 'metric' | 'text' | 'media' | 'code' | 'chart' | 'browser' | 'story';
  description: string;
  capabilities: string[];
  properties: Record<string, ComponentPropertySchema>;
  constraints: string[];
  animations: string[];
  dependencies: string[];
  examples: Array<{ title: string; config: Record<string, unknown> }>;
  limitations: string[];
  confidenceScore: number;
}

/** Legacy alias kept for backward compatibility */
export interface ComponentManifest {
  id: string;
  name: string;
  version: string;
  category: string;
  props: string[];
  dependencies: string[];
  confidenceScore: number;
}

export interface NormalizedButtonProps {
  label: string;
  variant?: 'primary' | 'secondary';
  onClick?: () => void;
}
