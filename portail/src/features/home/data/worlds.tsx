import { HomeIce } from '../components/HomeIce';

/** Three worlds drawn in planes: the camera of the hero passes between them. `z` is the place of a plane, 0 being the glass of the screen. */
export interface Plane { id: string; z: number; blur?: number; art: React.ReactNode }

/** Always the same scatter: the drawing never jumps from one visit to the next. */
const at = (i: number, k: number) => { const x = Math.sin(i * 127.1 + k * 311.7) * 43758.5453; return x - Math.floor(x); };
const stars = (n: number, seed: number, low = 620) => Array.from({ length: n }, (_, i) => <circle key={i} cx={at(i, seed) * 1600} cy={at(i, seed + 1) * low} r={0.7 + at(i, seed + 2) * 1.7} opacity={0.35 + at(i, seed + 3) * 0.65} />);

const sea: Plane[] = [
  { id: 'ciel', z: -900, art: <><defs><linearGradient id="aube" x1="0" y1="0" x2="0" y2="1"><stop stopColor="#1b2150" /><stop offset=".42" stopColor="#7c4a86" /><stop offset=".62" stopColor="#f0876a" /><stop offset=".72" stopColor="#ffd3a0" /></linearGradient></defs><rect width="1600" height="900" fill="url(#aube)" /><g fill="#fff" data-stars>{stars(70, 4, 380)}</g></> },
  { id: 'cretes', z: -640, art: <path fill="#8a5687" d="M0 600 90 520l70 34 118-120 92 96 70-46 130 98 96-70 88 52 120-128 104 110 78-40 122 82 92-60 130 84 100-58 100 46v90H0z" /> },
  { id: 'montagnes', z: -480, art: <path fill="#4d3368" d="M0 640V560l120-92 84 62 60-30 150 124h470l120-84 74 40 138-118 106 82 66-34 112 74v56z" /> },
  { id: 'mer', z: -300, art: <><defs><linearGradient id="eau" x1="0" y1="0" x2="0" y2="1"><stop stopColor="#f3a27a" /><stop offset=".16" stopColor="#a85f7e" /><stop offset=".55" stopColor="#3b2c63" /><stop offset="1" stopColor="#141234" /></linearGradient></defs><rect y="612" width="1600" height="300" fill="url(#eau)" /><g fill="#ffd9a8">{Array.from({ length: 16 }, (_, i) => <ellipse key={i} data-glint cx={1040 + (at(i, 9) - 0.5) * (40 + i * 13)} cy={622 + i * 15} rx={16 + at(i, 8) * 34 + i * 1.6} ry={1.6 + i * 0.24} opacity={0.85 - i * 0.04} />)}</g></> },
  { id: 'bateau', z: -150, art: <g data-boat><path fill="#2a1c40" d="M704 676q96 26 212 0l-26 40q-82 14-160 0z" /><path fill="#ffe9cf" d="M806 420q84 112 92 238H806z" /><path fill="#f7b58d" d="M794 452q-70 96-82 200h82z" /><path stroke="#2a1c40" strokeWidth="7" strokeLinecap="round" d="M800 404v276" /><path fill="#ff6b57" d="M800 404q26-10 48 4-22 14-48 10z" /></g> },
  { id: 'oiseaux', z: 40, art: <g fill="none" stroke="#2a1c40" strokeWidth="5" strokeLinecap="round">{[[560, 300, 1], [632, 262, 0.75], [690, 318, 0.6]].map(([x, y, s]) => <g key={x} data-bird transform={`translate(${x} ${y}) scale(${s})`}><path d="M-34-12Q-14-22 0 0 14-22 34-12" /></g>)}</g> },
  { id: 'rochers', z: 240, blur: 5, art: <g fill="#0b0a1f"><path d="M-80 920V700l90-48 60 26 70 84 86 30 60 130z" /><path d="M1290 920l70-96 82-22 70-112 88-34 120 60v210z" /></g> },
];

const bottle: Plane[] = [
  { id: 'fond', z: -900, art: <><defs><radialGradient id="chaud" cx=".62" cy=".45" r=".8"><stop stopColor="#ffcf9a" /><stop offset=".5" stopColor="#f58a5b" /><stop offset="1" stopColor="#a5304a" /></radialGradient></defs><rect width="1600" height="900" fill="url(#chaud)" /></> },
  { id: 'glace-loin', z: -520, blur: 2, art: <><HomeIce x={640} y={250} s={0.8} turn={-14} /><HomeIce x={1330} y={210} s={1} turn={20} /><HomeIce x={1400} y={610} s={0.7} turn={-30} /></> },
  { id: 'ombre', z: -260, art: <><defs><radialGradient id="ombre"><stop stopColor="#5d1430" stopOpacity=".75" /><stop offset="1" stopColor="#5d1430" stopOpacity="0" /></radialGradient></defs><ellipse cx="1010" cy="792" rx="250" ry="42" fill="url(#ombre)" /></> },
  { id: 'gourde', z: -120, art: (
    <g data-bottle>
      <defs>
        <linearGradient id="metal"><stop stopColor="#06323d" /><stop offset=".22" stopColor="#17808f" /><stop offset=".42" stopColor="#7fe0dd" /><stop offset=".56" stopColor="#1f98a3" /><stop offset="1" stopColor="#052a35" /></linearGradient>
        <linearGradient id="bouchon"><stop stopColor="#1a1d29" /><stop offset=".4" stopColor="#6c7488" /><stop offset="1" stopColor="#11131b" /></linearGradient>
        <clipPath id="corps"><path d="M960 292q0-34 50-34t50 34v36q74 26 74 104v296q0 58-58 58H944q-58 0-58-58V432q0-78 74-104z" /></clipPath>
      </defs>
      <rect x="962" y="176" width="96" height="78" rx="20" fill="url(#bouchon)" /><rect x="986" y="140" width="48" height="52" rx="22" fill="none" stroke="#3a4052" strokeWidth="13" />
      <g clipPath="url(#corps)">
        <rect x="880" y="250" width="260" height="560" fill="url(#metal)" />
        <g data-print fill="#ffe7c9">{[0, 1, 2, 3].map((i) => <path key={i} opacity=".92" d={`M${620 + i * 190} 690q24-120 78-150 30 66 82 76-20 74-160 74z`} />)}</g>
        <rect data-shine x="906" y="250" width="30" height="560" fill="#fff" opacity=".5" /><rect x="1096" y="250" width="44" height="560" fill="#052a35" opacity=".5" />
      </g>
    </g>
  ) },
  { id: 'glace', z: 60, art: <><HomeIce x={770} y={600} s={1.25} turn={12} /><HomeIce x={1262} y={420} s={1.15} turn={-22} /><HomeIce x={1236} y={716} s={0.9} turn={34} /></> },
  { id: 'glace-pres', z: 300, blur: 7, art: <><HomeIce x={1470} y={770} s={2.5} turn={-12} /><HomeIce x={560} y={60} s={1.7} turn={24} /></> },
];

