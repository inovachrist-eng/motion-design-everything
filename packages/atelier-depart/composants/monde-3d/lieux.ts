/** Les lieux, les heures du jour et les mouvements de caméra : tout ce qu'on règle avec des mots. */
import { COLONNE, GENS, PYRAMIDE, STATUE } from './formes.ts';
import type { Lieu, V3, Vue } from './toile.ts';

export const LIEUX = ['desert', 'temple', 'pyramides', 'statue', 'ville', 'montagnes', 'mer', 'studio'] as const;
export const MOMENTS = ['aube', 'jour', 'soir', 'nuit'] as const;
export const CAMERAS = ['avance', 'recule', 'tourne', 'monte', 'longe', 'fixe'] as const;
export const CADRES = ['large', 'moyen', 'proche'] as const;
export type NomLieu = (typeof LIEUX)[number];
export type Moment = (typeof MOMENTS)[number];
export type Camera = (typeof CAMERAS)[number];
export type Cadre = (typeof CADRES)[number];

interface Place extends Lieu { ro: V3; ta: V3; foc: number; /** Plus bas, la caméra entrerait dans le sol. */ sol: number; brume: number; lampe?: V3; lampeCouleur?: V3 }

// P[0] part de nuit (fenêtres, lampes) ; P[1] nombre de personnes.
// The king by thirds: a part whose box is farther than what is already found cannot be the nearest.
const PRES = `float roiPres(vec3 p){float d=1e3;if(p.y<2.6)d=roiBas(p);if(bo(p-vec3(0,1.6,.02),vec3(.44,.72,.20))*.6<d)d=min(d,roiHaut(p));if(bo(p-vec3(0,2.35,.03),vec3(.17,.25,.19))*.6<d)d=min(d,roiTete(p));return d;}
float roi(vec3 p)`;
export const lieux: Record<NomLieu, Place> = {
  desert: {
    ro: [-7, 3.1, 13], ta: [2, 1.6, -6], foc: 1.35, sol: 1.2, brume: 0.011, loin: 170, pas: 100, ombreLoin: 26,
    formes: `${GENS}
float dune(vec2 p){float a=n2(p*.032+3.)*7.5+n2(p*.085+1.)*2.3;float c=n2(p*.05+9.);return a-4.6+abs(c-.5)*2.2-2.*S(26.,4.,length(p-vec2(1.,0.)));}
vec2 map(vec3 p){vec2 r=vec2((p.y-dune(p.xz))*.62,1.);
 for(int i=Z;i<5;i++){if(float(i)>=P[1])break;float f=float(i);vec2 c=vec2(-4.6+f*2.15+.4*h1(f+2.)+uT*.32,-1.5+f*.5);vec3 q=p-vec3(c.x,dune(c)-.05,c.y);q.y-=abs(sin(uT*2.6+f*1.7))*.03;q.xz=R(-1.35)*q.xz;r=U(r,gens(q,f==1.||f==4.?6.:7.,f==2.?5.:7.));}
 return r;}`,
    serrees: `${GENS}
float dune(vec2 p){float a=n2(p*.032+3.)*7.5+n2(p*.085+1.)*2.3;float c=n2(p*.05+9.);return a-4.6+abs(c-.5)*2.2-2.*S(26.,4.,length(p-vec2(1.,0.)));}
// Where each person stands is found once per pixel, not once per step.
vec3 PE[5];
#define AVANT for(int i=Z;i<5;i++){float f=float(i);vec2 c=vec2(-4.6+f*2.15+.4*h1(f+2.)+uT*.32,-1.5+f*.5);PE[i]=vec3(c.x,dune(c)-.05+abs(sin(uT*2.6+f*1.7))*.03,c.y);}
vec2 map(vec3 p){vec2 r=vec2((p.y-dune(p.xz))*.62,1.);
 if(bo(p-(PE[0]+PE[4])*.5-vec3(0,.9,0),vec3(5.3,3.2,1.8))*.7>r.x)return r;
 for(int i=Z;i<5;i++){float f=float(i);if(f>=P[1])break;vec3 q=p-PE[i];if(length(q-vec3(0,.88,0))-1.15>r.x)continue;q.xz=R(-1.35)*q.xz;r=U(r,gens(q,f==1.||f==4.?6.:7.,f==2.?5.:7.));}
 return r;}`,
  },
  temple: {
    ro: [-1.3, 1.75, 9.5], ta: [0.5, 3.1, -9], foc: 1.25, sol: 0.7, brume: 0.02, loin: 70, pas: 96, ombreLoin: 22, lampe: [0.8, 1.3, -7], lampeCouleur: [5.2, 2.5, 0.9],
    formes: `${COLONNE}
vec2 map(vec3 p){vec2 r=vec2(p.y+n2(p.xz*2.)*.02,2.6);vec2 id=vec2(clamp(floor(p.x/4.4+.5),-2.,2.),clamp(floor(p.z/4.4+.5),-7.,2.));vec3 q=p-vec3(id.x*4.4,0,id.y*4.4);float k=abs(id.x)<.5?9.:colonne(q,7.6);
 r=U(r,vec2(k,2.));r=U(r,vec2(max(bo(vec3(abs(p.x)-6.6,p.y-7.55,0),vec3(3.2,.5,60.)),abs(p.z+11.)-21.),2.));
 r.x=min(r.x,max(.3,2.5-max(abs(q.x),abs(q.z)))+max(abs(p.x)-11.,0.)+max(max(p.z-11.,-33.-p.z),0.)+max(p.y-8.5,0.));return r;}`,
  },
  pyramides: {
    ro: [-15, 5.5, 25], ta: [2, 5, -26], foc: 1.35, sol: 4.4, brume: 0.009, loin: 170, pas: 110, ombreLoin: 26,
    formes: `${PYRAMIDE}
float ter(vec2 p){return n2(p*.045)*3.4+n2(p*.16)*.7;}
vec2 map(vec3 p){float g=ter(p.xz);vec2 r=vec2((p.y-g)*.8,1.);vec2 id=vec2(clamp(floor(p.x/11.+.5),-5.,5.),clamp(floor(p.z/12.+.5),-7.,0.));float h=h2(id+5.);vec2 c=id*vec2(11.,12.)+(vec2(h1(h*13.),h1(h*29.))-.5)*3.6;
 if(h>.22){float H=6.+h*5.5;vec3 q=vec3(p.x-c.x,p.y-ter(c)+.5,p.z-c.y);r=U(r,vec2(pyr(q,H,h>.8?1.:.86+.1*h),2.));}
 vec2 f=abs(p.xz-id*vec2(11.,12.));r.x=min(r.x,max(.6,min(5.5-f.x,6.-f.y)+.6)+max(p.y-14.,0.)+max(abs(p.x)-60.,0.)+max(max(p.z-6.,-90.-p.z),0.));return r;}`,
    serrees: `${PYRAMIDE}
float ter(vec2 p){return n2(p*.045)*3.4+n2(p*.16)*.7;}
vec2 map(vec3 p){vec2 r=vec2(1e3,1.);vec2 id=vec2(clamp(floor(p.x/11.+.5),-5.,5.),clamp(floor(p.z/12.+.5),-7.,0.));float h=h2(id+5.);vec2 c=id*vec2(11.,12.)+(vec2(h1(h*13.),h1(h*29.))-.5)*3.6;
 if(h>.22){float H=6.+h*5.5;vec3 q=vec3(p.x-c.x,p.y-ter(c)+.5,p.z-c.y);r=U(r,vec2(pyr(q,H,h>.8?1.:.86+.1*h),2.));}
 if((p.y-4.1)*.8<r.x)r=U(vec2((p.y-ter(p.xz))*.8,1.),r);
 vec2 f=abs(p.xz-id*vec2(11.,12.));r.x=min(r.x,max(.6,min(5.5-f.x,6.-f.y)+.6)+max(p.y-14.,0.)+max(abs(p.x)-60.,0.)+max(max(p.z-6.,-90.-p.z),0.));return r;}`,
  },
  statue: {
    ro: [-1.9, 1.5, 4.7], ta: [0.1, 1.55, 0], foc: 1.6, sol: 0.35, brume: 0.028, loin: 60, pas: 110, ombreLoin: 14, lampe: [1.9, 2.5, 1.7], lampeCouleur: [4.2, 2.6, 1.3],
    formes: `${STATUE}${COLONNE}
vec2 map(vec3 p){vec2 r=vec2(p.y+n2(p.xz*2.)*.015,2.6);r=U(r,vec2(roi(p),3.));vec3 q=vec3(abs(p.x)-3.4,p.y,p.z+3.2);float id=clamp(floor(q.z/3.6+.5),-4.,0.);q.z-=id*3.6;return U(r,vec2(colonne(q,6.4),2.));}`,
    serrees: `${STATUE.replace('min(roiBas(p),min(roiHaut(p),roiTete(p)))*.88', 'roiPres(p)*.88').replace('float roi(vec3 p)', PRES)}${COLONNE}
vec2 map(vec3 p){vec2 r=vec2(roi(p),3.);if(p.y<r.x)r=U(vec2(p.y+n2(p.xz*2.)*.015,2.6),r);vec3 q=vec3(abs(p.x)-3.4,p.y,p.z+3.2);float id=clamp(floor(q.z/3.6+.5),-4.,0.);q.z-=id*3.6;return U(r,vec2(colonne(q,6.4),2.));}`,
  },
  ville: {
    ro: [-2.4, 2.2, 18], ta: [1.4, 9.5, -40], foc: 1.05, sol: 0.8, brume: 0.0095, loin: 210, pas: 120, ombreLoin: 60,
    formes: `
vec3 fen(vec3 p,vec3 n){vec2 b=floor(p.xz/11.);vec2 w=abs(n.x)>.5?p.zy:p.xy;vec2 g=w*vec2(.62,.36);vec2 c=floor(g),f=fract(g);float h=h2(c+b*17.3);float on=step(.52,h)*step(1.4,p.y);
 float s=S(.16,.22,f.x)*S(.86,.80,f.x)*S(.20,.26,f.y)*S(.84,.78,f.y);vec3 k=mix(vec3(1.,.58,.24),vec3(.62,.80,1.),step(.86,h2(c*1.7+b)));return k*s*on*(.5+.9*h1(h*71.))*step(abs(n.y),.5);}
vec2 map(vec3 p){vec2 r=vec2(p.y,11.);vec2 id=floor(p.xz/11.);vec2 f=abs(p.xz-(id+.5)*11.);float h=h2(id+3.);bool rue=id.x==-1.||id.x==0.;
 if(!rue){float H=9.+h*h*50.+6.*S(3.,9.,abs(id.x));float k=4.75;float b=bo(vec3(f.x,p.y-H*.5,f.y),vec3(k,H*.5,k));if(h>.45)b=min(b,bo(vec3(f.x,p.y-H-2.,f.y),vec3(k*.62,2.+h*3.,k*.62)));r=U(r,vec2(b,12.));}
 r.x=min(r.x,5.5-max(f.x,f.y)+.75+max(p.y-70.,0.));
 vec3 q=vec3(abs(p.x)-7.4,p.y,mod(p.z,14.)-7.);r=U(r,U(vec2(min(ca(q,vec3(0),vec3(0,5.6,0),.07),ca(q,vec3(0,5.6,0),vec3(-1.5,5.9,0),.05)),13.),vec2(length(q-vec3(-1.5,5.78,0))-.17,14.)));return r;}
vec3 reflet(vec3 p,float m,vec3 r){if(m>13.5)return vec3(1.,.70,.36)*3.*P[0];if(m<11.5||m>12.5)return vec3(.01);vec2 e=abs(p.xz-(floor(p.xz/11.)+.5)*11.);return fen(p,e.x>e.y?vec3(1,0,0):vec3(0,0,1))*P[0]*1.7+vec3(.012,.016,.026);}
#define PEAU if(m<11.5){float w=n2(p.xz*.55)*.6+n2(p.xz*2.1)*.4;float fl=S(.40,.62,w);n=normalize(n+vec3(n2(p.xz*5.+uT)-.5,0.,n2(p.zx*5.-uT)-.5)*mix(.13,.02,fl));a=vec3(.030,.034,.042);sp=.35;gl=50.;vec3 rr=reflect(rd,n);rr.y=abs(rr.y);float fr=.05+.95*pow(1.-max(dot(n,-rd),0.),4.);vec3 kk=ciel(rr);float qq=.2;for(int i=Z;i<30;i++){vec2 z=map(p+rr*qq);if(z.x<.01*qq){kk=reflet(p+rr*qq,z.y,rr);break;}qq+=z.x*.95;if(qq>70.)break;}EM+=kk*fr*mix(.35,1.,fl)*(.35+.65*P[0]);}else if(m<12.5){a=mix(vec3(.10,.105,.12),vec3(.22,.19,.17),h2(floor(p.xz/11.)+9.));EM+=fen(p,n0)*P[0]*1.7;sp=.4;gl=30.;}else if(m<13.5){a=vec3(.03);}else{EM+=vec3(1.,.70,.36)*(.4+6.*P[0]);}`,
  },
  montagnes: {
    ro: [-10, 8, 34], ta: [4, 13, -60], foc: 1.4, sol: 6.5, brume: 0.0032, loin: 260, pas: 110, prudence: 0.75, ombreLoin: 60, pasOmbre: 18,
    formes: `
float mo(vec2 p){float w=S(12.,-120.,p.y+p.x*.2);float a=0.,s=1.,f=.021;for(int i=0;i<4;i++){float v=1.-abs(n2(p*f+float(i)*7.3)*2.-1.);a+=v*v*s;s*=.44;f*=2.13;p=R(.6)*p;}return a*(8.+13.*w)-6.+1.*w;}
vec2 map(vec3 p){if(p.y>36.)return vec2(p.y-34.,11.);return U(vec2((p.y-mo(p.xz))*.55,11.),vec2(p.y-1.5+n2(p.xz*.3+uT*.2)*.02,9.));}
#define MIROIR vec3(.05,.07,.10)
#define PEAU if(m>10.5){vec3 g=vec3(n2(p.xz*1.1),n2(p.xz*1.1+4.),n2(p.xz*1.1+9.))-.5;vec3 g2=vec3(n2(p.xz*4.3),n2(p.xz*4.3+4.),n2(p.xz*4.3+9.))-.5;float f=exp(-t*.012);n=normalize(n+g*.75+g2*.5*f);float ne=S(.50,.72,n0.y+(n2(p.xz*.6)-.5)*.35)*S(5.5,11.,p.y+n2(p.xz*.2)*4.);float he=S(.62,.85,n0.y)*S(9.,3.,p.y);a=mix(vec3(.13,.115,.11),vec3(.24,.21,.19),n2(p.xz*.8+p.y*.7));a=mix(a,vec3(.07,.11,.045),he);a=mix(a,vec3(.86,.90,.97),ne);sp=mix(.04,.25,ne);}`,
  },
  mer: {
    ro: [-4, 2.4, 12], ta: [3, 2.6, -30], foc: 1.4, sol: 1.1, brume: 0.006, loin: 240, pas: 100, prudence: 0.85, ombreLoin: 26,
    formes: `
float va(vec2 p){return (n2(p*vec2(.22,.42)+uT*.35)*.55+n2(p.yx*vec2(.8,.5)-uT*.5)*.18);}
vec2 bat(vec3 p){vec3 q=p-vec3(2.5+uT*.28,.42+.08*sin(uT*1.1),-12.);q.xz=R(.5)*q.xz;q.xy=R(.05*sin(uT*.9)+.05)*q.xy;float bb=bo(q-vec3(0,2.6,0),vec3(2.6,3.4,.9));if(bb>.7)return vec2(bb+.1,10.);
 float w=.62*(1.-pow(abs(q.x)/2.3,2.2));float c=max(max(abs(q.z)-w*S(-.95,.25,q.y),abs(q.x)-2.3),max(q.y-.32-.10*q.x*q.x*.35,-q.y-.9))*.7;vec2 r=vec2(min(c,ca(q,vec3(.25,0,0),vec3(.2,5.5,0),.045)),10.);
 float h=clamp((q.y-.75)/4.5,0.,1.);float v=max(max(abs(q.z-.32*sin(h*3.14)*S(-2.2,.2,q.x))-.018,-(q.x+2.1*(1.-h))),max(q.x-.15,max(.75-q.y,q.y-5.25)))*.6;r=U(r,vec2(v,7.));float f=max(max(abs(q.z-.22*sin(h*3.14))-.018,q.x-2.*(1.-h)),max(.35-q.x,max(.6-q.y,q.y-4.9)))*.6;return U(r,vec2(f,7.));}
vec2 map(vec3 p){vec2 r=vec2((p.y-va(p.xz))*.8,9.);r=U(r,bat(p));vec3 q=p-vec3(-20.,-2.,-52.);float b=bo(q-vec3(0,5.,0),vec3(15.,12.,12.));if(b>3.)return U(r,vec2(b,8.));float k=co(q,13.,12.,4.5)-n3(q*vec3(.42,.16,.42))*4.2-n3(q*1.1)*.7+1.6;k=max(k,q.y-10.-n2(q.xz*.5)*2.);return U(r,vec2(k*.55,8.));}
#define MIROIR vec3(.10,.085,.08)`,
    serrees: `
float va(vec2 p){return (n2(p*vec2(.22,.42)+uT*.35)*.55+n2(p.yx*vec2(.8,.5)-uT*.5)*.18);}
vec2 bat(vec3 p){vec3 q=p-vec3(2.5+uT*.28,.42+.08*sin(uT*1.1),-12.);q.xz=R(.5)*q.xz;q.xy=R(.05*sin(uT*.9)+.05)*q.xy;float bb=bo(q-vec3(0,2.6,0),vec3(2.6,3.4,.9));if(bb>.7)return vec2(bb+.1,10.);
 float w=.62*(1.-pow(abs(q.x)/2.3,2.2));float c=max(max(abs(q.z)-w*S(-.95,.25,q.y),abs(q.x)-2.3),max(q.y-.32-.10*q.x*q.x*.35,-q.y-.9))*.7;vec2 r=vec2(min(c,ca(q,vec3(.25,0,0),vec3(.2,5.5,0),.045)),10.);
 float h=clamp((q.y-.75)/4.5,0.,1.);float v=max(max(abs(q.z-.32*sin(h*3.14)*S(-2.2,.2,q.x))-.018,-(q.x+2.1*(1.-h))),max(q.x-.15,max(.75-q.y,q.y-5.25)))*.6;r=U(r,vec2(v,7.));float f=max(max(abs(q.z-.22*sin(h*3.14))-.018,q.x-2.*(1.-h)),max(.35-q.x,max(.6-q.y,q.y-4.9)))*.6;return U(r,vec2(f,7.));}
vec2 map(vec3 p){vec2 r=vec2((p.y-va(p.xz))*.8,9.);r=U(r,bat(p));vec3 q=p-vec3(-20.,-2.,-52.);float b=bo(q-vec3(0,5.,0),vec3(15.,12.,12.));if(b>3.||b*.5>r.x)return U(r,vec2(b,8.));float k=co(q,13.,12.,4.5)-n3(q*vec3(.42,.16,.42))*4.2-n3(q*1.1)*.7+1.6;k=max(k,q.y-10.-n2(q.xz*.5)*2.);return U(r,vec2(k*.55,8.));}
#define MIROIR vec3(.10,.085,.08)`,
  },
  studio: {
    ro: [-2.3, 1.9, 6.6], ta: [0, 1.25, 0], foc: 1.7, sol: 0.5, brume: 0.012, loin: 40, pas: 84, ombreLoin: 9, pasOmbre: 30, lampe: [-2.6, 3.6, 3.2], lampeCouleur: [7.5, 6.8, 6],
    formes: `
float ta(float x){return clamp(x,0.,1.);}
vec2 map(vec3 p){float fo=p.z<-3.?length(vec2(p.y-3.,p.z+3.))-3.:p.y;vec2 r=vec2(p.z<-3.&&p.y<3.?-fo:min(p.y,p.z+6.),11.);
 r=U(r,vec2(cy(p-vec3(0,.16,0),1.55,.13)-.03,12.));r=U(r,vec2(cy(p-vec3(-2.35,.32,-.9),.62,.29)-.03,12.));r=U(r,vec2(cy(p-vec3(2.25,.55,-1.1),.55,.52)-.03,12.));
 float as=uTexR.x/uTexR.y;vec2 b=as>1.35?vec2(1.42,1.42/as):vec2(1.05*as,1.05);vec3 q=p-vec3(0,.36+b.y,.05);q.xz=R(-.20+.16*sin(uT*.35))*q.xz;q.yz=R(-.06)*q.yz;r=U(r,vec2(bo(q,vec3(b,.045)-.03)-.03,13.));
 r=U(r,vec2(length(p-vec3(-2.35,1.07,-.9))-.42,14.));vec3 k=p-vec3(2.25,1.52,-1.1);k.xz=R(uT*.25)*k.xz;k.xy=R(.62)*k.xy;return U(r,vec2(length(vec2(length(k.xz)-.36,k.y))-.13,4.));}
#define PEAU if(m<11.5){a=mix(vec3(.62,.60,.57),vec3(P[2],P[3],P[4]),P[5]);n=n0;sp=.02;}else if(m<12.5){a=mix(vec3(.80,.78,.74),vec3(P[2],P[3],P[4]),P[5]*.5);n=n0;sp=.18;gl=40.;}else if(m<13.5){float as=uTexR.x/uTexR.y;vec2 b=as>1.35?vec2(1.42,1.42/as):vec2(1.05*as,1.05);vec3 q=p-vec3(0,.36+b.y,.05);q.xz=R(-.20+.16*sin(uT*.35))*q.xz;q.yz=R(-.06)*q.yz;n=n0;a=vec3(.05);sp=.5;gl=60.;if(q.z>.02&&abs(q.x)<b.x-.03&&abs(q.y)<b.y-.03){vec3 im=texture(uTex,q.xy/(b-.03)*.5+.5).rgb;a=im*im*.35;EM+=im*im*.72;}}else{a=vec3(P[2],P[3],P[4]);n=n0;sp=.9;gl=60.;}`,
  },
};

