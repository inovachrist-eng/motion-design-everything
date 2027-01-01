import { Peinture } from '../world-3d/peinture.tsx';
import { voyage } from '../rhythm/rhythm.ts';

const CODE = /* glsl */ `
// P0,P1 lampe P2 force P3 or P4 martelage P5 zoom P6 granit(1) ou grès(0)
float casse=0.;
float H(vec2 q){float g=textureLod(uTex,q,0.).r,chip=0.;
 if(P[4]>0.){vec2 c=q*vec2(17.,9.6),i=floor(c);float b=9.,id=0.;for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++){vec2 o=vec2(x,y),r=vec2(h2(i+o),h2(i+o+7.7));float d=length(o+r-fract(c));if(d<b){b=d;id=h2(i+o+3.3);}}
  chip=S(id-.02,id+.02,P[4]*1.05)*(1.-S(.35,.75,b))*S(.02,.2,textureLod(uTex,q,5.).r);}
 casse=chip;float big=n2(q*vec2(14.,8.))*.35+n2(q*vec2(60.,34.))*.09+n2(q*vec2(300.,170.))*.035;
 return big*.55-mix(g,0.,min(1.,chip*1.3))*.62-chip*(.75+.5*n2(q*vec2(90.,50.)));}
void main(){vec2 q=(gl_FragCoord.xy/uR-.5)/P[5]+.5;vec2 e=vec2(1./1600.,0.);float h=H(q),k=1.-min(1.,casse*1.6),hx=H(q+e.xy)-H(q-e.xy),hy=H(q+e.yx*1.777)-H(q-e.yx*1.777);
 vec3 n=normalize(vec3(-hx,-hy,.085)),pos=vec3(q*vec2(1.777,1.),h*.03),L=vec3(P[0]*1.777,1.-P[1],.16)-pos;float d2=dot(L,L);L=normalize(L);
 float g=textureLod(uTex,q,1.).r,sh=1.;for(int i=1;i<9;i++){vec2 s=q+L.xy/vec2(1.777,1.)*float(i)*.0022;sh=min(sh,1.-S(.0,.35,H(s)-h-float(i)*.05*L.z*3.));}
 vec3 gr=vec3(.075,.08,.10)*(.7+.8*n2(q*vec2(700.,400.)))+.07*step(.86,h2(floor(q*vec2(900.,506.))));vec3 gs=mix(vec3(.42,.26,.15),vec3(.60,.40,.24),n2(q*vec2(9.,5.)));vec3 a=mix(gs,gr,P[6]);
 float dif=max(dot(n,L),0.),sp=pow(max(dot(n,normalize(L+vec3(0,0,1))),0.),22.);vec3 lc=vec3(1.,.74,.44)*P[2]/(.12+d2*2.6);
 vec3 c=a*.10*vec3(.5,.7,1.)+lc*sh*(a*dif+sp*mix(.10,.5,P[6]));c=mix(c,vec3(1.,.66,.24)*(.10+lc*sh*(dif*.9+sp*1.6)+.12*P[3]),g*P[3]*k);
 c*=uExp;c=(c*(2.51*c+.03))/(c*(2.43*c+.59)+.14);c=pow(clamp(c,0.,1.),vec3(1./2.2));sortie=vec4(c+(h2(gl_FragCoord.xy+fract(uT*7.13)*217.)-.5)*.03,1);}`;

interface Props { t: number; duree: number; texte: string; pierre?: 'granit' | 'gres'; font?: string; size?: number; ecart?: number; or?: number; efface?: number; avance?: number }

/** Des mots gravés dans la pierre, qu'une lampe rasante fait sortir de l'ombre. */
export default function CarvedSigns({ t, duree, texte, pierre = 'granit', font: police = 'Georgia, serif', size: taille = 230, ecart = 0.08, or, efface, avance = 0.08 }: Props) {
  const x = voyage(t, 0, duree * 0.9);
  const lignes = texte.split('\n');
  const grave = () => {
    const c = document.createElement('canvas');
    c.width = 2048; c.height = 1152;
    const g = c.getContext('2d')!;
    g.fillStyle = '#000'; g.fillRect(0, 0, 2048, 1152);
    g.filter = 'blur(2.5px)'; g.fillStyle = '#fff'; g.textAlign = 'center'; g.textBaseline = 'middle';
    // Les lettres se serrent plutôt que de sortir de la pierre.
    let corps = (taille * 2048) / 1920;
    const pose = () => { g.font = `600 ${corps}px ${police}`; g.letterSpacing = `${corps * ecart}px`; return Math.max(...lignes.map((l) => g.measureText(l).width)); };
    const large = pose();
    if (large > 1800) { corps *= 1800 / large; pose(); }
    lignes.forEach((l, i) => g.fillText(l, 1024 + (corps * ecart) / 2, 576 + (i - (lignes.length - 1) / 2) * corps * 1.15));
    return c;
  };
  return <Peinture t={t} duree={duree} code={CODE} largeur={1600} matiere={grave} cle={[texte, police, taille, ecart].join(' ')} p={[0.08 + 0.72 * x, 0.2 + 0.08 * Math.sin(x * 3), 0.8, or === undefined ? 0 : voyage(t, or, 1.4), efface === undefined ? 0 : voyage(t, efface, 1.8), 1.02 + (avance * t) / Math.max(duree, 0.01), pierre === 'granit' ? 1 : 0]} />;
}
