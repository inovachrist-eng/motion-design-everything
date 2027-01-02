import type { StylePackSpec } from './style-packs.ts';

export type AquiTextMode = 'cartes' | 'titres' | 'editorial' | 'geant' | 'karaoke' | 'aucun';
export type AquiCutTransition = 'nette' | 'flash' | 'zoom';
export type AquiMomentKind = 'noir_blanc' | 'papier';
export type AquiTextPosition = 'haut' | 'milieu' | 'bas';
export type AquiHighlightStyle = 'couleur' | 'boite';
export type AquiFontChoice = 'poppins' | 'georgia' | 'impact' | 'courier';

export interface AquiStylePreset {
  id: string;
  nom: string;
  phrase: string;
  ideal: string;
  textes: AquiTextMode;
  police: AquiFontChoice;
  majuscules: boolean;
  taille: number;
  contour: boolean;
  surligne: AquiHighlightStyle;
  position: AquiTextPosition;
  couleurs: { texte: string; accent: string; fond: string };
  moments: AquiMomentKind[];
  titre: boolean;
  coupes: AquiCutTransition;
  alterne: number;
  rythme: number;
  image: { contraste: number; saturation: number };
  sons: {
    texte: string;
    coupe: string;
    moment: string;
    titre: string;
    partout: boolean;
    volume: number;
  };
}

export interface TextOverlaySpec {
  type: 'keyword_card' | 'title_card' | 'editorial_block' | 'karaoke_line' | 'step_list' | 'counter' | 'watermark' | 'cut_flash';
  text?: string;
  subtitle?: string;
  icon?: string;
  lines?: string[];
  words?: Array<{ text: string; startSec: number }>;
  steps?: Array<{ text: string; startSec: number }>;
  value?: number;
  suffix?: string;
  from?: number;
  to?: number;
  startSec?: number;
  durationSec?: number;
  accentColor?: string;
  textColor?: string;
  bgColor?: string;
  fontSize?: number;
}

export const AQUI_TEXT_MODES: ReadonlySet<string> = new Set([
  'cartes',
  'titres',
  'editorial',
  'geant',
  'karaoke',
  'aucun',
]);

export const AQUI_OVERLAY_TYPES: ReadonlySet<string> = new Set([
  'keyword_card',
  'title_card',
  'editorial_block',
  'karaoke_line',
  'step_list',
  'counter',
  'watermark',
  'cut_flash',
]);

