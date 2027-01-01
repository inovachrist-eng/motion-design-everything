import { type Ctx, plein, useToile } from '../drawing/drawing.ts';
import { aleatoire, borne, composer, flou } from '../gestes/gestes.ts';
import { AFFICHE, usePolices } from '../polices/polices.ts';
import { couleur3, type Gl, programme, toile3d } from '../relief/relief.ts';
import { voyage } from '../rhythm/rhythm.ts';

interface Reglages { word: string; start?: number; forme?: number; tient?: number; eclate?: number; grains?: number; colors?: string[]; background?: string; font?: string; size?: number; graine?: number; shutter?: number }

const SOMMET = `layout(location=0) in vec4 aH; layout(location=1) in vec2 aB; uniform float uForme, uEclat, uT, uRap, uGros, uTient; uniform vec3 uC0, uC1, uC2; out vec4 vC;
void main(){
  // Avant : un tourbillon, chaque grain sur son orbite, plus vite au centre.
  float r=.12+1.15*sqrt(aH.x), a=aH.y*6.2832+uT*(1.5+.9/(r+.25));
  float ferme=1.-.86*pow(uForme,2.);
  vec3 tour=vec3(cos(a)*r*1.25, sin(a)*r*.5+(aH.z-.5)*.22, sin(a)*r)*ferme; tour.xy=mat2(.94,.34,-.34,.94)*tour.xy;
  // Chacun part à son heure : le mot se remplit de gauche à droite, il n'apparaît pas.
  float k=clamp(uForme*1.9-.55*(aB.x+.5)-.35*aH.w,0.,1.); k=k*k*k*(k*(6.*k-15.)+10.);
  vec3 mot=vec3(aB*2.,0.); mot.xy+=vec2(sin(uT*2.1+aH.x*40.),cos(uT*1.7+aH.y*40.))*.0022;
  vec3 p=mix(tour,mot,k); p+=vec3(-tour.y,tour.x,0.)*.55*k*(1.-k)*4.*(.4+aH.z);
  // Après : chacun file depuis le centre, vers nous.
  float e=uEclat*uEclat; vec2 dir=normalize(aB+vec2(1e-4)+ (aH.xy-.5)*.35);
  p.xy+=dir*e*(1.2+3.4*aH.z); p.z+=e*(aH.w*2.6-.4);
  float z=2.6/(2.6-p.z); gl_Position=vec4(p.x*z, p.y*z*uRap, 0., 1.); if(p.z>2.45) gl_Position=vec4(9.);
  gl_PointSize=max(1.,uGros*z*(.55+.9*aH.w)*(1.+.5*uEclat));
  float c=clamp(k>.5 ? aB.x+.5+(aH.x-.5)*.18 : r*.8,0.,1.);
  vec3 q=c<.5?mix(uC0,uC1,c*2.):mix(uC1,uC2,c*2.-1.);
  float vie=mix(.75,1.,k)*(1.-uEclat*uEclat*.8)*(.6+.4*aH.w); vC=vec4(q,vie);
}`;
const POINT = `in vec4 vC; out vec4 o; void main(){ vec2 d=gl_PointCoord-.5; float a=smoothstep(.5,.28,length(d))*vC.a; if(a<.01) discard; o=vec4(vC.rgb*a,a); }`;

let prog: ReturnType<typeof programme> | undefined;
const nuees = new Map<string, { vao: WebGLVertexArrayObject; n: number }>();
/** Une place dans le mot pour chaque grain, tirée au sort une fois pour toutes. */
function semer(g: Gl, mot: string, police: string, taille: number, grains: number, graine: number) {
  const cle = [mot, police, taille, grains, graine, document.fonts.check(`800 20px "${police}"`)].join('|');
  const deja = nuees.get(cle);
  if (deja) return deja;
  const [l, h] = [1280, 720];
  const c = document.createElement('canvas'); c.width = l; c.height = h;
  const x = c.getContext('2d', { willReadFrequently: true })!;
  const m = composer(x, mot, taille * (h / 1080), { police, poids: 800, largeur: 86, serre: 0.02 }, l * 0.86);
  x.font = m.police;
  x.fontStretch = m.fontStretch;
  x.letterSpacing = m.letterSpacing;
  for (const e of m.lettres) x.fillText(e.signe, l / 2 + e.x, h / 2 + m.hauteur / 2);
  const px = x.getImageData(0, 0, l, h).data;
  const dedans: number[] = [];
  for (let i = 0; i < l * h; i++) if (px[i * 4 + 3]! > 128) dedans.push(i);
  const hasard = aleatoire(graine), d = new Float32Array(grains * 6);
  for (let i = 0; i < grains; i++) {
    const p = dedans[Math.floor(hasard() * dedans.length)] ?? 0;
    d.set([hasard(), hasard(), hasard(), hasard(), ((p % l) + hasard()) / l - 0.5, 0.5 - (Math.floor(p / l) + hasard()) / h], i * 6);
    d[i * 6 + 5]! *= h / l;
  }
  const vao = g.createVertexArray()!, b = g.createBuffer()!;
  g.bindVertexArray(vao); g.bindBuffer(g.ARRAY_BUFFER, b); g.bufferData(g.ARRAY_BUFFER, d, g.STATIC_DRAW);
  g.enableVertexAttribArray(0); g.vertexAttribPointer(0, 4, g.FLOAT, false, 24, 0); g.enableVertexAttribArray(1); g.vertexAttribPointer(1, 2, g.FLOAT, false, 24, 16);
  g.bindVertexArray(null);
  const n = { vao, n: grains };
  nuees.set(cle, n);
  return n;
}

export function dessinerNuee(ctx: Ctx, t: number, r: Reglages) {
  const { word: mot, start: debut = 0, forme = 1.2, tient = 1, eclate = 0.6, grains = 60_000, colors: couleurs = ['#ff3b1f', '#ffc93c', '#fff6e6'], background: fond = '#0d0b14', font: police = AFFICHE, size: taille = 640, graine = 7 } = r;
  const [l, h] = [ctx.canvas.width, ctx.canvas.height];
  const g = toile3d(l, h);
  prog ??= programme(g, SOMMET, POINT);
  const n = semer(g, mot, police, taille, grains, graine);
  const q = t - debut;
  g.disable(g.DEPTH_TEST); g.enable(g.BLEND); g.blendFunc(g.ONE, g.ONE_MINUS_SRC_ALPHA);
  g.clearColor(...couleur3(fond), 1); g.clear(g.COLOR_BUFFER_BIT);
  const eclat = eclate > 0 ? borne((q - forme - tient) / eclate) : 0;
  const c = couleurs.map(couleur3);
  prog.met({ uForme: voyage(q, 0, forme), uEclat: eclat, uT: q + 3, uRap: l / h, uGros: l / 270, uTient: tient, uC0: c[0]!, uC1: c[1] ?? c[0]!, uC2: c[2] ?? c.at(-1)! });
  if (eclat < 1) { g.bindVertexArray(n.vao); g.drawArrays(g.POINTS, 0, n.n); g.bindVertexArray(null); }
  g.disable(g.BLEND);
  ctx.drawImage(g.canvas as HTMLCanvasElement, 0, 0);
}

export default function WordSwarm({ t, duree, duration, ...r }: Reglages & { t: number; duree?: number; duration?: number }) {
  usePolices();
  const fin = duree ?? duration ?? Infinity;
  const ref = useToile((ctx) => flou(ctx, t, (c, s) => dessinerNuee(c, s, r), 6, r.shutter ?? 1 / 60, [r.start ?? 0, fin]));
  return <canvas ref={ref} style={plein} />;
}
