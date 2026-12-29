/** Dessine un lieu dans une toile WebGL2. Sans React : le banc d'essai se sert du même code que les films. */
import { BASE, PASSE, RENDU } from './formes.ts';

export type V3 = readonly [number, number, number];
export interface Vue {
  ro: V3; ta: V3; foc?: number; roll?: number;
  soleil: V3; lumiere: V3; horizon: V3; zenith: V3;
  brume?: number; exposition?: number; ambiance?: number; nuit?: boolean;
  lampe?: V3; lampeCouleur?: V3;
  /** Douze nombres propres au lieu. */
  p?: readonly number[];
}
/** `pas` : essais le long d'un rayon ; `loin` : distance vue ; `prudence` : part du chemin parcourue à chaque essai. */
export interface Lieu { formes: string; /** Les mêmes formes, qui sautent ce qui est trop loin pour compter. */ serrees?: string; /** Les formes dessinent l'image entière elles-mêmes (`main`), sans monde ni caméra. */ page?: boolean; pas?: number; loin?: number; prudence?: number; pasOmbre?: number; ombreLoin?: number }
export interface Options { largeur?: number; hauteur?: number; /** Traverse d'abord le vide en petit : la même image, plus vite. */ passeRapide?: boolean; image?: TexImageSource; essais?: Essais }
/** Des raccourcis de calcul, éteints d'office, sauf `serrees`. Chacun s'allume seul, pour être mesuré seul. */
export interface Essais {
  /** Le bruit est lu dans une texture préparée une fois. */ table?: boolean;
  /** `serrees` est pris quand le lieu en a : la même image. `false` le refuse. */ serrees?: boolean;
  /** Blocs voisins consultés par la passe rapide : 1 d'office, 0 = le sien seulement. */ voisins?: number;
  /** Essais permis le long d'un rayon, à la place de ceux du lieu. Plus haut : les trous des crêtes lointaines disparaissent. */ pas?: number;
  /** Change seulement le hasard du départ : dit combien deux images justes se ressemblent. */ graine?: number;
}
export interface Toile { dessine(t: number, duree: number, vue: Vue): void; ferme(): void; rapide: boolean }

const BLOC = 8;
const SOMMETS = '#version 300 es\nin vec2 a;void main(){gl_Position=vec4(a,0,1);}';