export const AQUI_STYLE_PRESETS: AquiStylePreset[] = [
  {
    id: 'mots_cles',
    nom: 'Mots-clés',
    phrase: 'Les mots importants arrivent quand tu les dis, avec un petit pop.',
    ideal: "Les tutos à l'écran",
    textes: 'cartes',
    police: 'poppins',
    majuscules: false,
    taille: 1,
    contour: false,
    surligne: 'couleur',
    position: 'bas',
    couleurs: { texte: '#f3eee6', accent: '#e88a57', fond: '#1c1b1a' },
    moments: [],
    titre: false,
    coupes: 'nette',
    alterne: 1,
    rythme: 4,
    image: { contraste: 1, saturation: 1 },
    sons: { texte: 'pop', coupe: 'aucun', moment: 'basse', titre: 'impact', partout: false, volume: 0.6 },
  },
  {
    id: 'editorial',
    nom: 'Éditorial',
    phrase: 'Tes phrases en gros, un mot géant au milieu, et des passages sur papier froissé.',
    ideal: 'Une idée, une histoire',
    textes: 'editorial',
    police: 'poppins',
    majuscules: false,
    taille: 1,
    contour: false,
    surligne: 'couleur',
    position: 'bas',
    couleurs: { texte: '#ffffff', accent: '#f8700e', fond: '#1c1b1a' },
    moments: ['noir_blanc', 'papier'],
    titre: false,
    coupes: 'nette',
    alterne: 1,
    rythme: 4,
    image: { contraste: 1, saturation: 1 },
    sons: { texte: 'pop', coupe: 'aucun', moment: 'basse', titre: 'impact', partout: false, volume: 0.55 },
  },
  {
    id: 'podcast',
    nom: 'Podcast',
    phrase: 'Un pop à chaque groupe de mots, des plans courts, du noir et blanc et du rouge.',
    ideal: 'Tu racontes, tu expliques',
    textes: 'editorial',
    police: 'poppins',
    majuscules: false,
    taille: 1,
    contour: false,
    surligne: 'couleur',
    position: 'bas',
    couleurs: { texte: '#ffffff', accent: '#c4201a', fond: '#1c1b1a' },
    moments: ['noir_blanc', 'papier'],
    titre: false,
    coupes: 'nette',
    alterne: 1.14,
    rythme: 1.8,
    image: { contraste: 1, saturation: 1 },
    sons: { texte: 'pop', coupe: 'aucun', moment: 'basse', titre: 'impact', partout: true, volume: 0.45 },
  },
  {
    id: 'annonce',
    nom: 'Annonce',
    phrase: 'Un grand titre qui défile, un boum à chaque changement de plan.',
    ideal: 'Une annonce, un résultat',
    textes: 'titres',
    police: 'poppins',
    majuscules: false,
    taille: 1,
    contour: false,
    surligne: 'couleur',
    position: 'bas',
    couleurs: { texte: '#ffffff', accent: '#f26a12', fond: '#1c1b1a' },
    moments: [],
    titre: true,
    coupes: 'nette',
    alterne: 1.24,
    rythme: 3,
    image: { contraste: 1, saturation: 1 },
    sons: { texte: 'tic', coupe: 'boum', moment: 'basse', titre: 'impact', partout: false, volume: 0.7 },
  },
  {
    id: 'cinetique',
    nom: 'Cinétique',
    phrase: 'Des mots géants au-dessus de ta tête, des flashs de lumière sur les coupes.',
    ideal: 'Une vidéo courte et rapide',
    textes: 'geant',
    police: 'poppins',
    majuscules: false,
    taille: 1,
    contour: false,
    surligne: 'couleur',
    position: 'haut',
    couleurs: { texte: '#ffffff', accent: '#f8700e', fond: '#1c1b1a' },
    moments: [],
    titre: false,
    coupes: 'flash',
    alterne: 1.12,
    rythme: 3.2,
    image: { contraste: 1, saturation: 1 },
    sons: { texte: 'aucun', coupe: 'souffle', moment: 'basse', titre: 'impact', partout: false, volume: 0.55 },
  },
  {
    id: 'karaoke',
    nom: 'Karaoké',
    phrase: "Chaque mot s'allume quand tu le dis. On te suit même sans le son.",
    ideal: 'Tout ce qui se regarde en silence',
    textes: 'karaoke',
    police: 'poppins',
    majuscules: true,
    taille: 1,
    contour: true,
    surligne: 'couleur',
    position: 'bas',
    couleurs: { texte: '#ffffff', accent: '#ffc93c', fond: '#141312' },
    moments: [],
    titre: false,
    coupes: 'zoom',
    alterne: 1.08,
    rythme: 5,
    image: { contraste: 1, saturation: 1 },
    sons: { texte: 'aucun', coupe: 'aucun', moment: 'basse', titre: 'impact', partout: false, volume: 0.6 },
  },
];

export const AQUI_STYLE_PACKS: StylePackSpec[] = AQUI_STYLE_PRESETS.map((p) => ({
  id: p.id,
  name: p.nom,
  description: p.phrase,
  theme: 'dark-studio',
  colors: {
    canvas: p.couleurs.fond,
    surface: p.couleurs.fond,
    surfaceDark: p.couleurs.fond,
    ink: p.couleurs.texte,
    inkMuted: '#A1A1AA',
    inkOnDark: p.couleurs.texte,
    accent: p.couleurs.accent,
    success: '#22C55E',
    warning: '#F59E0B',
    danger: '#EF4444',
    connector: '#52525B',
  },
  typography: {
    display: p.police === 'georgia' ? 'Georgia' : p.police === 'impact' ? 'Impact' : p.police === 'courier' ? 'Courier New' : 'Poppins',
    body: p.police === 'georgia' ? 'Georgia' : p.police === 'courier' ? 'Courier New' : 'Poppins',
    mono: 'Courier New',
    source: p.police === 'poppins' ? 'google' : 'system',
  },
  motion: {
    enterEase: p.coupes === 'zoom' ? 'back.out(1.4)' : 'power3.out',
    panEase: 'power2.inOut',
    defaultTransition: {
      type: 'dissolve',
      duration: p.coupes === 'flash' ? 0.25 : 0.35,
    },
  },
  safeZone: { top: 80, right: 64, bottom: 96, left: 64 },
}));

