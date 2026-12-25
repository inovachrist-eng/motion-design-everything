export type RenderProfileId = 'draft' | 'preview' | 'production' | 'high_quality';

export interface RenderProfileSpec {
  id: RenderProfileId;
  scale: number;
  crf: number;
  preset: string;
}

export const RENDER_PROFILES: Record<RenderProfileId, RenderProfileSpec> = {
  draft: { id: 'draft', scale: 0.5, crf: 28, preset: 'ultrafast' },
  preview: { id: 'preview', scale: 0.75, crf: 23, preset: 'veryfast' },
  production: { id: 'production', scale: 1.0, crf: 18, preset: 'medium' },
  high_quality: { id: 'high_quality', scale: 1.0, crf: 14, preset: 'slow' },
};
