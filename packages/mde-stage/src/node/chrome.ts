import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const USUAL = [
  'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe',
  '/usr/bin/google-chrome',
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
];

/** The browser `scripts/get-browser.mjs` fetched, in the data folder of Motion Studio. */
function fetched(): string | undefined {
  const data = process.platform === 'win32' ? process.env.LOCALAPPDATA : (process.env.XDG_DATA_HOME ?? path.join(os.homedir(), '.local', 'share'));
  const dir = path.join(data ?? '', 'MotionStudio', 'navigateur');
  try { return [path.join(dir, fs.readFileSync(path.join(dir, 'chemin.txt'), 'utf8').trim())].find((p) => fs.existsSync(p)); } catch { return undefined; }
}

/** The light browser of Playwright, when a developer has it: the same as the fetched one, newest first. */
function light(): string | undefined {
  const dir = path.join(process.env.LOCALAPPDATA ?? '', 'ms-playwright');
  if (process.platform !== 'win32' || !fs.existsSync(dir)) return undefined;
  return fs.readdirSync(dir).filter((d) => d.startsWith('chromium_headless_shell-')).sort((a, b) => Number(b.split('-')[1]) - Number(a.split('-')[1]))
    .map((d) => path.join(dir, d, 'chrome-headless-shell-win64', 'chrome-headless-shell.exe')).find((p) => fs.existsSync(p));
}

/** On Windows the light browser draws without the graphics card unless told so: 355 ms a picture instead of 61, measured. */
export const drawingFlags = (chrome: string): string[] => (process.platform === 'win32' && /headless-shell/i.test(chrome) ? ['--enable-gpu', '--use-angle=d3d11'] : []);

/** The Chrome for every engine and script. `CHROME_PATH` wins, then a light one (40 % less memory than Chrome, measured), then the one of this computer. */
export function findChrome(): string {
  return process.env.CHROME_PATH || fetched() || light() || USUAL.find((p) => fs.existsSync(p)) || USUAL[0]!;
}