type Heure = Pick<Vue, 'soleil' | 'lumiere' | 'horizon' | 'zenith' | 'exposition' | 'ambiance' | 'nuit'>;
export const heures: Record<Moment, Heure> = {
  aube: { soleil: [0.55, 0.17, -0.75], lumiere: [2.1, 1.15, 0.62], horizon: [0.72, 0.42, 0.33], zenith: [0.10, 0.16, 0.33], exposition: 0.95, ambiance: 0.6 },
  jour: { soleil: [0.6, 0.62, 0.35], lumiere: [2.5, 2.2, 1.8], horizon: [0.58, 0.68, 0.80], zenith: [0.13, 0.28, 0.58], exposition: 0.8, ambiance: 0.62 },
  soir: { soleil: [-0.72, 0.2, -0.55], lumiere: [2.6, 1.25, 0.52], horizon: [0.78, 0.36, 0.22], zenith: [0.09, 0.10, 0.27], exposition: 0.95, ambiance: 0.55 },
  nuit: { soleil: [0.5, 0.42, -0.7], lumiere: [0.36, 0.50, 0.88], horizon: [0.085, 0.12, 0.24], zenith: [0.012, 0.022, 0.07], exposition: 1.3, ambiance: 0.75, nuit: true },
};

/** Part doucement, arrive doucement, avance presque toujours à la même allure entre les deux. */
const allure = (x: number) => { const k = Math.min(1, Math.max(0, x)); return k * 0.7 + k * k * (3 - 2 * k) * 0.3; };

