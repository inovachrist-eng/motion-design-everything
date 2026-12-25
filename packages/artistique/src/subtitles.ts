import type { TimedCue } from './types.ts';

function pad(n: number, len = 2): string {
  return String(Math.floor(Math.max(0, n))).padStart(len, '0');
}

export function formatSrtTimestamp(sec: number): string {
  const safe = Math.max(0, sec);
  const h = Math.floor(safe / 3600);
  const m = Math.floor((safe % 3600) / 60);
  const s = Math.floor(safe % 60);
  const ms = Math.round((safe - Math.floor(safe)) * 1000);
  return `${pad(h)}:${pad(m)}:${pad(s)},${pad(ms, 3)}`;
}

export function formatVttTimestamp(sec: number): string {
  return formatSrtTimestamp(sec).replace(',', '.');
}

export function generateSrt(cues: TimedCue[]): string {
  return cues
    .map(
      (c, i) =>
        `${i + 1}\n${formatSrtTimestamp(c.startSec)} --> ${formatSrtTimestamp(c.endSec)}\n${c.text.trim()}\n`,
    )
    .join('\n');
}

export function generateVtt(cues: TimedCue[]): string {
  const body = cues
    .map(
      (c) =>
        `${formatVttTimestamp(c.startSec)} --> ${formatVttTimestamp(c.endSec)}\n${c.text.trim()}\n`,
    )
    .join('\n');
  return `WEBVTT\n\n${body}`;
}
