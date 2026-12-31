import { type Ctx, plein, useToile } from '../dessin/dessin.ts';
import { composer, flou, type Lettre, mix } from '../gestes/gestes.ts';
import { AFFICHE, usePolices } from '../polices/polices.ts';
import { camera, chemin, couleur3, croix, type Gl, moins, programme, texture, toile3d, unite } from '../relief/relief.ts';
import { arrive, voyage } from '../rythme/rythme.ts';

interface Reglages {
  mot?: string; word?: string;
  debut?: number; start?: number;
  tisse?: number;
  duree?: number; duration?: number;
  couleurs?: string[]; colors?: string[];
  fond?: string; background?: string;
  fondBas?: string;
  lettres?: string;
  tranche?: string; edge?: string;
  epaisseur?: number;
  tours?: number;
  obturateur?: number; shutter?: number;
  police?: string; font?: string;
  angle?: number;
  largeur?: number; width?: number;
  elan?: number;
  depart?: number;
}
type V3 = readonly [number, number, number];

const BRUIT = `float grain(vec2 p){ return fract(sin(dot(p, vec2(12.9898,78.233)))*43758.5453); }`;
/** Autour d'une lettre, le ruban retire de la lumière : c'est ce contact qui fait croire au relief. */
const CONTACT = `uniform vec4 uRuban[48]; uniform float uN;
float contact(vec3 p, float portee){ float o=0.; for(int i=0;i<48;i+=PAS){ if(float(i)>=uN) break; vec4 r=uRuban[i]; float d=max(0.,distance(p,r.xyz)-r.w); o=max(o, exp(-d*d/(portee*portee))); } return o; }`;

const TUBE = 420, COTE = 36, EPAIS = 26;
interface Outils { tube: ReturnType<typeof programme>; plan: ReturnType<typeof programme>; mur: ReturnType<typeof programme>; vaoTube: WebGLVertexArrayObject; vaoPlan: WebGLVertexArrayObject; points: WebGLBuffer; n: number; image?: WebGLTexture; cle?: string; traits: Lettre[]; dim: [number, number] }
let outils: Outils | undefined;

