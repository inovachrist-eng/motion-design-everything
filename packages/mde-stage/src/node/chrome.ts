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

/** The Chrome for every engine and script. `CHROME_PATH` wins, then the fetched one, then the one of this computer. */
export function findChrome(): string {
  return process.env.CHROME_PATH || fetched() || USUAL.find((p) => fs.existsSync(p)) || USUAL[0]!;
}
