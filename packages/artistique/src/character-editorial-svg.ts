/**
 * Editorial Flat Vector v3 Character Renderer.
 * Inspired by modern editorial illustration: crisp ink outlines, 3/4 expressive faces
 * (ear, nose bridge, curved eyebrows, blush, neck shadow), structured hair (`wavy-bun`,
 * `wavy`, `bob`, `short`, `parted`), tailored outfits (`blazer-checked`, `denim-jacket`,
 * `blazer-tie`, `turtleneck`, `shirt`), 2-segment articulated arms with hands & props
 * (`mic`, `coffee`, `phone`, `tablet`, `camera`, `clapper`), and tapered pants + sneakers.
 */
import { resolveTokenColor, type ResolvedColorTokens } from './tokens-resolver.ts';
import type { CharacterPose, CharacterRigSpec, DialogueTurnSpec } from './types.ts';

function esc(s: unknown): string {
  return String(s ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

export interface TurnWindow {
  speaker: string;
  startSec: number;
  endSec: number;
  pose?: CharacterPose;
}

/**
 * Estimates per-turn speaker windows inside a dialogue scene so only the active
 * speaker animates their mouth and receives spotlight/pose changes.
 */
export function buildDialogueTurnWindows(
  turns: DialogueTurnSpec[] | undefined,
  totalDurationSec: number,
  leadInSec = 0.35,
): TurnWindow[] {
  if (!turns?.length) return [];
  const spokenTurns = turns.filter((t) => String(t.text || '').trim().length > 0);
  if (!spokenTurns.length) return [];
  const weights = spokenTurns.map((t) =>
    Math.max(1, String(t.text || '').trim().split(/\s+/).filter(Boolean).length),
  );
  const sumW = weights.reduce((a, b) => a + b, 0);
  const usable = Math.max(1.0, totalDurationSec - leadInSec - 0.35);
  let cursor = leadInSec;
  return spokenTurns.map((t, i) => {
    const share = (weights[i] / sumW) * usable;
    const win: TurnWindow = {
      speaker: t.speaker,
      startSec: Number(cursor.toFixed(3)),
      endSec: Number((cursor + share).toFixed(3)),
      pose: t.pose,
    };
    cursor += share;
    return win;
  });
}

function renderPropSvg(
  prop: CharacterRigSpec['prop'],
  tokens: ResolvedColorTokens,
  ink: string,
): string {
  if (!prop || prop === 'none') return '';
  if (prop === 'coffee') {
    return `<g transform="translate(8, -12)">
      <path d="M -11 0 L -8 24 Q 0 27 8 24 L 11 0 Z" fill="${tokens.surface}" stroke="${ink}" stroke-width="2.2" />
      <rect x="-10" y="6" width="20" height="10" fill="${tokens.warning}" stroke="${ink}" stroke-width="1.8" />
      <rect x="-13" y="-4" width="26" height="6" rx="3" fill="${tokens.accent}" stroke="${ink}" stroke-width="2" />
    </g>`;
  }
  if (prop === 'phone') {
    return `<g transform="translate(4, -18) rotate(-18)">
      <rect x="-9" y="-16" width="18" height="32" rx="4" fill="${tokens.surfaceDark}" stroke="${ink}" stroke-width="2.2" />
      <rect x="-6" y="-11" width="12" height="20" rx="2" fill="${tokens.secondary}" opacity="0.85" />
      <circle cx="0" cy="12" r="1.6" fill="${tokens.surface}" />
    </g>`;
  }
  if (prop === 'mic') {
    return `<g transform="translate(10, -24) rotate(12)">
      <rect x="-4" y="0" width="8" height="28" rx="3" fill="${tokens.surfaceDark}" stroke="${ink}" stroke-width="2" />
      <rect x="-9" y="-18" width="18" height="20" rx="9" fill="${tokens.inkMuted}" stroke="${ink}" stroke-width="2.2" />
      <line x1="-8" y1="-10" x2="8" y2="-10" stroke="${tokens.surface}" stroke-width="1.6" />
      <line x1="-8" y1="-5" x2="8" y2="-5" stroke="${tokens.surface}" stroke-width="1.6" />
    </g>`;
  }
  if (prop === 'tablet') {
    return `<g transform="translate(6, -12) rotate(-10)">
      <rect x="-18" y="-22" width="36" height="44" rx="5" fill="${tokens.surface}" stroke="${ink}" stroke-width="2.4" />
      <rect x="-13" y="-15" width="26" height="6" rx="2" fill="${tokens.accent}" />
      <rect x="-13" y="-4" width="26" height="4" rx="1" fill="${tokens.connector}" />
      <rect x="-13" y="4" width="18" height="4" rx="1" fill="${tokens.connector}" />
      <rect x="-13" y="12" width="22" height="4" rx="1" fill="${tokens.secondary}" />
    </g>`;
  }
  if (prop === 'camera') {
    return `<g transform="translate(14, -14)">
      <rect x="-20" y="-14" width="38" height="26" rx="5" fill="${tokens.secondary}" stroke="${ink}" stroke-width="2.4" />
      <polygon points="18,-8 32,-16 32,12 18,4" fill="${tokens.surfaceDark}" stroke="${ink}" stroke-width="2.2" />
      <rect x="-14" y="4" width="22" height="6" rx="2" fill="${tokens.warning}" stroke="${ink}" stroke-width="1.6" />
      <circle cx="0" cy="-2" r="5" fill="${tokens.surface}" stroke="${ink}" stroke-width="1.8" />
    </g>`;
  }
  if (prop === 'clapper') {
    return `<g transform="translate(8, -14) rotate(-8)">
      <rect x="-20" y="-6" width="40" height="26" rx="3" fill="${tokens.secondary}" stroke="${ink}" stroke-width="2.2" />
      <rect x="-20" y="-16" width="40" height="10" rx="2" fill="${tokens.warning}" stroke="${ink}" stroke-width="2.2" transform="rotate(-14 -20 -6)" />
      <line x1="-12" y1="6" x2="12" y2="6" stroke="${tokens.surface}" stroke-width="2" />
      <line x1="-12" y1="13" x2="12" y2="13" stroke="${tokens.surface}" stroke-width="2" />
    </g>`;
  }
  return '';
}

export function renderEditorialCharacterSvg(
  rig: CharacterRigSpec,
  prefix: string,
  widthPx: number,
  heightPx: number,
  tokens: ResolvedColorTokens,
  opts?: { propOverride?: CharacterRigSpec['prop']; flipped?: boolean },
): string {
  const ink = tokens.ink;
  const skin = esc(rig.appearance?.skinColor || rig.skinColor || '#F2C09E');
  const hair = esc(rig.appearance?.hairColor || rig.hairColor || '#1C1917');
  const jacket = esc(resolveTokenColor(rig.appearance?.paletteRole || rig.paletteRole || rig.primaryColor, tokens, 'secondary'));
  const pants = esc(resolveTokenColor(rig.appearance?.secondaryRole || rig.secondaryRole || rig.secondaryColor, tokens, 'surfaceDark'));
  const accent = esc(resolveTokenColor(rig.appearance?.accentRole || rig.accentRole || rig.accentColor, tokens, 'accent'));
  const shoe = esc(tokens.warning);
  const shirtFill = esc(tokens.surface);
  const hairStyle = rig.appearance?.hairStyle || rig.hairStyle || 'short';
  const glasses = rig.appearance?.glasses || rig.glasses || 'none';
  const outfit = rig.appearance?.outfit || rig.outfit || 'blazer-checked';
  const prop = opts?.propOverride ?? rig.appearance?.prop ?? rig.prop ?? 'none';
  const hasBeard = rig.appearance?.beard ?? rig.beard ?? false;
  const patId = `${prefix}-plaid`;

  const backHair =
    hairStyle === 'wavy-bun'
      ? `<circle cx="152" cy="54" r="21" fill="${hair}" stroke="${ink}" stroke-width="2.6" />
         <path d="M 136 92 C 118 118, 114 148, 128 164 C 148 158, 158 140, 162 118 Z" fill="${hair}" stroke="${ink}" stroke-width="2.6" stroke-linejoin="round" />`
      : hairStyle === 'wavy'
        ? `<path d="M 134 94 C 116 132, 120 186, 138 202 L 218 198 C 232 178, 234 128, 218 94 C 206 54, 146 54, 134 94 Z" fill="${hair}" stroke="${ink}" stroke-width="2.6" stroke-linejoin="round" />`
        : hairStyle === 'bob'
          ? `<path d="M 136 92 C 128 134, 132 162, 146 168 L 214 166 C 228 158, 230 128, 222 92 C 212 56, 148 56, 136 92 Z" fill="${hair}" stroke="${ink}" stroke-width="2.6" stroke-linejoin="round" />`
          : '';

  const frontHair =
    hairStyle === 'wavy-bun' || hairStyle === 'bob'
      ? `<path d="M 146 96 C 146 66, 210 62, 216 94 C 200 78, 174 78, 146 96 Z" fill="${hair}" stroke="${ink}" stroke-width="2.4" stroke-linejoin="round" />`
      : hairStyle === 'wavy'
        ? `<path d="M 144 96 C 146 62, 214 60, 218 98 C 200 76, 172 78, 144 96 Z" fill="${hair}" stroke="${ink}" stroke-width="2.4" stroke-linejoin="round" />`
        : `<path d="M 146 96 C 142 62, 206 52, 220 74 C 226 84, 218 94, 212 96 C 198 78, 168 80, 146 96 Z" fill="${hair}" stroke="${ink}" stroke-width="2.4" stroke-linejoin="round" />`;

  const beard = hasBeard
    ? `<path d="M 148 118 C 154 148, 206 148, 212 118 C 200 134, 162 134, 148 118 Z" fill="${hair}" opacity="0.65" />`
    : '';

  const glassesSvg =
    glasses === 'round'
      ? `<g fill="none" stroke="${ink}" stroke-width="2.5">
           <circle cx="171" cy="103" r="11" />
           <circle cx="198" cy="103" r="11" />
           <line x1="182" y1="103" x2="187" y2="103" />
         </g>`
      : glasses === 'rect'
        ? `<g fill="none" stroke="${ink}" stroke-width="2.5">
             <rect x="160" y="94" width="22" height="17" rx="4" />
             <rect x="187" y="94" width="22" height="17" rx="4" />
             <line x1="182" y1="102" x2="187" y2="102" />
           </g>`
        : '';

  const plaidPattern =
    outfit === 'blazer-checked'
      ? `<defs>
           <pattern id="${patId}" width="18" height="18" patternUnits="userSpaceOnUse">
             <rect width="18" height="18" fill="${jacket}" />
             <path d="M 18 0 L 0 0 0 18" fill="none" stroke="rgba(255,255,255,0.22)" stroke-width="1.3" />
           </pattern>
         </defs>`
      : '';
  const torsoFill = outfit === 'blazer-checked' ? `url(#${patId})` : jacket;

  const outfitDetails =
    outfit === 'blazer-tie'
      ? `<polygon points="168,166 184,226 200,166" fill="${shirtFill}" stroke="${ink}" stroke-width="2.2" stroke-linejoin="round" />
         <polygon points="180,174 188,174 191,238 184,248 177,238" fill="${accent}" stroke="${ink}" stroke-width="1.8" />
         <path d="M 164 168 L 154 218 L 178 232" fill="none" stroke="${ink}" stroke-width="2.4" stroke-linejoin="round" />
         <path d="M 204 168 L 214 218 L 190 232" fill="none" stroke="${ink}" stroke-width="2.4" stroke-linejoin="round" />`
      : outfit === 'blazer-checked' || outfit === 'denim-jacket'
        ? `<polygon points="168,166 184,282 204,166" fill="${shirtFill}" stroke="${ink}" stroke-width="2.2" stroke-linejoin="round" />
           <path d="M 168 166 L 148 216 L 166 232" fill="${jacket}" stroke="${ink}" stroke-width="2.4" stroke-linejoin="round" />
           <path d="M 204 166 L 222 216 L 204 232" fill="${jacket}" stroke="${ink}" stroke-width="2.4" stroke-linejoin="round" />
           <circle cx="164" cy="248" r="3" fill="${accent}" />
           <circle cx="164" cy="268" r="3" fill="${accent}" />`
        : outfit === 'turtleneck'
          ? `<rect x="164" y="150" width="38" height="24" rx="10" fill="${jacket}" stroke="${ink}" stroke-width="2.4" />
             <line x1="166" y1="162" x2="200" y2="162" stroke="rgba(255,255,255,0.22)" stroke-width="2" />`
          : `<path d="M 168 166 L 184 188 L 200 166" fill="none" stroke="${ink}" stroke-width="2.4" stroke-linejoin="round" />`;

  const flipOpen = opts?.flipped ? `<g transform="translate(360,0) scale(-1,1)">` : `<g>`;
  const flipClose = `</g>`;

  return `<svg id="${prefix}" class="art-char-svg overflow-visible" data-speaker="${esc(rig.id || rig.name)}" viewBox="0 0 360 460" width="${widthPx}" height="${heightPx}" xmlns="http://www.w3.org/2000/svg">
    ${plaidPattern}
    ${flipOpen}
      <ellipse cx="184" cy="434" rx="106" ry="14" fill="rgba(17,21,30,0.14)" />

      <!-- Back leg + stylized sneaker -->
      <g class="char-leg-l" style="transform-origin:168px 282px;">
        <path d="M 150 282 L 190 282 L 154 402 L 116 394 Z" fill="${pants}" stroke="${ink}" stroke-width="2.6" stroke-linejoin="round" />
        <g transform="translate(116, 392)">
          <path d="M -2 0 L 34 8 L 36 28 Q 10 32 -16 26 Q -20 14 -2 0 Z" fill="${shoe}" stroke="${ink}" stroke-width="2.4" stroke-linejoin="round" />
          <path d="M -16 26 Q 10 32 36 28 L 36 34 Q 10 38 -16 32 Z" fill="${tokens.surface}" stroke="${ink}" stroke-width="2.2" />
          <line x1="2" y1="8" x2="10" y2="14" stroke="${tokens.surface}" stroke-width="2.2" stroke-linecap="round" />
        </g>
      </g>

      <!-- Front leg + stylized sneaker -->
      <g class="char-leg-r" style="transform-origin:200px 282px;">
        <path d="M 178 282 L 222 282 L 246 402 L 204 404 Z" fill="${pants}" stroke="${ink}" stroke-width="2.6" stroke-linejoin="round" />
        <path d="M 192 310 L 210 342 L 194 342 Z" fill="rgba(0,0,0,0.18)" />
        <g transform="translate(206, 398)">
          <path d="M -2 0 L 38 2 Q 52 10 48 26 L -4 26 Z" fill="${shoe}" stroke="${ink}" stroke-width="2.4" stroke-linejoin="round" />
          <path d="M -4 26 L 48 26 L 48 32 L -4 32 Z" fill="${tokens.surface}" stroke="${ink}" stroke-width="2.2" />
          <line x1="16" y1="8" x2="26" y2="14" stroke="${tokens.surface}" stroke-width="2.2" stroke-linecap="round" />
        </g>
      </g>

      <!-- Torso & articulated upper body -->
      <g class="char-body" style="transform-origin:184px 250px;">
        <!-- Back arm (2-segment bent elbow) -->
        <g class="char-arm-l" style="transform-origin:152px 180px;">
          <path d="M 152 174 C 132 198, 122 224, 118 248 L 138 254 C 146 232, 156 208, 168 188 Z" fill="${torsoFill}" stroke="${ink}" stroke-width="2.6" stroke-linejoin="round" />
          <path d="M 118 248 L 96 266 Q 92 276 102 280 L 128 268 Z" fill="${skin}" stroke="${ink}" stroke-width="2.3" stroke-linejoin="round" />
        </g>

        <!-- Tailored jacket torso -->
        <path d="M 150 172 C 154 162, 212 162, 222 174 L 228 286 Q 186 296 146 286 Z" fill="${torsoFill}" stroke="${ink}" stroke-width="2.6" stroke-linejoin="round" />
        ${outfitDetails}

        <!-- Neck & expressive 3/4 head -->
        <g class="char-head" style="transform-origin:184px 162px;">
          ${backHair}
          <path d="M 172 136 L 194 136 L 196 170 Q 184 178 170 170 Z" fill="${skin}" stroke="${ink}" stroke-width="2.5" stroke-linejoin="round" />
          <path d="M 172 138 C 178 148, 190 148, 195 142 L 194 136 L 172 136 Z" fill="rgba(120,60,40,0.18)" />
          <!-- Ear -->
          <ellipse cx="148" cy="108" rx="8" ry="11" fill="${skin}" stroke="${ink}" stroke-width="2.4" />
          <!-- Head oval -->
          <path d="M 150 96 C 148 68, 214 64, 216 100 C 218 128, 204 148, 184 148 C 162 148, 150 128, 150 96 Z" fill="${skin}" stroke="${ink}" stroke-width="2.6" stroke-linejoin="round" />
          ${beard}
          <!-- Cheek blush -->
          <ellipse cx="166" cy="118" rx="7" ry="4" fill="${accent}" opacity="0.22" />
          <ellipse cx="204" cy="118" rx="6" ry="3.5" fill="${accent}" opacity="0.18" />
          ${frontHair}
          <!-- Eyebrows (animated by cue.attitude: explain | serious | skeptical | neutral) -->
          <path class="char-brow-l" style="transform-origin:171px 89px;" d="M 164 91 Q 171 86 178 90" fill="none" stroke="${hair}" stroke-width="2.8" stroke-linecap="round" />
          <path class="char-brow-r" style="transform-origin:199px 89px;" d="M 192 90 Q 199 86 206 91" fill="none" stroke="${hair}" stroke-width="2.8" stroke-linecap="round" />
          <!-- Eyes -->
          <g class="char-eyes" style="transform-origin:185px 103px;">
            <ellipse cx="171" cy="103" rx="3.4" ry="4.4" fill="${ink}" />
            <ellipse cx="198" cy="103" rx="3.4" ry="4.4" fill="${ink}" />
            <circle cx="172.2" cy="101.2" r="1.2" fill="${tokens.surface}" />
            <circle cx="199.2" cy="101.2" r="1.2" fill="${tokens.surface}" />
          </g>
          ${glassesSvg}
          <!-- Nose bridge -->
          <path d="M 186 104 L 190 116 L 184 118" fill="none" stroke="${ink}" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round" />
          <!-- Lip-sync visemes -->
          <path class="char-mouth" data-viseme="rest" d="M 174 128 Q 186 135 198 128" fill="none" stroke="${ink}" stroke-width="2.8" stroke-linecap="round" />
          <ellipse class="char-mouth" data-viseme="A" cx="186" cy="130" rx="9" ry="7" fill="#7F1D1D" stroke="${ink}" stroke-width="2" style="opacity:0;" />
          <circle class="char-mouth" data-viseme="O" cx="186" cy="130" r="6.5" fill="#7F1D1D" stroke="${ink}" stroke-width="2" style="opacity:0;" />
          <path class="char-mouth" data-viseme="E" d="M 174 128 Q 186 136 198 128 Q 186 125 174 128 Z" fill="${tokens.surface}" stroke="${ink}" stroke-width="2" style="opacity:0;" />
          <line class="char-mouth" data-viseme="M" x1="175" y1="130" x2="197" y2="130" stroke="${ink}" stroke-width="3.2" stroke-linecap="round" style="opacity:0;" />
        </g>

        <!-- Front arm (2-segment bent elbow + hand + optional prop) -->
        <g class="char-arm-r" style="transform-origin:214px 180px;">
          <path d="M 214 176 L 246 218 L 274 196 L 284 210 L 246 244 L 204 192 Z" fill="${torsoFill}" stroke="${ink}" stroke-width="2.6" stroke-linejoin="round" />
          <path d="M 274 196 L 292 184 Q 302 188 296 200 L 282 212 Z" fill="${skin}" stroke="${ink}" stroke-width="2.3" stroke-linejoin="round" />
          <g transform="translate(290, 192)">${renderPropSvg(prop, tokens, ink)}</g>
        </g>
      </g>
    ${flipClose}
  </svg>`;
}