const teinte = (hex: string): V3 => {
  const n = Number.parseInt(hex.replace('#', '').replace(/^(.)(.)(.)$/, '$1$1$2$2$3$3'), 16);
  return [n >> 16, (n >> 8) & 255, n & 255].map((c) => (c / 255) ** 2.2) as unknown as V3;
};

export interface Reglages { lieu: NomLieu; moment?: Moment; camera?: Camera; cadre?: Cadre; force?: number; brume?: number; personnes?: number; couleur?: string }

/** Où est la caméra et quelle est la lumière, à cet instant. */
export function vueDe(r: Reglages, t: number, duree: number): Vue {
  const l = lieux[r.lieu];
  const h = heures[r.moment ?? 'soir'];
  const k = allure(t / Math.max(0.1, duree));
  const d = [l.ro[0] - l.ta[0], l.ro[1] - l.ta[1], l.ro[2] - l.ta[2]] as const;
  const loin = Math.hypot(...d);
  const f = r.force ?? 1;
  const pres = { large: 1, moyen: 0.72, proche: 0.5 }[r.cadre ?? 'large'];
  let [zoom, angle, haut, cote] = [pres, 0, 0, 0];
  if (r.camera === 'recule') zoom *= 1 - 0.3 * f * (1 - k);
  else if (r.camera === 'tourne') angle = (k - 0.5) * 0.85 * f;
  else if (r.camera === 'monte') { haut = k * loin * 0.3 * f; zoom *= 1 - 0.08 * k; }
  else if (r.camera === 'longe') cote = (k - 0.5) * loin * 0.42 * f;
  else if (r.camera !== 'fixe') zoom *= 1 - 0.3 * f * k;
  const [c, s] = [Math.cos(angle), Math.sin(angle)];
  const n = Math.hypot(d[0], d[2]) || 1;
  const [dx, dz] = [(d[2] / n) * cote, (-d[0] / n) * cote];
  const ro: V3 = [l.ta[0] + (d[0] * c - d[2] * s) * zoom + dx, Math.max(l.sol, l.ta[1] + d[1] * zoom + haut), l.ta[2] + (d[0] * s + d[2] * c) * zoom + dz];
  const nuit = h.nuit ? 1 : r.moment === 'jour' ? 0.06 : 0.62;
  const lampe = l.lampe ? { lampe: l.lampe, lampeCouleur: (l.lampeCouleur ?? [1, 1, 1]).map((x) => x * (r.lieu === 'studio' ? 1 : 0.25 + 0.75 * nuit)) as unknown as V3 } : {};
  const couleur = teinte(r.couleur ?? '#c9502e');
  return {
    ...h, ...lampe, foc: l.foc, ro,
    ta: [l.ta[0] + dx * 0.8, l.ta[1] + haut * 0.12, l.ta[2] + dz * 0.8],
    // Un souffle de main : jamais tout à fait immobile.
    roll: Math.sin(t * 0.4) * 0.004,
    brume: l.brume * (r.brume ?? 1),
    p: [nuit, r.personnes ?? 4, ...couleur, r.couleur ? 1 : 0],
  };
}