const moon: Plane[] = [
  { id: 'espace', z: -900, art: <><defs><radialGradient id="nuit" cx=".78" cy=".4" r="1"><stop stopColor="#2b3470" /><stop offset=".5" stopColor="#121637" /><stop offset="1" stopColor="#05060f" /></radialGradient></defs><rect width="1600" height="900" fill="url(#nuit)" /><g fill="#fff" data-stars>{stars(170, 21, 900)}</g></> },
  { id: 'etoiles', z: -420, art: <g fill="#cfe0ff">{stars(44, 57, 900)}</g> },
  { id: 'terre', z: -160, art: (
    <g>
      <defs><radialGradient id="mers" cx=".7" cy=".32"><stop stopColor="#8fd8ff" /><stop offset=".45" stopColor="#2c7fd1" /><stop offset="1" stopColor="#0c2459" /></radialGradient><clipPath id="globe"><circle cx="700" cy="640" r="150" /></clipPath><linearGradient id="nuit-terre"><stop stopColor="#040512" stopOpacity=".94" /><stop offset=".42" stopColor="#040512" stopOpacity=".55" /><stop offset=".66" stopColor="#040512" stopOpacity="0" /></linearGradient><radialGradient id="air"><stop offset=".78" stopColor="#7cc4ff" stopOpacity=".55" /><stop offset="1" stopColor="#7cc4ff" stopOpacity="0" /></radialGradient></defs>
      <circle cx="700" cy="640" r="184" fill="url(#air)" /><circle cx="700" cy="640" r="150" fill="url(#mers)" />
      <g clipPath="url(#globe)"><g data-lands fill="#6fbf73">{[0, 1].map((k) => <g key={k} transform={`translate(${k * 560} 0)`}><path d="M560 560q44-46 96-22 26 40-8 66 14 40-24 62-44 4-40-46-46-14-24-60z" /><path d="M716 536q70-30 128 14 8 44-46 44-14 50-60 40-44-46-22-98z" /><path d="M690 690q46-20 74 12-4 46-46 48-46-20-28-60z" /><path d="M900 610q42-34 82-8 14 46-32 58-54 0-50-50z" /></g>)}</g></g>
      <circle cx="700" cy="640" r="151" fill="url(#nuit-terre)" />
    </g>
  ) },
  { id: 'orbite', z: -60, art: <g fill="#fff">{Array.from({ length: 64 }, (_, i) => { const a = (i / 64) * Math.PI * 2; return <circle key={i} cx={700 + Math.cos(a) * 330} cy={640 + Math.sin(a) * 92} r={1.6 + Math.sin(a) * 0.9} opacity={0.2 + (Math.sin(a) + 1) * 0.22} />; })}<g data-satellite><circle r="25" fill="#e9e6df" /><path d="M0-25a25 25 0 0 0 0 50 12 25 0 0 0 0-50z" fill="#0a0c1d" opacity=".82" /></g></g> },
  { id: 'poussieres', z: 260, blur: 3, art: <g fill="#b9c8ff">{stars(12, 91, 900).map((s) => <g key={s.key} opacity=".7">{s}</g>)}</g> },
];

/** The same circle all along: sun, then the disc behind the bottle, then the Moon. Place and size in the drawing. */
export const worlds = [
  { id: 'mer', planes: sea, disc: { x: 1040, y: 520, r: 92 } },
  { id: 'gourde', planes: bottle, disc: { x: 1010, y: 470, r: 330 } },
  { id: 'lune', planes: moon, disc: { x: 1180, y: 300, r: 176 } },
] as const;

/** Shadow over the Moon at the angle `a` of its month: 0 is new, π is full. */
export function shade(a: number, r: number): string {
  const bend = Math.cos(a) * r;
  const waxing = a % (Math.PI * 2) < Math.PI;
  const side = waxing ? 0 : 1;
  return `M0 ${-r}A${r} ${r} 0 0 ${side} 0 ${r}A${Math.abs(bend)} ${r} 0 0 ${(bend > 0) === waxing ? 0 : 1} 0 ${-r}z`;
}
