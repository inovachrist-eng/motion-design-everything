/**
 * Fetches real CC0 / Public Domain / CC BY audio assets via `packages/mde-web` (Openverse / Wikimedia Commons).
 * ZERO atelier sounds are used or referenced.
 */
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { downloadMedia, searchMedia } from '../../packages/mde-web/src/index.ts';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const SONS_DIR = path.join(HERE, 'sons');
const MS_AUDIO = path.resolve(HERE, '../../target/release/ms-audio.exe');
fs.mkdirSync(SONS_DIR, { recursive: true });

const fits = (lic) => lic === 'CC0' || lic === 'Public domain' || /^CC BY \d/.test(lic);

const NEEDS = [
  { key: 'keyboard-click', query: 'mechanical keyboard click', maxSec: 6 },
  { key: 'whoosh-impact', query: 'whoosh impact hit', maxSec: 6 },
  { key: 'domino-clatter', query: 'wood click', maxSec: 12 },
  { key: 'space-synth', query: 'synth pad', maxSec: 40 },
  { key: 'flute-fife', query: 'flute note', maxSec: 30 },
  { key: 'ui-blip', query: 'ui blip beep click', maxSec: 4 },
  { key: 'final-chord', query: 'piano chord', maxSec: 20 },
  { key: 'music-groove', query: 'electronic beat', minSec: 8, maxSec: 240 },
];

const manifest = [];

for (const need of NEEDS) {
  const wavPath = path.join(SONS_DIR, `${need.key}.wav`);
  const cardPath = path.join(SONS_DIR, `${need.key}.media.json`);
  if (fs.existsSync(wavPath) && fs.existsSync(cardPath)) {
    const card = JSON.parse(fs.readFileSync(cardPath, 'utf8'));
    manifest.push({ key: need.key, file: `${need.key}.wav`, cached: true, ...card });
    console.log(`[cached] ${need.key}: ${card.title} (${card.license})`);
    continue;
  }
  console.log(`[search] ${need.key}: "${need.query}"...`);
  const res = await searchMedia(need.query, { kind: 'audio', limit: 16 });
  if (res.problems.length) {
    console.log(`  problems: ${res.problems.join(' | ')}`);
  }
  const candidates = res.items
    .filter((it) => fits(it.license))
    .filter((it) => {
      const d = it.durationSec;
      if (need.minSec && d !== undefined && d < need.minSec) return false;
      if (need.maxSec && d !== undefined && d > need.maxSec) return false;
      return true;
    })
    .sort((a, b) => Number(b.license === 'CC0') - Number(a.license === 'CC0') || (a.durationSec ?? 99) - (b.durationSec ?? 99));

  let got = null;
  for (const cand of candidates.slice(0, 4)) {
    try {
      const dl = await downloadMedia(cand.id, { outDir: SONS_DIR, name: `${need.key}-raw`, maxMB: 20 });
      if (!fits(dl.license)) {
        fs.rmSync(dl.file, { force: true });
        fs.rmSync(dl.card, { force: true });
        continue;
      }
      const ff = spawnSync('ffmpeg', [
        '-v', 'error', '-y', '-protocol_whitelist', 'file', '-i', dl.file,
        '-vn', '-ac', '2', '-ar', '48000', '-c:a', 'pcm_s16le', wavPath,
      ], { encoding: 'utf8', timeout: 60_000 });
      if (ff.status !== 0 || !fs.existsSync(wavPath)) {
        fs.rmSync(dl.file, { force: true });
        fs.rmSync(dl.card, { force: true });
        continue;
      }
      if (dl.file !== wavPath) fs.rmSync(dl.file, { force: true });
      fs.renameSync(dl.card, cardPath);
      const card = JSON.parse(fs.readFileSync(cardPath, 'utf8'));
      const durOut = spawnSync('ffprobe', ['-v', 'error', '-show_entries', 'format=duration', '-of', 'csv=p=0', wavPath], { encoding: 'utf8' });
      const durationSec = Number(durOut.stdout.trim()) || cand.durationSec || 0;
      let analysis = null;
      if (fs.existsSync(MS_AUDIO)) {
        const an = spawnSync(MS_AUDIO, ['analyze', '--input', wavPath], { encoding: 'utf8', timeout: 30_000 });
        if (an.status === 0) {
          try { analysis = JSON.parse(an.stdout.trim()); } catch { /* ignore */ }
        }
      }
      got = { key: need.key, file: `${need.key}.wav`, id: cand.id, durationSec: Number(durationSec.toFixed(3)), analysis, ...card };
      console.log(`  [OK] ${need.key} <- ${cand.id} (${dl.license}, ${durationSec.toFixed(2)}s)`);
      break;
    } catch (e) {
      console.log(`  [skip] ${cand.id}: ${e.message}`);
    }
  }
  if (!got) {
    console.log(`  [MISS] ${need.key}`);
    manifest.push({ key: need.key, missing: true, query: need.query });
  } else {
    manifest.push(got);
  }
}

fs.writeFileSync(path.join(SONS_DIR, 'MANIFEST.json'), JSON.stringify(manifest, null, 2) + '\n', 'utf8');
console.log(`Done: ${manifest.filter((m) => !m.missing).length}/${NEEDS.length} sounds fetched via packages/mde-web.`);
