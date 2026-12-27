#!/usr/bin/env node
/**
 * Quality Engine Level 3 — Real Chromium DOM Visual Inspection.
 * Seeks a compiled scene HTML to representative timestamps and inspects real getBoundingClientRect(),
 * text overflow, broken images, and blank frames.
 */
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

function arg(name, fallback = '') {
  const idx = process.argv.indexOf(`--${name}`);
  return idx >= 0 && process.argv[idx + 1] ? process.argv[idx + 1] : fallback;
}

export async function inspectHtmlDom(
  htmlPath,
  { width = 1920, height = 1080, seekTimes = [0.5, 4.0], port = 9245, chromePath } = {},
) {
  const CHROME =
    chromePath || process.env.CHROME_PATH || 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe';
  const profileDir = fs.mkdtempSync(path.join(os.tmpdir(), 'ms-inspect-'));
  const chrome = spawn(
    CHROME,
    [
      '--headless=new',
      `--user-data-dir=${profileDir}`,
      '--no-first-run',
      '--no-default-browser-check',
      '--disable-extensions',
      '--remote-debugging-address=127.0.0.1',
      `--remote-debugging-port=${port}`,
      `--window-size=${width},${height}`,
      '--hide-scrollbars',
      '--disable-gpu-sandbox',
      '--allow-file-access-from-files',
      'about:blank',
    ],
    { stdio: 'ignore' },
  );
  try {
    if (chrome.pid) os.setPriority(chrome.pid, os.constants.priority.PRIORITY_BELOW_NORMAL);
  } catch {
    // ignore
  }

  let wsUrl = '';
  for (let i = 0; i < 80; i++) {
    try {
      const res = await fetch(`http://127.0.0.1:${port}/json`);
      const tabs = await res.json();
      const page = tabs.find((t) => t.type === 'page' && t.webSocketDebuggerUrl);
      if (page) {
        wsUrl = page.webSocketDebuggerUrl;
        break;
      }
    } catch {
      // retry
    }
    await new Promise((r) => setTimeout(r, 200));
  }
  if (!wsUrl) {
    chrome.kill();
    throw new Error(`Chrome CDP did not start on port ${port}`);
  }

  const ws = new WebSocket(wsUrl);
  await new Promise((resolve, reject) => {
    ws.addEventListener('open', resolve, { once: true });
    ws.addEventListener('error', reject, { once: true });
  });

  let msgId = 1;
  const pending = new Map();
  ws.addEventListener('message', (ev) => {
    const msg = JSON.parse(ev.data.toString());
    if (msg.id && pending.has(msg.id)) {
      const { resolve, reject } = pending.get(msg.id);
      pending.delete(msg.id);
      if (msg.error) reject(new Error(msg.error.message));
      else resolve(msg.result);
    }
  });

  const cdp = (method, params = {}) =>
    new Promise((resolve, reject) => {
      const id = msgId++;
      pending.set(id, { resolve, reject });
      ws.send(JSON.stringify({ id, method, params }));
    });

  try {
    await cdp('Page.enable');
    await cdp('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
    await cdp('Page.navigate', { url: pathToFileURL(path.resolve(htmlPath)).href });
    for (let w = 0; w < 40; w++) {
      const chk = await cdp('Runtime.evaluate', { expression: 'typeof window.seekTo === "function"' });
      if (chk.result?.value === true) break;
      await new Promise((r) => setTimeout(r, 100));
    }

    const issues = [];
    for (const t of seekTimes) {
      await cdp('Runtime.evaluate', { expression: `window.seekTo(${Number(t).toFixed(4)})` });
      const evalRes = await cdp('Runtime.evaluate', {
        returnByValue: true,
        expression: `(() => {
          const W = ${width}, H = ${height};
          const found = [];
          const nodes = Array.from(document.querySelectorAll('.art-item, .art-card, [data-node-id]'));
          let visibleCount = 0;
          for (const el of nodes) {
            const st = getComputedStyle(el);
            if (st.visibility === 'hidden' || parseFloat(st.opacity) < 0.05) continue;
            visibleCount++;
            const r = el.getBoundingClientRect();
            const id = el.getAttribute('data-node-id') || el.tagName.toLowerCase();
            if (r.right > W + 8 || r.bottom > H + 8 || r.left < -8 || r.top < -8) {
              found.push({ code: 'DOM_CLIPPED_OUTSIDE_VIEWPORT', target: id, rect: { x: Math.round(r.left), y: Math.round(r.top), w: Math.round(r.width), h: Math.round(r.height) } });
            }
            if (el.scrollHeight > el.clientHeight + 8 && st.overflow !== 'visible') {
              found.push({ code: 'TEXT_OVERFLOW_TRUNCATED', target: id, scrollH: el.scrollHeight, clientH: el.clientHeight });
            }
          }
          // Detect bounding-box collisions among sibling targetable slots
          const slotEls = Array.from(document.querySelectorAll('[data-cue-target]'));
          const slotBoxes = slotEls
            .map((el) => {
              const st = getComputedStyle(el);
              if (st.visibility === 'hidden' || parseFloat(st.opacity) < 0.1) return null;
              const r = el.getBoundingClientRect();
              if (r.width < 12 || r.height < 12) return null;
              return { el, id: el.getAttribute('data-cue-target'), r };
            })
            .filter(Boolean);
          for (let i = 0; i < slotBoxes.length; i++) {
            for (let j = i + 1; j < slotBoxes.length; j++) {
              const a = slotBoxes[i], b = slotBoxes[j];
              if (a.el.contains(b.el) || b.el.contains(a.el)) continue;
              const ox = Math.min(a.r.right, b.r.right) - Math.max(a.r.left, b.r.left);
              const oy = Math.min(a.r.bottom, b.r.bottom) - Math.max(a.r.top, b.r.top);
              if (ox > 18 && oy > 18) {
                found.push({ code: 'SLOT_BOUNDING_BOX_OVERLAP', target: a.id + ' <-> ' + b.id, overlapPx: { x: Math.round(ox), y: Math.round(oy) } });
              }
            }
          }
          for (const img of Array.from(document.querySelectorAll('img'))) {
            if (img.complete && img.naturalWidth === 0) {
              found.push({ code: 'BROKEN_IMAGE', target: img.getAttribute('src') || 'img' });
            }
          }
          if (visibleCount === 0) found.push({ code: 'ZERO_VISIBLE_ELEMENTS', target: 'stage' });
          return found;
        })()`,
      });
      for (const issue of evalRes.result?.value || []) {
        issues.push({ timeSec: t, ...issue });
      }
    }

    return { ok: issues.length === 0, checkedFrames: seekTimes.length, issues };
  } finally {
    ws.close();
    chrome.kill();
    try {
      fs.rmSync(profileDir, { recursive: true, force: true, maxRetries: 3, retryDelay: 150 });
    } catch {
      // ignore
    }
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const html = arg('html');
  const width = Number(arg('width', '1920'));
  const height = Number(arg('height', '1080'));
  const dur = Number(arg('duration', '8'));
  if (!html) {
    console.error('Usage: node scripts/inspect-dom.mjs --html <scene.html> [--width 1920] [--height 1080] [--duration 8]');
    process.exit(2);
  }
  const seekTimes = [0.6, Number((dur * 0.5).toFixed(2)), Math.max(0.8, Number((dur - 0.5).toFixed(2)))];
  inspectHtmlDom(html, { width, height, seekTimes })
    .then((report) => console.log(JSON.stringify(report)))
    .catch((err) => {
      console.error(err?.message || err);
      process.exit(1);
    });
}
