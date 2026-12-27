import fs from 'node:fs';

const USUAL = [
  'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe',
  '/usr/bin/google-chrome',
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
];

/** The Chrome of this computer, for every engine and script. `CHROME_PATH` wins. */
export function findChrome(): string {
  return process.env.CHROME_PATH || USUAL.find((p) => fs.existsSync(p)) || USUAL[0]!;
}