function prepare(g: Gl): Outils {
  if (outils) return outils;
  const tube = programme(g, `layout(location=0) in vec3 aP; layout(location=1) in vec3 aN; layout(location=2) in float aK; uniform mat4 uM; out vec3 vP, vN; out float vK;
    void main(){ vP=aP; vN=aN; vK=aK; gl_Position=uM*vec4(aP,1.); }`,
  `in vec3 vP, vN; in float vK; uniform vec3 uOeil, uC0, uC1, uC2, uAir; uniform sampler2D uMot; uniform vec2 uDim; out vec4 o;
    void main(){ vec3 n=normalize(vN), v=normalize(uOeil-vP), l=normalize(vec3(-.45,.85,.75));
      vec3 c = vK<.5 ? mix(uC0,uC1,smoothstep(0.,1.,vK*2.)) : mix(uC1,uC2,smoothstep(0.,1.,vK*2.-1.));
      c=c*c; // vers la lumière linéaire
      float d=dot(n,l)*.5+.5; d*=d;
      vec3 h=normalize(l+v); float nh=max(dot(n,h),0.);
      float bord=pow(1.-max(dot(n,v),0.),3.);
      // Les lettres derrière ou devant lui font de l'ombre.
      vec2 uv=vP.xy/uDim+.5; float pres=textureLod(uMot,uv,5.).a*exp(-abs(vP.z)*2.2);
      vec3 r=c*(.20+1.05*d)*(1.-.55*pres*(vP.z<0.?1.:.35));
      r+=c*bord*.55+uAir*uAir*bord*.35;
      r+=vec3(1.)*(pow(nh,90.)*.75+pow(nh,14.)*.12);
      o=vec4(sqrt(r),1.); }`);
  const plan = programme(g, `layout(location=0) in vec2 aP; uniform mat4 uM; uniform vec2 uDim; uniform float uZ; out vec2 vU; out vec3 vP;
    void main(){ vU=aP+.5; vP=vec3(aP*uDim,uZ); gl_Position=uM*vec4(vP,1.); }`,
  `in vec2 vU; in vec3 vP; uniform sampler2D uMot; uniform vec3 uFace, uTranche; uniform float uDevant;
#define PAS 1
${CONTACT} out vec4 o;
    void main(){ float a=texture(uMot,vU).a; if(a<.5) discard;
      if(uDevant<.5){ o=vec4(uTranche*mix(.55,1.,vU.y),1.); return; }
      vec3 c=uFace; float s=contact(vP,.30)*.30+contact(vP+vec3(-.10,.16,.10),.17)*.45;
      c*=1.-min(.72,s); c*=mix(.93,1.05,vU.y);
      o=vec4(c,1.); }`);
  const mur = programme(g, `layout(location=0) in vec2 aP; uniform mat4 uM; uniform float uZ; out vec3 vP; void main(){ vP=vec3(aP*vec2(26.,16.),uZ); gl_Position=uM*vec4(vP,1.); }`,
  `in vec3 vP; uniform sampler2D uMot; uniform vec2 uDim; uniform vec3 uHaut, uBas;
#define PAS 3
${CONTACT} ${BRUIT} out vec4 o;
    void main(){ vec3 c=mix(uBas,uHaut,smoothstep(-3.5,3.5,vP.y+vP.x*.25));
      vec2 q=(vP.xy+vec2(-.42,.62))/uDim+.5; float m=0.; for(int i=-1;i<=1;i++) for(int j=-1;j<=1;j++) m+=textureLod(uMot,q+vec2(i,j)*.02,5.2).a; m/=9.;
      float s=m*.34+contact(vP+vec3(-.5,.8,0.),1.15)*.34; c*=1.-s;
      o=vec4(c+(grain(gl_FragCoord.xy)-.5)/255.,1.); }`);
  const vaoTube = g.createVertexArray()!, points = g.createBuffer()!, ordre = g.createBuffer()!;
  g.bindVertexArray(vaoTube); g.bindBuffer(g.ARRAY_BUFFER, points);
  for (const [i, n, d] of [[0, 3, 0], [1, 3, 12], [2, 1, 24]] as const) { g.enableVertexAttribArray(i); g.vertexAttribPointer(i, n, g.FLOAT, false, 28, d); }
  const idx: number[] = [];
  for (let i = 0; i < TUBE - 1; i++) for (let j = 0; j < COTE; j++) { const a = i * COTE + j, b = i * COTE + ((j + 1) % COTE); idx.push(a, a + COTE, b, b, a + COTE, b + COTE); }
  g.bindBuffer(g.ELEMENT_ARRAY_BUFFER, ordre); g.bufferData(g.ELEMENT_ARRAY_BUFFER, new Uint32Array(idx), g.STATIC_DRAW);
  const vaoPlan = g.createVertexArray()!, carre = g.createBuffer()!;
  g.bindVertexArray(vaoPlan); g.bindBuffer(g.ARRAY_BUFFER, carre); g.bufferData(g.ARRAY_BUFFER, new Float32Array([-0.5, -0.5, 0.5, -0.5, -0.5, 0.5, 0.5, 0.5]), g.STATIC_DRAW);
  g.enableVertexAttribArray(0); g.vertexAttribPointer(0, 2, g.FLOAT, false, 0, 0);
  outils = { tube, plan, mur, vaoTube, vaoPlan, points, n: idx.length, traits: [], dim: [1, 1] };
  return outils;
}

/** Le mot dessiné une fois, avec la place des lettres : le ruban traverse là où il y a de l'air. */
const U = 1 / 256;
function ecrire(g: Gl, o: Outils, mot: string, police: string, largeur: number) {
  const cle = `${mot}|${police}|${largeur}|${document.fonts.check(`800 20px "${police}"`)}`;
  if (o.cle === cle) return;
  const c = document.createElement('canvas'); c.width = 2048; c.height = 1024;
  const x = c.getContext('2d')!;
  const m = composer(x, mot, 760, { police, poids: 800, largeur, serre: 0.045 }, 1900);
  x.font = m.police; x.fontStretch = m.fontStretch; x.letterSpacing = m.letterSpacing;
  x.fillStyle = '#fff';
  for (const l of m.lettres) x.fillText(l.signe, 1024 + l.x, 512 + m.hauteur / 2);
  o.image = texture(g, c, o.image); o.traits = m.lettres.map((l) => ({ ...l, x: l.x * U, largeur: l.largeur * U })); o.dim = [2048 * U, 1024 * U]; o.cle = cle;
}