export function getAquiStylePreset(id: string): AquiStylePreset | undefined {
  return AQUI_STYLE_PRESETS.find((p) => p.id === id);
}

export function renderAquiOverlayRuntimeHtml(
  overlays: TextOverlaySpec[] | undefined,
  cutFlash: { accentColor?: string; startSec?: number; durationSec?: number } | undefined,
  presetId?: string,
): { html: string; js: string } {
  const preset = presetId ? getAquiStylePreset(presetId) : undefined;
  const accent = preset?.couleurs.accent ?? '#e88a57';
  const hasOverlays = Array.isArray(overlays) && overlays.length > 0;
  if (!hasOverlays && !cutFlash) {
    return { html: '', js: '' };
  }

  const flashHtml = cutFlash
    ? `<div id="art-cut-flash" style="position:absolute;inset:0;pointer-events:none;z-index:45;opacity:0;mix-blend-mode:screen;background:linear-gradient(90deg,transparent,${cutFlash.accentColor || accent},#ffe2a8,transparent);"></div>`
    : '';
  const overlayHtml = hasOverlays
    ? `<div id="art-aqui-overlays" style="position:absolute;inset:0;pointer-events:none;z-index:40;"></div>`
    : '';

  const js = `
    const __aquiOverlays = ${JSON.stringify(overlays || [])};
    const __aquiCutFlash = ${JSON.stringify(cutFlash || null)};
    const __aquiRoot = document.getElementById('art-aqui-overlays');
    const __aquiFlashEl = document.getElementById('art-cut-flash');
    function updateAquiOverlays(t) {
      if (__aquiFlashEl && __aquiCutFlash) {
        const s = Number(__aquiCutFlash.startSec ?? 0);
        const d = Math.max(0.05, Number(__aquiCutFlash.durationSec ?? 0.3));
        const q = t - s;
        if (q >= 0 && q <= d) {
          const p = Math.max(0, Math.min(1, q / d));
          __aquiFlashEl.style.opacity = String(Math.sin(Math.PI * Math.min(1, p * 1.25 + 0.12)) * 0.8);
        } else {
          __aquiFlashEl.style.opacity = '0';
        }
      }
      if (!__aquiRoot || !__aquiOverlays.length) return;
      const active = __aquiOverlays.filter((o) => {
        const a = typeof o.from === 'number' ? o.from : -Infinity;
        const b = typeof o.to === 'number' ? o.to : Infinity;
        return t >= a && t <= b;
      });
      __aquiRoot.innerHTML = active.map((o) => {
        const fg = o.textColor || ${JSON.stringify(preset?.couleurs.texte ?? '#f3eee6')};
        const bg = o.bgColor || ${JSON.stringify(preset?.couleurs.fond ?? '#1c1b1a')};
        const ac = o.accentColor || ${JSON.stringify(accent)};
        if (o.type === 'watermark') {
          return '<div style="position:absolute;top:36px;right:40px;font:700 26px Poppins,sans-serif;color:' + fg + ';text-shadow:0 2px 8px rgba(0,0,0,.55);">' + String(o.text || '') + '</div>';
        }
        return '<div style="position:absolute;left:50%;bottom:120px;transform:translateX(-50%);background:' + bg + 'e6;color:' + fg + ';padding:16px 32px;border-radius:20px;font:800 ' + (o.fontSize || 42) + 'px Poppins,sans-serif;border-bottom:4px solid ' + ac + ';">' + String(o.text || (o.lines || []).join(' ')) + '</div>';
      }).join('');
    }
  `;

  return { html: overlayHtml + flashHtml, js };
}
