import { Peinture } from '../world-3d/peinture.tsx';
import { voyage } from '../rhythm/rhythm.ts';

const ENDROITS = { gauche: [0.12, 0.5], droite: [0.88, 0.5], haut: [0.5, 0.1], bas: [0.5, 0.92], centre: [0.5, 0.5], 'haut-gauche': [0.15, 0.15], 'haut-droite': [0.85, 0.15], 'bas-gauche': [0.15, 0.88], 'bas-droite': [0.85, 0.88] } as const;
type Endroit = keyof typeof ENDROITS;
/** Force, rayon, lumière du reste, couleur gardée, chaleur, exposition. */
const LAMPES = { bougie: [1.7, 0.34, 0.07, 0.85, 0.75, 1.15], lune: [1.1, 0.75, 0.16, 0.25, -0.55, 1.05], jour: [0.75, 0.9, 0.45, 1, 0.1, 1] } as const;

const CODE = /* glsl */ `
// P0,P1 centre P2 zoom P3,P4 lampe P5 rayon P6 force P7 couleur P8 chaleur P9 reste P10 relief
void main(){vec2 q=gl_FragCoord.xy/uR-.5;float ai=uTexR.x/uTexR.y,as=uR.x/uR.y;vec2 s=ai>as?vec2(as/ai,1.):vec2(1.,ai/as);vec2 k=s/P[2];vec2 c=clamp(vec2(P[0],1.-P[1]),k*.5,1.-k*.5);vec2 p=c+q*k;
 vec2 l=c+(vec2(P[3],1.-P[4])-.5)*k;vec3 t=pow(texture(uTex,p).rgb,vec3(2.2));float g=dot(t,vec3(.3,.59,.11));
 vec2 e=vec2(2./uTexR.x,0.),v=vec2(0.,2./uTexR.y);vec2 pente=vec2(textureLod(uTex,p+e,1.5).g-textureLod(uTex,p-e,1.5).g,textureLod(uTex,p+v,1.5).g-textureLod(uTex,p-v,1.5).g);
 vec2 dir=(l-p)/k*vec2(as,1.);float d=length(dir);float rel=clamp(1.+P[10]*dot(pente,normalize(dir+1e-4))*1.6,.35,1.9);
 vec3 a=mix(vec3(g),t,P[7])*(P[8]>0.?mix(vec3(1.),vec3(1.24,.92,.62),P[8]):mix(vec3(1.),vec3(.62,.86,1.35),-P[8]));
 vec3 o=a*(P[9]+P[6]*exp(-d*d/(P[5]*P[5])))*rel*uExp;o=(o*(2.51*o+.03))/(o*(2.43*o+.59)+.14);o=pow(clamp(o,0.,1.),vec3(1./2.2));sortie=vec4(o+(h2(gl_FragCoord.xy+fract(uT*7.13)*217.)-.5)*.025,1);}`;

interface Props { t: number; duree: number; image: string; lampe?: keyof typeof LAMPES; de?: Endroit; vers?: Endroit; centreX?: number; centreY?: number; zoom?: number; avance?: number; relief?: number; force?: number }

/** Une vraie photo où une lampe passe : l'image fixe devient un plan. */
export default function PhotoEclairee({ t, duree, image, lampe = 'bougie', de = 'gauche', vers = 'centre', centreX = 0.5, centreY = 0.5, zoom = 1.05, avance = 0.08, relief = 0.6, force = 1 }: Props) {
  const x = voyage(t, 0, duree * 0.85);
  const [f, rayon, reste, couleur, chaleur, exposition] = LAMPES[lampe];
  const [a, b] = [ENDROITS[de], ENDROITS[vers]];
  // Une flamme n'est jamais immobile ; la lune et le jour, si.
  const vie = lampe === 'bougie' ? 1 + 0.05 * Math.sin(t * 9.1) + 0.035 * Math.sin(t * 14.7 + 1) : 1;
  return <Peinture t={t} duree={duree} code={CODE} matiere={image} exposition={exposition} p={[centreX, centreY, zoom + (avance * t) / Math.max(duree, 0.01), a[0] + (b[0] - a[0]) * x, a[1] + (b[1] - a[1]) * x, rayon, f * force * vie, couleur, chaleur, reste, relief]} />;
}
