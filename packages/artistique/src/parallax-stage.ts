/**
 * 3-Layer Editorial Parallax Backdrop Engine (`bg 0.25x` / `mid 0.65x` / `fg 1.20x`).
 * All colors come strictly from `ResolvedColorTokens` (zero hardcoded hex strings).
 */
import type { ResolvedColorTokens } from './tokens-resolver.ts';
import type { CharacterRigSpec } from './types.ts';

export function renderParallaxBackdropHtml(
  backdrop: CharacterRigSpec['backdrop'],
  tokens: ResolvedColorTokens,
): string {
  const mode = backdrop || 'washi-editorial';
  if (mode === 'studio-warm') {
    return `<div class="art-parallax-stage absolute inset-0 overflow-hidden pointer-events-none" data-parallax-mode="studio-warm">
      <svg class="art-px-layer absolute inset-0 w-full h-full" data-depth="0.25" viewBox="0 0 680 560" preserveAspectRatio="xMidYMid slice">
        <rect width="680" height="560" fill="${tokens.surfaceDark}" />
        <circle cx="150" cy="240" r="190" fill="${tokens.warning}" opacity="0.14" />
        <circle cx="520" cy="180" r="170" fill="${tokens.accent}" opacity="0.16" />
      </svg>
      <svg class="art-px-layer absolute inset-0 w-full h-full" data-depth="0.65" viewBox="0 0 680 560" preserveAspectRatio="xMidYMid slice">
        <rect x="42" y="108" width="180" height="12" rx="4" fill="${tokens.inkMuted}" opacity="0.45" />
        <rect x="58" y="60" width="28" height="48" rx="4" fill="${tokens.warning}" opacity="0.65" />
        <rect x="96" y="72" width="24" height="36" rx="4" fill="${tokens.secondary}" opacity="0.72" />
        <rect x="132" y="54" width="42" height="54" rx="6" fill="${tokens.inkMuted}" opacity="0.55" />
        <polyline points="370,330 445,215 495,288 595,90" fill="none" stroke="${tokens.accent}" stroke-width="11" stroke-linecap="round" stroke-linejoin="round" opacity="0.92" />
        <polyline points="370,330 445,215 495,288 595,90" fill="none" stroke="${tokens.warning}" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round" />
      </svg>
      <svg class="art-px-layer absolute inset-0 w-full h-full" data-depth="1.20" viewBox="0 0 680 560" preserveAspectRatio="xMidYMid slice">
        <rect x="0" y="470" width="680" height="90" fill="${tokens.ink}" opacity="0.55" />
        <rect x="510" y="388" width="12" height="96" rx="5" fill="${tokens.ink}" />
        <rect x="494" y="362" width="44" height="56" rx="20" fill="${tokens.surfaceDark}" stroke="${tokens.warning}" stroke-width="2.2" />
      </svg>
    </div>`;
  }

  if (mode === 'tokyo-office') {
    return `<div class="art-parallax-stage absolute inset-0 overflow-hidden pointer-events-none" data-parallax-mode="tokyo-office">
      <svg class="art-px-layer absolute inset-0 w-full h-full" data-depth="0.25" viewBox="0 0 680 560" preserveAspectRatio="xMidYMid slice">
        <rect width="680" height="560" fill="${tokens.canvas}" />
        <circle cx="490" cy="140" r="72" fill="${tokens.warning}" opacity="0.32" />
      </svg>
      <svg class="art-px-layer absolute inset-0 w-full h-full" data-depth="0.65" viewBox="0 0 680 560" preserveAspectRatio="xMidYMid slice">
        <rect x="40" y="36" width="600" height="380" rx="14" fill="${tokens.surface}" stroke="${tokens.secondary}" stroke-width="4" />
        <rect x="92" y="168" width="70" height="246" fill="${tokens.secondary}" opacity="0.25" />
        <rect x="176" y="122" width="88" height="292" fill="${tokens.secondary}" opacity="0.36" />
        <rect x="282" y="188" width="76" height="226" fill="${tokens.secondary}" opacity="0.22" />
        <rect x="380" y="96" width="58" height="318" fill="${tokens.accent}" opacity="0.26" />
        <rect x="460" y="152" width="96" height="262" fill="${tokens.secondary}" opacity="0.32" />
        <line x1="340" y1="36" x2="340" y2="416" stroke="${tokens.secondary}" stroke-width="3.5" opacity="0.6" />
      </svg>
      <svg class="art-px-layer absolute inset-0 w-full h-full" data-depth="1.20" viewBox="0 0 680 560" preserveAspectRatio="xMidYMid slice">
        <rect x="0" y="424" width="680" height="136" fill="${tokens.connector}" opacity="0.35" />
        <line x1="0" y1="424" x2="680" y2="424" stroke="${tokens.ink}" stroke-width="2.2" opacity="0.3" />
      </svg>
    </div>`;
  }

  if (mode === 'tokyo-skyline') {
    return `<div class="art-parallax-stage absolute inset-0 overflow-hidden pointer-events-none" data-parallax-mode="tokyo-skyline">
      <svg class="art-px-layer absolute inset-0 w-full h-full" data-depth="0.25" viewBox="0 0 680 560" preserveAspectRatio="xMidYMid slice">
        <rect width="680" height="560" fill="${tokens.surfaceDark}" />
        <circle cx="500" cy="140" r="82" fill="${tokens.accent}" opacity="0.88" />
      </svg>
      <svg class="art-px-layer absolute inset-0 w-full h-full" data-depth="0.65" viewBox="0 0 680 560" preserveAspectRatio="xMidYMid slice">
        <rect x="64" y="290" width="76" height="270" fill="${tokens.secondary}" opacity="0.55" />
        <rect x="160" y="230" width="84" height="330" fill="${tokens.secondary}" opacity="0.72" />
        <polygon points="325,70 347,70 368,560 304,560" fill="${tokens.secondary}" />
        <rect x="319" y="160" width="34" height="18" rx="4" fill="${tokens.warning}" />
        <rect x="424" y="260" width="94" height="300" fill="${tokens.secondary}" opacity="0.6" />
      </svg>
      <svg class="art-px-layer absolute inset-0 w-full h-full" data-depth="1.20" viewBox="0 0 680 560" preserveAspectRatio="xMidYMid slice">
        <rect x="0" y="476" width="680" height="84" fill="${tokens.ink}" opacity="0.5" />
      </svg>
    </div>`;
  }

  // washi-editorial (inspired by clean editorial city + sun silhouette)
  return `<div class="art-parallax-stage absolute inset-0 overflow-hidden pointer-events-none" data-parallax-mode="washi-editorial">
    <svg class="art-px-layer absolute inset-0 w-full h-full" data-depth="0.25" viewBox="0 0 680 560" preserveAspectRatio="xMidYMid slice">
      <rect width="680" height="560" fill="${tokens.surface}" />
      <circle cx="485" cy="138" r="78" fill="${tokens.warning}" opacity="0.28" />
      <ellipse cx="140" cy="108" rx="54" ry="18" fill="${tokens.canvas}" />
      <ellipse cx="560" cy="210" rx="48" ry="15" fill="${tokens.canvas}" />
    </svg>
    <svg class="art-px-layer absolute inset-0 w-full h-full" data-depth="0.65" viewBox="0 0 680 560" preserveAspectRatio="xMidYMid slice">
      <rect x="74" y="210" width="68" height="230" rx="4" fill="${tokens.secondary}" opacity="0.16" stroke="${tokens.ink}" stroke-width="1.4" stroke-opacity="0.18" />
      <rect x="162" y="168" width="84" height="272" rx="4" fill="${tokens.accent}" opacity="0.14" stroke="${tokens.ink}" stroke-width="1.4" stroke-opacity="0.18" />
      <rect x="424" y="198" width="76" height="242" rx="4" fill="${tokens.secondary}" opacity="0.18" stroke="${tokens.ink}" stroke-width="1.4" stroke-opacity="0.18" />
      <rect x="520" y="246" width="66" height="194" rx="4" fill="${tokens.warning}" opacity="0.16" stroke="${tokens.ink}" stroke-width="1.4" stroke-opacity="0.18" />
      <circle cx="485" cy="138" r="54" fill="none" stroke="${tokens.accent}" stroke-width="2" opacity="0.3" />
    </svg>
    <svg class="art-px-layer absolute inset-0 w-full h-full" data-depth="1.20" viewBox="0 0 680 560" preserveAspectRatio="xMidYMid slice">
      <line x1="0" y1="440" x2="680" y2="440" stroke="${tokens.connector}" stroke-width="3" />
      <path d="M 38 440 Q 70 400 102 440 Z" fill="${tokens.warning}" opacity="0.4" />
      <path d="M 566 440 Q 604 396 644 440 Z" fill="${tokens.secondary}" opacity="0.35" />
    </svg>
  </div>`;
}

