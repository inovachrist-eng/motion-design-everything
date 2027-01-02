/** Formes, matières et lumière, partagées par tous les lieux. Unité : le mètre. Une image ne dépend que des réglages et de `t`. */
export const BASE = /* glsl */ `#version 300 es
precision highp float; precision highp int; out vec4 sortie;
uniform vec2 uR; uniform float uT, uD, uFoc, uRoll, uFog, uExp, uAmb, uLune; uniform vec3 uRo, uTa, uSun, uSunC, uSkyH, uSkyZ, uLamp, uLampC; uniform float P[12];
uniform sampler2D uTex, uLoin; uniform vec2 uTexR;
#define Z min(int(uT),0)
#define S(a,b,x) smoothstep(a,b,x)
#define R(a) mat2(cos(a),-sin(a),sin(a),cos(a))
float h1(float n){return fract(sin(n*91.345)*47453.5453);}
float h2(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
#ifdef TABLE
// The four corners of each square are already in a texture; outside of it they are computed as before.
uniform highp sampler2D uBruit;
float n2(vec2 p){vec2 i=floor(p),f=p-i;f=f*f*(3.-2.*f);vec4 h;if(max(abs(i.x),abs(i.y))<255.)h=texelFetch(uBruit,ivec2(i)+256,0);else h=vec4(h2(i),h2(i+vec2(1,0)),h2(i+vec2(0,1)),h2(i+1.));
  vec2 g=mix(h.xz,h.yw,f.x);return mix(g.x,g.y,f.y);}
#else
float n2(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h2(i),h2(i+vec2(1,0)),f.x),mix(h2(i+vec2(0,1)),h2(i+1.),f.x),f.y);}
#endif
float n3(vec3 p){return (n2(p.xy+p.z*3.1)+n2(p.yz*1.03+7.+p.x*2.7)+n2(p.zx*.97+13.+p.y*2.3))/3.;}
float fbm(vec2 p){float a=.5,s=0.;for(int i=0;i<4;i++){s+=a*n2(p);p=p*2.03+11.7;a*=.5;}return s;}
float smin(float a,float b,float k){float h=max(k-abs(a-b),0.)/k;return min(a,b)-h*h*k*.25;}
float smax(float a,float b,float k){return -smin(-a,-b,k);}
vec2 U(vec2 a,vec2 b){return a.x<b.x?a:b;}
float bo(vec3 p,vec3 b){vec3 q=abs(p)-b;return length(max(q,0.))+min(max(q.x,max(q.y,q.z)),0.);}
float ca(vec3 p,vec3 a,vec3 b,float r){vec3 pa=p-a,ba=b-a;return length(pa-ba*clamp(dot(pa,ba)/dot(ba,ba),0.,1.))-r;}
float el(vec3 p,vec3 r){float k0=length(p/r),k1=length(p/(r*r));return k0*(k0-1.)/k1;}
float cy(vec3 p,float r,float h){vec2 d=abs(vec2(length(p.xz),p.y))-vec2(r,h);return min(max(d.x,d.y),0.)+length(max(d,0.));}
// Tronc de cône rond, de y=0 (rayon a) à y=h (rayon b)
float co(vec3 p,float h,float a,float b){float r=mix(a,b,clamp(p.y/h,0.,1.));return max(length(p.xz)-r,max(-p.y,p.y-h))*.85;}

`;
/** Une statue de roi debout, 2,6 m. */
export const STATUE = /* glsl */ `float roiHaut(vec3 p){
  vec3 m=vec3(abs(p.x),p.yz);float y=p.y;
  float w=mix(.150,.285,S(1.3,1.86,y))-.03*S(1.9,2.02,y),z=mix(.105,.140,S(1.3,1.8,y))-.03*S(1.88,2.02,y);
  float d=el(vec3(p.x*.16/w,y-1.62,p.z*.16/z),vec3(.16,.60,.16));d=max(d*.62,max(1.24-y,y-2.03));
  d=smin(d,ca(m,vec3(.06,1.945,-.01),vec3(.30,1.90,-.005),.082),.09);
  d=smin(d,el(m-vec3(.115,1.775,.085),vec3(.118,.088,.062)),.05);
  float b=min(ca(m,vec3(.335,1.885,-.005),vec3(.345,1.47,.0),.074),ca(m,vec3(.345,1.47,.0),vec3(.300,1.10,.045),.060));
  b=smin(b,bo(m-vec3(.292,1.01,.06),vec3(.030,.052,.052))-.024,.03);
  d=smin(d,b,.045);
  return smin(d,ca(p,vec3(0,1.93,-.01),vec3(0,2.17,.012),.082),.07);
}
float roiTete(vec3 p){
  vec3 m=vec3(abs(p.x),p.yz);
  float d=smin(el(p-vec3(0,2.335,.015),vec3(.122,.165,.142)),el(p-vec3(0,2.215,.055),vec3(.080,.070,.088)),.08);
  d=smax(d,-el(m-vec3(.054,2.338,.168),vec3(.034,.014,.030)),.018);
  d=smin(d,el(m-vec3(.052,2.336,.128),vec3(.026,.011,.016)),.008);
  d=smin(d,ca(m,vec3(.022,2.368,.146),vec3(.085,2.366,.118),.006),.014);
  d=smin(d,ca(p,vec3(0,2.350,.146),vec3(0,2.286,.172),.013),.020);d=smin(d,el(m-vec3(.016,2.280,.158),vec3(.015,.012,.016)),.012);
  d=smin(d,el(p-vec3(0,2.246,.140),vec3(.040,.010,.020)),.010);d=smin(d,el(p-vec3(0,2.226,.136),vec3(.034,.011,.020)),.010);
  d=min(d,el(m-vec3(.134,2.315,-.004),vec3(.018,.050,.034)));
  float c=max(el(p-vec3(0,2.388,-.008),vec3(.142,.158,.164)),2.388-p.y-p.z*.10+abs(p.x)*.05);
  d=min(d,c);
  float u=min(ca(m,vec3(.021,2.405,.150),vec3(.021,2.475,.131),.011),el(m-vec3(.021,2.428,.158),vec3(.017,.026,.012)));u=min(u,ca(m,vec3(.021,2.475,.131),vec3(.018,2.540,.040),.007));
  return smin(d,u,.006);
}
float roiBas(vec3 p){
  float d=bo(p-vec3(0,.11,.03),vec3(.34,.11,.54));
  d=min(d,bo(p-vec3(0,1.12,-.215),vec3(.115,1.02,.075)));
  float k=clamp((p.y-.76)/.52,0.,1.);float w=mix(.232,.158,k),pl=.0045*sin(p.x*95.)*S(.9,.2,k);
  float ki=max((length(vec2(p.x,(p.z-.035*(1.-k))*1.28))-w+pl),max(.76+.05*S(.09,.0,abs(p.x))*-1.-p.y,p.y-1.28))*.82;
  ki=min(ki,bo(p-vec3(0,1.0,mix(.215,.13,k)),vec3(mix(.075,.03,k),.22,.012)));
  d=min(d,ki);d=min(d,max(length(vec2(p.x,p.z*1.3))-.172,abs(p.y-1.275)-.026)*.85);
  d=min(d,min(ca(p,vec3(.10,.85,.07),vec3(.105,.32,.25),.083-.02*S(.6,.3,p.y)),ca(p,vec3(-.10,.85,0.),vec3(-.105,.32,-.05),.083-.02*S(.6,.3,p.y))));
  d=min(d,min(el(p-vec3(.105,.262,.34),vec3(.066,.050,.165)),el(p-vec3(-.105,.262,.04),vec3(.066,.050,.165))));
  return d;
}
float roi(vec3 p){float bb=bo(p-vec3(0,1.35,.05),vec3(.46,1.4,.6));return bb>.4?bb+.1:min(roiBas(p),min(roiHaut(p),roiTete(p)))*.88;}
`;
/** Une personne en robe : `mR` matière de la robe, `mF` de la coiffe. */
export const GENS = /* glsl */ `// Une personne : robe mR, coiffe mF (5 : foulard d'Amal, sinon turban). BR : main droite, symétrique.
vec3 BR=vec3(.235,.84,.05);
vec2 gens(vec3 p,float mR,float mF){
  float bb=bo(p-vec3(0,.88,.05),vec3(.34,.92,.34));if(bb>.35)return vec2(bb+.08,mR);
  vec3 m=vec3(abs(p.x),p.yz);float f=sin(atan(p.x,p.z)*11.)*.010*S(1.1,.1,p.y);
  float d=co(p*vec3(1.,1.,1.2),1.36,.235,.125)+f;d=smin(d,ca(m,vec3(0,1.40,0),vec3(.155,1.375,0),.062),.07);
  vec3 sh=vec3(.185,1.365,0.),co2=mix(sh,BR,.5)+vec3(.045,-.02,-.07);
  d=smin(d,min(ca(m,sh,co2,.056),ca(m,co2,mix(co2,BR,.82),.050)),.04);
  vec2 r=vec2(d,mR);float t=min(el(p-vec3(0,1.585,.012),vec3(.080,.112,.094)),ca(p,vec3(0,1.40,-.005),vec3(0,1.52,.0),.044));
  t=min(t,el(m-BR,vec3(.03,.045,.035)));r=U(r,vec2(t,11.));
  float c;if(mF==5.){c=max(el(p-vec3(0,1.592,-.012),vec3(.098,.130,.112)),(p.z-.045)-max(p.y-1.63,0.)*1.2);c=smin(c,el(p-vec3(0,1.405,-.012),vec3(.185,.075,.125)),.06);c=smin(c,ca(p,vec3(.06,1.42,-.09),vec3(.11,1.0,-.13),.045),.05);}
  else c=min(el(p-vec3(0,1.665,-.004),vec3(.112,.050,.120)),el(p-vec3(0,1.700,-.01),vec3(.082,.048,.088)))+.004*sin((p.x+p.y*2.6)*90.);
  return U(r,vec2(c*.9,mF));
}
`;
export const PYRAMIDE = /* glsl */ `// D-PYRAMIDE : hauteur h, chapelle devant (+z)
float pyr(vec3 p,float h,float t){
  float k=.42;float b=(max(abs(p.x),abs(p.z))-(h-p.y)*k)*.92;float d=max(b,p.y-h*t);
  float w=h*.13;vec3 q=vec3(abs(p.x)-w*.95,p.y,p.z-h*k-w*1.4);
  float c=bo(q-vec3(0,w*1.1,0),vec3(w*.7-max(q.y,0.)*.08,w*1.3,w*.45));
  c=min(c,bo(p-vec3(0,w*.7,h*k),vec3(w*1.1,w*.85,w*1.4)));
  c=max(c,-bo(p-vec3(0,w*.5,h*k+w*1.6),vec3(w*.32,w*.85,w*2.)));
  return min(d,c);
}
`;
export const COLONNE = /* glsl */ `// D-TEMPLE : colonne à chapiteau papyrus ouvert, hauteur 1
float colonne(vec3 p,float h){float y=p.y/h;float r=.082+.008*sin(y*3.1);r+=.075*pow(S(.74,.93,y),2.);r-=.02*S(.0,.05,.05-y);
  return max((length(p.xz)-r*h)*.72,max(p.y-h*.93,-p.y));}
`;
/** Matières : 1 sable, 2 grès, 3 granit, 4 or, 5 turquoise, 6 nuit, 7 lin, 8 brique, 9 eau, 10 bois ; à partir de 11, celle du lieu (`PEAU`). */
export const RENDU = /* glsl */ `
vec3 ciel(vec3 d){
  float y=max(d.y,0.);vec3 c=mix(uSkyH,uSkyZ,pow(1.-exp(-y*3.2),.8));
  float s=max(dot(d,uSun),0.);c+=uSunC*(uLune>.5?pow(s,10.)*.05+pow(s,150.)*.16:pow(s,6.)*.10+pow(s,60.)*.22);
  c+=uSunC*(uLune>.5?S(.99972,.99980,s)*1.5:S(.99945,.9998,s)*2.2);
  if(uLune>.5){vec2 g=vec2(atan(d.x,d.z),d.y)*140.;vec2 i=floor(g);float h=h2(i);vec2 o=fract(g)-.5-(vec2(h1(h*91.),h1(h*37.))-.5)*.6;c+=vec3(.75,.85,1.)*S(.986,1.,h)*S(.14,.0,length(o))*S(.02,.2,d.y)*(.7+.3*sin(uT*2.+h*90.));}
  return c;
}
vec3 nor(vec3 p,float e){vec3 n=vec3(0);for(int i=Z;i<4;i++){vec3 k=.5773*(2.*vec3((((i+3)>>1)&1),((i>>1)&1),(i&1))-1.);n+=k*map(p+k*e).x;}return normalize(n);}
void matiere(float m,vec3 p,float dist,inout vec3 n,out vec3 a,out float sp,out float gl){
  sp=.05;gl=16.;a=vec3(.5);
  if(m<1.5){float v=n2(p.xz*.6);float r=sin((p.x*.8+p.z*.5+n2(p.xz*.3)*1.7)*9.)*(.35+.65*n2(p.xz*.8+5.));float f=exp(-dist*.06);n=normalize(n+vec3(.8,0,.5)*r*.10*f+(vec3(h2(p.xz*31.),0,h2(p.xz*37.))-.5)*.12*f);a=mix(vec3(.56,.31,.165),vec3(.68,.41,.235),v);sp=.02;}
  else if(m<2.5){float b=.5;float y=p.y/.42;float j=S(.0,.10,fract(y))*S(1.,.9,fract(y));float x=(abs(n.x)>abs(n.z)?p.z:p.x)/.8+floor(y)*.5;j*=S(.0,.05,fract(x))*S(1.,.95,fract(x));float f=exp(-dist*.02);a=mix(vec3(.50,.31,.18),vec3(.66,.43,.26),n3(p*1.7)*.6+.4*h2(vec2(floor(x),floor(y))));a*=mix(1.,.45+.55*j,f);n=normalize(n+(n3(p*9.)-.5)*.35*f);}
  else if(m<3.5){float g=n3(p*70.);a=vec3(.055,.060,.072)*(.7+.9*g)+.05*step(.83,h2(floor(p.xy*260.)+floor(p.z*260.)));n=normalize(n+(vec3(n3(p*24.),n3(p*24.+9.),n3(p*24.+5.))-.5)*.28);sp=.55;gl=26.;}
  else if(m<4.5){a=vec3(.95,.62,.20);n=normalize(n+(n3(p*40.)-.5)*.5);sp=1.6;gl=22.;}
  else if(m<5.5){a=vec3(.06,.47,.42);}
  else if(m<6.5){a=vec3(.045,.065,.13);}
  else if(m<7.5){a=vec3(.62,.55,.44);}
  else if(m<8.5){a=mix(vec3(.36,.20,.11),vec3(.52,.31,.18),n3(p*2.2));n=normalize(n+(vec3(n3(p*5.),n3(p*5.+3.),n3(p*5.+8.))-.5)*.5);}
  else if(m<9.5){float w=n2(p.xz*vec2(1.2,3.)+uT*.7)+n2(p.xz*vec2(3.,7.)-uT*.9)*.5;float w2=n2(p.zx*vec2(3.,1.2)-uT*.5);n=normalize(vec3((w-.75)*.10,1.,(w2-.5)*.14));a=vec3(.010,.045,.055);sp=1.2;gl=120.;}
  else if(m<10.5){a=vec3(.17,.095,.05);}else{a=vec3(.13,.066,.038);sp=.22;gl=14.;}
}
float ombre(vec3 p,vec3 l,float mx){float r=1.,t=.04;for(int i=Z;i<OMB;i++){float d=map(p+l*t).x;r=min(r,9.*d/t);t+=clamp(d,.03,mx*.12);if(r<.01||t>mx)break;}return clamp(r,0.,1.);}
#ifndef LUEUR
#define LUEUR vec3(0)
#endif
vec3 EM=vec3(0);
vec3 eclaire(vec3 p,vec3 rd,float t,float m){
  EM=vec3(0);vec3 n=nor(p,max(.0012,.0009*t));vec3 a;float sp,gl;vec3 n0=n;matiere(m,p,t,n,a,sp,gl);
  #ifdef PEAU
  PEAU
  #endif
  float ao=clamp(.35+.65*map(p+n0*.25).x/.25,0.,1.);
  vec3 c=a*uAmb*mix(uSkyH,uSkyZ,.5+.5*n.y)*ao;
  vec3 tg=mix(vec3(.6),a,m>3.5&&m<4.5?1.:0.);
  for(int k=Z;k<2;k++){vec3 L=uSun,lc=uSunC;float mx=OMX;if(k==1){L=uLamp-p;float d2=dot(L,L);mx=sqrt(d2);L/=mx;lc=uLampC/(1.+d2);}
    float dl=max(dot(n,L),0.);if(dl<=0.||dot(lc,vec3(1))<.008)continue;float s=ombre(p+n0*.02,L,mx);c+=lc*s*(a*dl+sp*pow(max(dot(n,normalize(L-rd)),0.),gl)*dl*tg);}
  c+=a*uSunC*.10*max(dot(n,normalize(vec3(-uSun.x,.2,-uSun.z))),0.)*ao;
  if(m>8.5&&m<9.5){vec3 r=reflect(rd,n);r.y=abs(r.y);float f=.04+.96*pow(1.-max(dot(n,-rd),0.),5.);vec3 k=ciel(r);
    #ifdef MIROIR
    float q=.15;for(int i=Z;i<34;i++){vec2 z=map(p+r*q);if(z.x<.004*q&&z.y<8.6){k=mix(MIROIR,k,1.-exp(-q*.03));break;}q+=z.x*.9;if(q>60.)break;}
    #endif
    c=mix(c,k,f*.92);}
  return c+EM;
}
#ifndef VOISINS
#define VOISINS 1
#endif
#ifndef GRAINE
#define GRAINE 0.
#endif
// Where to start: the quick pass has already crossed the empty space, for this pixel and its neighbours.
float depart(){
  #ifdef RAPIDE
  ivec2 c=ivec2(gl_FragCoord.xy)/BLOC,m=textureSize(uLoin,0)-1;float t=1e9;
  for(int y=-VOISINS;y<=VOISINS;y++)for(int x=-VOISINS;x<=VOISINS;x++)t=min(t,texelFetch(uLoin,clamp(c+ivec2(x,y),ivec2(0),m),0).r);
  return max(DEB,t);
  #else
  return DEB;
  #endif
}
void main(){
  #ifdef AVANT
  AVANT
  #endif
  vec2 uv=(gl_FragCoord.xy-.5*uR)/uR.y;uv=R(uRoll)*uv;
  vec3 f=normalize(uTa-uRo),r=normalize(cross(f,vec3(0,1,0))),u=cross(r,f);vec3 rd=normalize(uv.x*r+uv.y*u+uFoc*f);
  float t=depart()+h2(gl_FragCoord.xy+fract(uT)*61.+GRAINE)*.02,m=0.;vec2 q;vec3 gl=vec3(0);
  for(int i=Z;i<PAS;i++){q=map(uRo+rd*t);if(q.x<.0007*t){m=q.y;break;}t+=q.x*FAC;if(t>LOIN)break;if(i==PAS-1&&q.x<.012*t)m=q.y;}
  vec3 bg=ciel(rd),c=bg;
  if(m>0.){vec3 p=uRo+rd*t;c=eclaire(p,rd,t,m);float g=1.-exp(-pow(t*uFog,1.4));vec3 fc=ciel(normalize(vec3(rd.x,max(rd.y,0.)*.3+.01,rd.z)));fc=min(fc,vec3(1.1));c=mix(c,fc,g);}
  #ifdef VOLUME
  VOLUME
  #endif
  c*=uExp;c=(c*(2.51*c+.03))/(c*(2.43*c+.59)+.14);c=pow(clamp(c,0.,1.),vec3(1./2.2));
  c+=(h2(gl_FragCoord.xy+fract(uT*7.13)*217.)-.5)*.028;
  sortie=vec4(c,1);
}`;
/** La passe rapide : un rayon épais pour chaque bloc de pixels, arrêté dès qu'il frôle quelque chose. */
export const PASSE = /* glsl */ `
void main(){
  #ifdef AVANT
  AVANT
  #endif
  vec2 uv=(gl_FragCoord.xy*float(BLOC)-.5*uR)/uR.y;uv=R(uRoll)*uv;
  vec3 f=normalize(uTa-uRo),r=normalize(cross(f,vec3(0,1,0))),u=cross(r,f);vec3 rd=normalize(uv.x*r+uv.y*u+uFoc*f);
  float t=DEB,e=float(BLOC)*.75/uR.y/uFoc;
  for(int i=Z;i<PAS;i++){float d=map(uRo+rd*t).x;if(d<e*t+.002)break;t+=(d-e*t)*FAC;if(t>LOIN)break;}
  sortie=vec4(max(DEB,t*(1.-e)-.02),0,0,1);
}`;