export function ouvreToile(toile: HTMLCanvasElement, lieu: Lieu, options: Options = {}): Toile {
  const L = options.largeur ?? 1280;
  const H = options.hauteur ?? Math.round((L * 9) / 16);
  toile.width = L;
  toile.height = H;
  const g = toile.getContext('webgl2', { antialias: false, preserveDrawingBuffer: true, powerPreference: 'high-performance' });
  if (!g) throw new Error('La 3D demande WebGL2, absent de ce navigateur.');
  const { pas = 96, loin = 160, prudence = 0.9, pasOmbre = 22, ombreLoin = 22 } = lieu;
  const nombres = `#define PAS ${options.essais?.pas ?? pas}\n#define LOIN ${loin.toFixed(1)}\n#define FAC ${prudence.toFixed(3)}\n#define DEB 0.050\n#define OMB ${pasOmbre}\n#define OMX ${ombreLoin.toFixed(1)}\n#define BLOC ${BLOC}\n`;

  const essais = options.essais ?? {};
  const decimal = !!g.getExtension('EXT_color_buffer_float');
  const table = !!essais.table && decimal;
  const drapeaux = `${table ? '#define TABLE\n' : ''}${essais.voisins === undefined ? '' : `#define VOISINS ${essais.voisins}\n`}${essais.graine ? `#define GRAINE ${essais.graine.toFixed(1)}\n` : ''}`;
  const base = BASE.replace('\n', `\n${drapeaux}`);
  const formes = (essais.serrees !== false && lieu.serrees) || lieu.formes;

  const programme = (fragment: string) => {
    const pr = g.createProgram()!;
    for (const [type, texte] of [[g.VERTEX_SHADER, SOMMETS], [g.FRAGMENT_SHADER, fragment]] as const) {
      const s = g.createShader(type)!;
      g.shaderSource(s, texte);
      g.compileShader(s);
      if (!g.getShaderParameter(s, g.COMPILE_STATUS)) throw new Error(`Lieu illisible : ${g.getShaderInfoLog(s)}`);
      g.attachShader(pr, s);
    }
    g.bindAttribLocation(pr, 0, 'a');
    g.linkProgram(pr);
    if (!g.getProgramParameter(pr, g.LINK_STATUS)) throw new Error(`Lieu illisible : ${g.getProgramInfoLog(pr)}`);
    const places = new Map<string, WebGLUniformLocation | null>();
    return { pr, ou: (n: string) => { if (!places.has(n)) places.set(n, g.getUniformLocation(pr, n)); return places.get(n)!; } };
  };

  // The quick pass keeps distances: it needs a picture made of decimal numbers. Without it, the drawing is the same, slower.
  const rapide = !lieu.page && options.passeRapide !== false && decimal;
  const grand = programme(`${base}${nombres}${rapide ? '#define RAPIDE\n' : ''}${formes}\n${lieu.page ? '' : RENDU}`);
  const petit = rapide ? programme(`${base}${nombres}${formes}\n${PASSE}`) : undefined;

  g.bindBuffer(g.ARRAY_BUFFER, g.createBuffer());
  g.bufferData(g.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), g.STATIC_DRAW);
  g.enableVertexAttribArray(0);
  g.vertexAttribPointer(0, 2, g.FLOAT, false, 0, 0);

  const image = (unite: number) => {
    const x = g.createTexture()!;
    g.activeTexture(g.TEXTURE0 + unite);
    g.bindTexture(g.TEXTURE_2D, x);
    for (const cote of [g.TEXTURE_WRAP_S, g.TEXTURE_WRAP_T]) g.texParameteri(g.TEXTURE_2D, cote, g.CLAMP_TO_EDGE);
    return x;
  };
  image(0);
  g.pixelStorei(g.UNPACK_FLIP_Y_WEBGL, true);
  if (options.image) g.texImage2D(g.TEXTURE_2D, 0, g.RGBA, g.RGBA, g.UNSIGNED_BYTE, options.image);
  else g.texImage2D(g.TEXTURE_2D, 0, g.RGBA, 1, 1, 0, g.RGBA, g.UNSIGNED_BYTE, new Uint8Array([235, 232, 226, 255]));
  g.generateMipmap(g.TEXTURE_2D);
  g.texParameteri(g.TEXTURE_2D, g.TEXTURE_MIN_FILTER, g.LINEAR_MIPMAP_LINEAR);
  const source = options.image as { naturalWidth?: number; width?: number; naturalHeight?: number; height?: number } | undefined;
  const forme = [Number(source?.naturalWidth ?? source?.width ?? 16), Number(source?.naturalHeight ?? source?.height ?? 9)] as const;

  if (table) {
    // Drawn by the card with the same sum as `h2`: the same numbers, read instead of computed.
    const bruit = image(2);
    g.texStorage2D(g.TEXTURE_2D, 1, g.RGBA32F, 512, 512);
    g.texParameteri(g.TEXTURE_2D, g.TEXTURE_MIN_FILTER, g.NEAREST);
    g.texParameteri(g.TEXTURE_2D, g.TEXTURE_MAG_FILTER, g.NEAREST);
    const f = g.createFramebuffer();
    const cuit = programme(`${BASE}void main(){vec2 i=floor(gl_FragCoord.xy)-256.;sortie=vec4(h2(i),h2(i+vec2(1,0)),h2(i+vec2(0,1)),h2(i+1.));}`);
    g.activeTexture(g.TEXTURE0);
    g.bindFramebuffer(g.FRAMEBUFFER, f);
    g.framebufferTexture2D(g.FRAMEBUFFER, g.COLOR_ATTACHMENT0, g.TEXTURE_2D, bruit, 0);
    g.viewport(0, 0, 512, 512);
    g.useProgram(cuit.pr);
    g.drawArrays(g.TRIANGLES, 0, 3);
    g.bindFramebuffer(g.FRAMEBUFFER, null);
    g.deleteFramebuffer(f);
    g.deleteProgram(cuit.pr);
  }

  const [pl, ph] = [Math.ceil(L / BLOC), Math.ceil(H / BLOC)];
  let cadre: WebGLFramebuffer | null = null;
  if (petit) {
    const loinDe = image(1);
    g.texStorage2D(g.TEXTURE_2D, 1, g.R32F, pl, ph);
    g.texParameteri(g.TEXTURE_2D, g.TEXTURE_MIN_FILTER, g.NEAREST);
    g.texParameteri(g.TEXTURE_2D, g.TEXTURE_MAG_FILTER, g.NEAREST);
    cadre = g.createFramebuffer();
    g.bindFramebuffer(g.FRAMEBUFFER, cadre);
    g.framebufferTexture2D(g.FRAMEBUFFER, g.COLOR_ATTACHMENT0, g.TEXTURE_2D, loinDe, 0);
  }

  const regle = ({ pr, ou }: ReturnType<typeof programme>, t: number, duree: number, v: Vue) => {
    g.useProgram(pr);
    const un = (n: string, x: number) => g.uniform1f(ou(n), x);
    const trois = (n: string, x: V3) => g.uniform3f(ou(n), x[0], x[1], x[2]);
    g.uniform2f(ou('uR'), L, H);
    un('uT', t); un('uD', duree); un('uFoc', v.foc ?? 1.5); un('uRoll', v.roll ?? 0);
    un('uFog', v.brume ?? 0.012); un('uExp', v.exposition ?? 1); un('uAmb', v.ambiance ?? 0.6); un('uLune', v.nuit ? 1 : 0);
    const n = Math.hypot(...v.soleil) || 1;
    trois('uSun', [v.soleil[0] / n, v.soleil[1] / n, v.soleil[2] / n]);
    trois('uSunC', v.lumiere); trois('uSkyH', v.horizon); trois('uSkyZ', v.zenith); trois('uRo', v.ro); trois('uTa', v.ta);
    trois('uLamp', v.lampe ?? [0, 0, 0]); trois('uLampC', v.lampeCouleur ?? [0, 0, 0]);
    const p = new Float32Array(12);
    p.set((v.p ?? []).slice(0, 12));
    g.uniform1fv(ou('P[0]'), p);
    g.uniform1i(ou('uTex'), 0); g.uniform1i(ou('uLoin'), 1); if (table) g.uniform1i(ou('uBruit'), 2); g.uniform2f(ou('uTexR'), forme[0], forme[1]);
  };

  return {
    rapide,
    dessine(t, duree, vue) {
      if (petit) {
        // Read and written at once is forbidden: the picture is put aside while it is drawn.
        g.activeTexture(g.TEXTURE0);
        g.bindFramebuffer(g.FRAMEBUFFER, cadre);
        g.viewport(0, 0, pl, ph);
        regle(petit, t, duree, vue);
        g.uniform1i(petit.ou('uLoin'), 0);
        g.drawArrays(g.TRIANGLES, 0, 3);
        g.bindFramebuffer(g.FRAMEBUFFER, null);
      }
      g.viewport(0, 0, L, H);
      regle(grand, t, duree, vue);
      g.drawArrays(g.TRIANGLES, 0, 3);
    },
    ferme: () => g.getExtension('WEBGL_lose_context')?.loseContext(),
  };
}