export function buildParallaxRuntimeJs(durationSec: number, cameraMove?: string): string {
  const dur = Math.max(0.2, durationSec).toFixed(4);
  const cam = JSON.stringify(cameraMove || 'zoom-in');
  return `
const mdePxDur = ${dur};
const mdePxCam = ${cam};
function updateParallaxStage(t) {
  const layers = document.querySelectorAll('.art-parallax-stage .art-px-layer');
  if (!layers.length) return;
  const p = Math.max(0, Math.min(1, t / mdePxDur));
  const dir = mdePxCam === 'pan-right' ? 1 : mdePxCam === 'pan-left' ? -1 : 0;
  const baseX = dir !== 0 ? dir * (p - 0.5) * 34 : Math.sin(t * 0.45) * 14;
  const baseY = Math.cos(t * 0.35) * 5;
  const zoom = 1 + p * 0.035;
  layers.forEach((el) => {
    const depth = Number(el.getAttribute('data-depth') || 0.5);
    const tx = (baseX * depth).toFixed(2);
    const ty = (baseY * depth).toFixed(2);
    const sc = (1 + (zoom - 1) * depth).toFixed(4);
    el.style.transform = 'translate3d(' + tx + 'px,' + ty + 'px,0) scale(' + sc + ')';
  });
}`;
}
