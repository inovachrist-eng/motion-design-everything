/** Same shape as TimedCue; declared here so that v8 can use this file without the v5 types. */
interface Cue { text: string; startSec: number; endSec: number }

function pad(n: number, len = 2): string {
  return String(Math.floor(Math.max(0, n))).padStart(len, '0');
}

export function formatSrtTimestamp(sec: number): string {
  // Round once, in milliseconds: rounding the fraction alone could print ",1000".
  const total = Math.round(Math.max(0, sec) * 1000);
  const h = Math.floor(total / 3_600_000);
  const m = Math.floor((total % 3_600_000) / 60_000);
  const s = Math.floor((total % 60_000) / 1000);
  const ms = total % 1000;
  return `${pad(h)}:${pad(m)}:${pad(s)},${pad(ms, 3)}`;
}

export function formatVttTimestamp(sec: number): string {
  return formatSrtTimestamp(sec).replace(',', '.');
}

export function generateSrt(cues: Cue[]): string {
  return cues
    .map(
      (c, i) =>
        `${i + 1}\n${formatSrtTimestamp(c.startSec)} --> ${formatSrtTimestamp(c.endSec)}\n${c.text.trim()}\n`,
    )
    .join('\n');
}

export function generateVtt(cues: Cue[]): string {
  const body = cues
    .map(
      (c) =>
        `${formatVttTimestamp(c.startSec)} --> ${formatVttTimestamp(c.endSec)}\n${c.text.trim()}\n`,
    )
    .join('\n');
  return `WEBVTT\n\n${body}`;
}