/** Une hélice couchée autour du mot : il ne change de côté qu'au-dessus et au-dessous des lettres, donc il ne les traverse jamais. */
export function trajet(lettres: Lettre[], tours = 2.5, haut = 1.5, profondeur = 0.86): V3[] {
  const bord = lettres[0]!.x, fin = lettres.at(-1)!.x + lettres.at(-1)!.largeur;
  const p: V3[] = [];
  const n = Math.max(8, Math.round(tours * 12)), hors = 9;
  // Aux deux bouts, la même hélice s'ouvre et s'éloigne : il arrive et repart sans un angle.
  for (let i = -hors; i <= n + hors; i++) {
    const k = i / n, o = Math.max(0, -i, i - n) / hors;
    const a = Math.PI * 0.42 - (k * tours - Math.sign(i) * o * o * 0.42 * (hors / n) * tours) * Math.PI * 2;
    p.push([bord - 0.9 + k * (fin - bord + 1.8) + Math.sign(i) * o * o * 4.2, Math.sin(a) * haut * (1 + 1.3 * o * o), Math.cos(a) * profondeur * (1 + 1.5 * o * o)]);
  }
  return p;
}

export function dessinerRuban(ctx: Ctx, t: number, r: Reglages) {
  const mot = r.mot ?? r.word ?? '';
  const debut = r.debut ?? r.start ?? 0;
  const tisse = r.tisse ?? 2;
  const duree = r.duree ?? r.duration ?? 4;
  const couleurs = r.couleurs ?? r.colors ?? ['#ff3b1f', '#ff8a1e', '#ffc93c'];
  const fond = r.fond ?? r.background ?? '#2b37ff';
  const fondBas = r.fondBas ?? '#1420b8';
  const lettres = r.lettres ?? '#fff6e6';
  const tranche = r.tranche ?? r.edge ?? '#c9b9a2';
  const epaisseur = r.epaisseur ?? 0.25;
  const tours = r.tours ?? 2.5;
  const police = r.police ?? r.font ?? AFFICHE;
  const angle = r.angle ?? 1;
  const largeur = r.largeur ?? r.width ?? 86;
  const elan = r.elan ?? 0;
  const depart = r.depart ?? 0;
  const [l, h] = [ctx.canvas.width, ctx.canvas.height];
  const g = toile3d(l, h), o = prepare(g);
  ecrire(g, o, mot, police, largeur);
  const q = t - debut;
  const points = trajet(o.traits, tours);
  const tete = voyage(q, depart, tisse);
  // Le tube : des anneaux le long du chemin, sans torsion, un bout rond en tête.
  const donnees = new Float32Array(TUBE * COTE * 7);
  const ronds = 14;
  let normale: V3 = [0, 0, 1];
  const contacts = new Float32Array(48 * 4);
  const corps = TUBE - ronds;
  const centres: V3[] = Array.from({ length: corps }, (_, i) => chemin(points, Math.max(1e-4, tete) * (i / (corps - 1))));
  for (let i = 0; i < TUBE; i++) {
    const b = Math.min(i, corps - 1);
    const tan = unite(moins(centres[Math.min(corps - 1, b + 1)]!, centres[Math.max(0, b - 1)]!));
    const proj = normale[0] * tan[0] + normale[1] * tan[1] + normale[2] * tan[2];
    normale = unite([normale[0] - proj * tan[0], normale[1] - proj * tan[1], normale[2] - proj * tan[2]]);
    const bi = croix(tan, normale);
    const a = i < corps ? 0 : ((i - corps + 1) / ronds) * (Math.PI / 2);
    const ray = epaisseur * Math.max(0.0001, Math.cos(a)), av = epaisseur * Math.sin(a);
    for (let j = 0; j < COTE; j++) {
      const w = (j / COTE) * Math.PI * 2, [cw, sw] = [Math.cos(w), Math.sin(w)];
      const k = (i * COTE + j) * 7;
      for (let e = 0; e < 3; e++) {
        const rad = normale[e]! * cw + bi[e]! * sw;
        donnees[k + e] = centres[b]![e]! + rad * ray + tan[e]! * av;
        donnees[k + 3 + e] = rad * Math.cos(a) + tan[e]! * Math.sin(a);
      }
      donnees[k + 6] = b / (corps - 1);
    }
  }
  for (let i = 0; i < 48; i++) { const c = centres[Math.round((i / 47) * (corps - 1))]!; contacts.set([c[0], c[1], c[2], epaisseur], i * 4); }

  // La caméra glisse d'un côté à l'autre : c'est elle qui montre que le ruban passe derrière.
  const v = voyage(q, 0, duree);
  const oeil: V3 = [mix(-3.1, 2.7, v) * angle, mix(-0.5, 0.9, v), mix(6.6, 7.9, arrive(q, 0, duree)) - 4.4 * (1 - arrive(q, 0, elan || 1)) * (elan ? 1 : 0)];
  const vue = camera(oeil, [mix(-0.35, 0.2, v), 0, 0], 38, l / h, mix(0.05, -0.04, v));
  const f3 = (c: string) => couleur3(c);
  g.enable(g.DEPTH_TEST); g.disable(g.BLEND); g.disable(g.CULL_FACE);
  g.clearColor(...f3(fond), 1); g.clear(g.COLOR_BUFFER_BIT | g.DEPTH_BUFFER_BIT);
  g.activeTexture(g.TEXTURE0); g.bindTexture(g.TEXTURE_2D, o.image!);
  const communs = { uM: vue, uDim: o.dim };
  const touche = (p: Outils['plan']) => { g.uniform4fv(p.ou('uRuban[0]') ?? p.ou('uRuban'), contacts); g.uniform1f(p.ou('uN'), tete > 0.001 ? 48 : 0); };
  g.bindVertexArray(o.vaoPlan);
  o.mur.met({ ...communs, uZ: -2.1, uHaut: f3(fond), uBas: f3(fondBas) }); touche(o.mur); g.drawArrays(g.TRIANGLE_STRIP, 0, 4);
  // Une lettre épaisse : vingt-six tranches serrées, la face claire devant.
  o.plan.met({ ...communs, uFace: f3(lettres), uTranche: f3(tranche) }); touche(o.plan);
  for (let i = EPAIS - 1; i >= 0; i--) { g.uniform1f(o.plan.ou('uZ'), -0.17 + (0.34 * i) / (EPAIS - 1)); g.uniform1f(o.plan.ou('uDevant'), i === EPAIS - 1 ? 1 : 0); g.drawArrays(g.TRIANGLE_STRIP, 0, 4); }
  if (tete > 0.001) {
    g.bindVertexArray(o.vaoTube); g.bindBuffer(g.ARRAY_BUFFER, o.points); g.bufferData(g.ARRAY_BUFFER, donnees, g.DYNAMIC_DRAW);
    const c = [...couleurs, couleurs.at(-1)!, couleurs.at(-1)!];
    o.tube.met({ ...communs, uOeil: oeil, uC0: f3(c[0]!), uC1: f3(c[1]!), uC2: f3(c[2]!), uAir: f3(fond) });
    g.drawElements(g.TRIANGLES, o.n, g.UNSIGNED_INT, 0);
  }
  g.bindVertexArray(null);
  ctx.drawImage(g.canvas as HTMLCanvasElement, 0, 0);
}

export default function RubanTisse({ t, ...r }: Reglages & { t: number }) {
  usePolices();
  const debut = r.debut ?? r.start ?? 0;
  const q = t - debut;
  const fin = debut + (r.duree ?? r.duration ?? 4);
  const ref = useToile((ctx) => flou(ctx, t, (c, s) => dessinerRuban(c, s, r), q > 0 && q < (r.duree ?? r.duration ?? 4) ? 7 : 1, r.obturateur ?? r.shutter ?? 1 / 60, [debut, fin]));
  return <canvas ref={ref} style={plein} />;
}
