export interface RenderRequest {
  jobId: string;
  videoId: string;
  versionNumber: number;
  profile: 'draft' | 'preview' | 'production' | 'high_quality';
  fps: number;
  width: number;
  height: number;
  outputPath: string;
}

export interface RenderProgressEvent {
  type: 'progress';
  jobId: string;
  progressPct: number;
}

export interface RenderResult {
  type: 'completed' | 'failed';
  jobId: string;
  outputPath?: string;
  error?: string;
}

export const WORKER_NAME = '@motion-studio/render-worker';
