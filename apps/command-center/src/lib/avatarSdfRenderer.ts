// ARNET Avatar Collection — tekenroutine voor "levende" avatars (fase 3D).
// Eén eigen WebGL2-shader tekent een zacht gevormd personage (hoofd, gezicht, haar, kleding,
// accessoires) uit wiskundige vormen die in elkaar overvloeien. Daardoor kan alles bewegen:
// oogleden, pupillen, wenkbrauwen, mond, hoofd en schouders. Geen externe modellen of downloads.
// Zwaarder dan de eenvoudige bustes: daarom meet de routine zelf hoe snel de computer is en
// schakelt hij terug (lagere kwaliteit) of meldt hij "te traag", waarna de eenvoudige buste blijft.
import type { AvatarLookUniforms } from "./avatarLooks";
import { sanitizePose, type AvatarPose } from "./avatarAnimator";

const VERT = `#version 300 es
precision highp float;
const vec2 P[3] = vec2[3](vec2(-1.,-1.), vec2(3.,-1.), vec2(-1.,3.));
out vec2 uv;
void main(){ uv = P[gl_VertexID]; gl_Position = vec4(uv, 0., 1.); }`;

export const AVATAR_SDF_FRAG = `#version 300 es
precision highp float;
in vec2 uv;
out vec4 pixel;
uniform vec3 uSkin, uHair, uCloth, uAccent, uEye, uLip;
uniform vec4 uShape, uFace, uStyle, uAcc;
uniform vec3 uHead;      // yaw, pitch, roll
uniform vec4 uBody;      // bob, breath, shoulder, pixel
uniform vec4 uEyes;      // blink, gazeX, gazeY, squint
uniform vec3 uBrow;      // L, R, tilt
uniform vec3 uMouth;     // open, wide, smile
uniform vec2 uFx;        // glow, quality(0 laag,1 hoog)

const float MOUTH_Y = 0.115;
const vec3 PIVOT = vec3(0., -0.02, -0.03);

float smin(float a, float b, float k){ float h = clamp(.5+.5*(b-a)/k, 0., 1.); return mix(b,a,h) - k*h*(1.-h); }
float smax(float a, float b, float k){ return -smin(-a,-b,k); }
float sdEll(vec3 p, vec3 r){ float k0 = length(p/r); float k1 = length(p/(r*r)); return k0*(k0-1.)/max(k1,1e-4); }
float sdCap(vec3 p, vec3 a, vec3 b, float r){ vec3 pa=p-a, ba=b-a; float h=clamp(dot(pa,ba)/dot(ba,ba),0.,1.); return length(pa-ba*h)-r; }
float sdTorus(vec3 p, float R, float r){ return length(vec2(length(p.xz)-R, p.y)) - r; }
mat3 rotY(float a){ float c=cos(a), s=sin(a); return mat3(c,0.,-s, 0.,1.,0., s,0.,c); }
mat3 rotX(float a){ float c=cos(a), s=sin(a); return mat3(1.,0.,0., 0.,c,s, 0.,-s,c); }
mat3 rotZ(float a){ float c=cos(a), s=sin(a); return mat3(c,s,0., -s,c,0., 0.,0.,1.); }

mat3 gHead;   // wereld -> hoofdruimte
vec3 toHead(vec3 p){ return gHead * (p - PIVOT) + PIVOT; }

vec3 eyeCenter(float side){ return vec3(side*0.152*uShape.x, 0.405, 0.330); }
float eyeR(){ return 0.092*uFace.x; }
float mouthCurve(float x){ float mx = x/(0.128*uMouth.y); return uMouth.z*0.058*mx*mx - uMouth.z*0.014; }

float cavity(vec3 h){
  float open = uMouth.x;
  vec3 c = vec3(0., MOUTH_Y - open*0.028 + mouthCurve(h.x), 0.39);
  return sdEll(h - c, vec3(0.098*uMouth.y, 0.004 + open*0.062, 0.11));
}

float skinHead(vec3 h){
  float fw = uShape.x;
  float d = sdEll(h - vec3(0.,0.47,0.), vec3(0.40*fw, 0.43, 0.44));
  d = smin(d, sdEll(h - vec3(0.,0.23,0.07), vec3(0.325*fw*uShape.y, 0.29, 0.33)), 0.06);
  d = smin(d, length(h - vec3(0., 0.035 - uMouth.x*0.045, 0.215)) - 0.118*uShape.z, 0.07);
  float cheekUp = max(uMouth.z, 0.)*0.02;
  vec3 hc = vec3(abs(h.x), h.y, h.z);
  d = smin(d, length(h - vec3(0.19*fw, 0.235 + cheekUp, 0.235)) - 0.118, 0.05);
  d = smin(d, length(h - vec3(-0.19*fw, 0.235 + cheekUp, 0.235)) - 0.118, 0.05);
  d = smin(d, sdEll(hc - vec3(0.395*fw, 0.37, -0.03), vec3(0.05, 0.105, 0.075)), 0.03);
  d = smin(d, sdCap(h, vec3(0.,0.42,0.43), vec3(0.,0.29,0.485), 0.03*uShape.w), 0.06);
  d = smin(d, sdEll(h - vec3(0.,0.262,0.485), vec3(0.058*uShape.w, 0.05, 0.055)), 0.05);
  // Oogleden: schil om de oogbol, afgesneden op de stand van het knipperen
  vec3 q = hc - eyeCenter(1.);
  float r = eyeR();
  float thrU = mix(0.66, -0.84, uEyes.x) * r;
  float thrL = (-0.86 + uEyes.w*0.3) * r;
  float shell = length(q) - r*1.06;
  float lid = min(max(shell, thrU - q.y), max(shell, q.y - thrL));
  d = smin(d, lid, 0.018);
  // Mondholte
  if (uMouth.x > 0.02) d = smax(d, -cavity(h), 0.012);
  return d;
}

float hairSd(vec3 h){
  float st = uStyle.x, v = uStyle.y, fw = uShape.x;
  if (st > 4.5) { // hoofddoek
    float cap = sdEll(h - vec3(0.,0.47,-0.03), vec3(0.455*fw, 0.475, 0.49));
    cap = smin(cap, sdEll(h - vec3(0.,-0.02,-0.04), vec3(0.47, 0.55, 0.40)), 0.12);
    float faceHole = sdEll(h - vec3(0.,0.31,0.36), vec3(0.315*fw, 0.385, 0.34));
    return smax(cap, -faceHole, 0.03);
  }
  float thick = (st < 0.5 && v > 1.5 && v < 2.5) ? 0.012 : 0.03;
  float cap = sdEll(h - vec3(0.,0.51,-0.02), vec3((0.40+thick)*fw, 0.44+thick*1.6, 0.445+thick));
  float line = 0.56 + 0.46*h.z - 0.22*abs(h.x)*step(0.,h.z);
  float d;
  if (st < 0.5) { // kort
    d = smax(cap, line - h.y, 0.035);
    if (v > 0.5 && v < 1.5) d = smin(d, sdEll(h - vec3(-0.10,0.86,0.24), vec3(0.26,0.085,0.19)), 0.07);       // zijscheiding
    if (v > 2.5) d = smin(d, sdEll(h - vec3(0.03,0.93,0.20), vec3(0.24,0.12,0.22)), 0.09) - 0.012*sin(h.x*34.)*sin(h.z*29.); // kuif
  } else if (st < 1.5) { // lang
    d = smax(cap, (line - 0.03) - h.y, 0.035);
    float len = v > 2.5 ? 0.86 : (v > 1.5 ? 0.50 : 0.70);
    float back = sdEll(h - vec3(0., 0.42 - len*0.5, -0.17), vec3(0.45*fw, len*0.62 + 0.2, 0.31));
    vec3 hs = vec3(abs(h.x), h.y, h.z);
    float lock = sdCap(hs, vec3(0.385*fw, 0.55, 0.04), vec3(0.37*fw, 0.40 - len, 0.13), 0.075 - 0.02*smoothstep(0.3, -0.4, h.y));
    d = smin(d, smin(back, lock, 0.10), 0.08);
    if (v > 0.5 && v < 1.5) d += 0.012*sin(h.y*22. + abs(h.x)*8.);                                           // golvend
    if (v > 1.5 && v < 2.5) d = smin(d, sdEll(h - vec3(0.,0.74,0.36), vec3(0.33*fw,0.085,0.10)), 0.04);      // pony
    d = smax(d, -sdEll(h - vec3(0.,0.28,0.36), vec3(0.325*fw, 0.40, 0.30)), 0.04);
  } else if (st < 2.5) { // krullen
    float big = v < 0.5 ? 0.075 : (v < 1.5 ? 0.05 : 0.02);
    float c2 = sdEll(h - vec3(0., 0.53 + (v > 0.5 && v < 1.5 ? 0.10 : 0.), -0.02), vec3((0.42+big)*fw, 0.45+big + (v > 0.5 && v < 1.5 ? 0.07 : 0.), 0.46+big));
    d = smax(c2, (line - (v < 0.5 ? 0.10 : 0.0)) - h.y, 0.04);
    d -= 0.016*sin(h.x*30.)*sin(h.y*30.+1.)*sin(h.z*30.+2.);
  } else if (st < 3.5) { // vlechten
    d = smax(cap, line - h.y, 0.035);
    vec3 hs = vec3(abs(h.x), h.y, h.z);
    if (v < 0.5) {
      for (int i = 0; i < 3; i++) {
        float f = float(i);
        vec3 a = vec3(0.33*fw + f*0.045, 0.62, 0.16 - f*0.16);
        vec3 b = vec3(0.37*fw + f*0.05, -0.18 + f*0.05, 0.20 - f*0.17);
        d = smin(d, sdCap(hs, a, b, 0.036) - 0.008*sin(h.y*46.), 0.03);
      }
    } else {
      d = smin(d, sdCap(hs, vec3(0.36*fw,0.55,0.02), vec3(0.34,-0.32,0.20), 0.07) - 0.014*sin(h.y*30.), 0.05);
    }
  } else { // knot
    d = smax(cap, line - h.y, 0.035);
    d = smin(d, length(h - vec3(0.,0.92,-0.22)) - 0.17, 0.05);
  }
  return d;
}

float bodySd(vec3 p, out float skinD){
  float sw = uStyle.w, br = uBody.y;
  vec3 ps = vec3(abs(p.x), p.y, p.z);
  float neckR = uFace.w > 0.5 ? 0.112 : 0.135;
  float neck = sdCap(p, vec3(0.,-0.42,-0.05), vec3(0.,0.10,-0.03), neckR + 0.025);
  float torso = sdEll(p - vec3(0.,-1.00,-0.06), vec3(0.62*sw, 0.62, 0.34 + br*0.012));
  torso = smin(torso, length(ps - vec3(0.52*sw, -0.63 + uBody.z, -0.06)) - 0.235, 0.20);
  torso = smin(torso, sdCap(ps, vec3(0.10,-0.36,-0.07), vec3(0.46*sw,-0.50 + uBody.z,-0.07), 0.11), 0.14);
  float o = uStyle.z;
  float cloth = torso;
  if (o < 0.5) {            // pak: V-hals
    cloth = max(torso, -(sdEll(p - vec3(0.,-0.22,0.20), vec3(0.17,0.34,0.30))));
  } else if (o < 1.5) {     // hoodie: capuchonrand
    cloth = smin(torso, sdTorus(rotX(-0.35)*(p - vec3(0.,-0.29,-0.07)), 0.225, 0.09), 0.06);
  } else if (o < 2.5) {     // T-shirt: ronde hals
    cloth = max(torso, -(length(p - vec3(0.,-0.22,0.10)) - 0.245));
  } else if (o < 3.5) {     // coltrui
    cloth = smin(torso, sdCap(p, vec3(0.,-0.34,-0.05), vec3(0.,-0.09,-0.035), neckR + 0.05), 0.05);
  } else {                  // tech-jack: opstaande kraag
    cloth = smin(torso, sdTorus(rotX(-0.2)*(p - vec3(0.,-0.21,-0.06)), 0.20, 0.05), 0.04);
  }
  skinD = smin(neck, torso + 0.014, 0.06);
  return cloth;
}

// Materiaal: 1 huid, 2 haar/doek, 3 kleding, 5 oog, 7 donker (bril/koptelefoon), 8 tanden, 9 wenkbrauw, 10 accent
vec2 map(vec3 p){
  vec2 res = vec2(1e5, 0.);
  float sk;
  float cl = bodySd(p, sk);
  res = vec2(cl, 3.);
  if (sk < res.x) res = vec2(sk, 1.);
  float bound = length(p - vec3(0.,0.42,0.)) - 0.95;
  if (bound < 0.25) {
    vec3 h = toHead(p);
    vec3 hc = vec3(abs(h.x), h.y, h.z);
    float d = skinHead(h);
    // huid van hoofd en nek vloeien samen
    if (res.y < 1.5) { res.x = smin(res.x, d, 0.07); } else { float m = smin(sk, d, 0.07); if (m < res.x) res = vec2(m, 1.); }
    float e = length(hc - eyeCenter(1.)) - eyeR();
    if (e < res.x) res = vec2(e, 5.);
    float hd = hairSd(h);
    if (hd < res.x) res = vec2(hd, 2.);
    if (uStyle.x < 4.5) {
      float by = 0.548 + (h.x < 0. ? uBrow.x : uBrow.y)*0.032;
      float t = uBrow.z*0.022;
      float b = sdCap(hc, vec3(0.07*uShape.x, by - t, 0.432), vec3(0.235*uShape.x, by + t*0.6 - 0.006, 0.378), 0.0125*uFace.y);
      if (b < res.x) res = vec2(b, 9.);
    } else {
      float by = 0.548 + (h.x < 0. ? uBrow.x : uBrow.y)*0.032;
      float t = uBrow.z*0.022;
      float b = sdCap(hc, vec3(0.07*uShape.x, by - t, 0.432), vec3(0.225*uShape.x, by + t*0.6 - 0.006, 0.384), 0.0120*uFace.y);
      if (b < res.x) res = vec2(b, 9.);
    }
    if (uMouth.x > 0.12) {
      float te = sdEll(h - vec3(0., MOUTH_Y + 0.012 + mouthCurve(h.x), 0.335), vec3(0.066*uMouth.y, 0.017, 0.04));
      if (te < res.x) res = vec2(te, 8.);
    }
    if (uAcc.x > 0.5) {
      vec3 g = hc - vec3(0.158*uShape.x, 0.405, 0.405);
      float rim = sdTorus(g.xzy, 0.098, 0.011);
      rim = min(rim, sdCap(h, vec3(-0.06,0.415,0.41), vec3(0.06,0.415,0.41), 0.009));
      rim = min(rim, sdCap(hc, vec3(0.255*uShape.x,0.415,0.39), vec3(0.40*uShape.x,0.43,0.02), 0.009));
      if (rim < res.x) res = vec2(rim, 7.);
    }
    if (uAcc.y > 0.5) {
      vec3 b = h - vec3(0.,0.43,-0.02);
      float band = max(sdTorus(b.xzy, 0.475*uShape.x, 0.028), -b.y - 0.02);
      float cup = sdEll(hc - vec3(0.435*uShape.x,0.37,-0.02), vec3(0.055,0.13,0.11));
      float hp = min(band, cup);
      if (hp < res.x) res = vec2(hp, length(hc - vec3(0.49*uShape.x,0.37,-0.02)) < 0.075 ? 10. : 7.);
    }
    if (uAcc.z > 0.5) {
      float er = length(hc - vec3(0.405*uShape.x, 0.245, 0.0)) - 0.03;
      if (er < res.x) res = vec2(er, 10.);
    }
  }
  return res;
}

vec3 normalAt(vec3 p){
  vec2 e = vec2(0.0016, -0.0016);
  return normalize(e.xyy*map(p+e.xyy).x + e.yyx*map(p+e.yyx).x + e.yxy*map(p+e.yxy).x + e.xxx*map(p+e.xxx).x);
}

void main(){
  float bob = uBody.x;
  gHead = rotZ(-uHead.z) * rotX(-uHead.y) * rotY(-uHead.x);
  vec3 ro = vec3(0., 0.02 - bob, 3.5);
  vec3 rd = normalize(vec3(uv.x*0.305, uv.y*0.305, -1.));
  // Snelle afwijzing: straal mist de bol om het hele personage
  vec3 oc = ro - vec3(0.,-0.25,0.);
  float bq = dot(oc, rd), cq = dot(oc,oc) - 1.62*1.62;
  float disc = bq*bq - cq;
  if (disc < 0.) { pixel = vec4(0.); return; }
  float t = max(0., -bq - sqrt(disc));
  float tMax = -bq + sqrt(disc);
  int steps = uFx.y > 0.5 ? 96 : 64;
  float mat = 0., near = 1e5;
  bool hit = false;
  for (int i = 0; i < steps; i++) {
    vec2 m = map(ro + rd*t);
    near = min(near, m.x / t);
    // Binnen de nauwkeurigheid = geraakt. Te ver doorgeschoten (negatief) = een stukje terug.
    if (abs(m.x) < 0.0012*t) { hit = true; mat = m.y; break; }
    t += m.x * (m.x < 0. ? 1.0 : 0.62);
    if (t > tMax) break;
  }
  float px = uBody.w;
  if (!hit) {
    float a = 1. - smoothstep(0., px*1.6, near);
    vec3 halo = uAccent * uFx.x;
    float g = uFx.x * exp(-near*38.) * 0.55;
    pixel = vec4(mix(halo, uSkin*0.6, a) * max(a, g), max(a*0.85, g));
    return;
  }
  vec3 p = ro + rd*t;
  vec3 n = normalAt(p);
  vec3 h = toHead(p);
  vec3 hc = vec3(abs(h.x), h.y, h.z);
  vec3 v = -rd;
  vec3 key = normalize(vec3(-0.35, 0.45, 0.95));
  vec3 fill = normalize(vec3(0.75, 0.15, 0.5));
  float ndl = dot(n, key);
  float ao = 1.;
  if (uFx.y > 0.5) {
    float occ = 0.;
    for (int i = 1; i <= 4; i++) { float s = 0.035*float(i); occ += (s - map(p + n*s).x) / float(i); }
    ao = clamp(1. - occ*1.15, 0.55, 1.);
  }
  vec3 base; float spec = 0.12, gloss = 24., wrap = 0.35; vec3 emis = vec3(0.);
  if (mat < 1.5) {
    base = uSkin; wrap = 0.55;
    if (length(p - vec3(0.,0.42,0.)) < 1.0 && h.z > 0.1) {
      // blos
      float blush = exp(-dot((hc - vec3(0.21*uShape.x,0.22,0.3)).xy, (hc - vec3(0.21*uShape.x,0.22,0.3)).xy) / 0.009);
      base = mix(base, base*vec3(1.12,0.86,0.86), blush*0.45);
      // baard
      if (uFace.z > 0.5) {
        float bm = smoothstep(0.03, -0.03, h.y - (0.135 + 0.62*abs(h.x)));
        float mustache = (1. - smoothstep(0.018, 0.04, abs(h.y - 0.185))) * (1. - smoothstep(0.09, 0.15, abs(h.x)));
        bm = max(bm, mustache);
        base = mix(base, mix(base, uHair, 0.9), bm * (uFace.z > 1.5 ? 0.92 : 0.42));
      }
      // lippen en mondlijn
      float mx = h.x / (0.128*uMouth.y);
      float my = h.y - (MOUTH_Y + mouthCurve(h.x)) + uMouth.x*0.012;
      float inMouth = 1. - smoothstep(0.85, 1.05, abs(mx));
      float lips = (1. - smoothstep(0.016, 0.034 + uMouth.x*0.04, abs(my)*(1. + mx*mx*1.4))) * inMouth;
      base = mix(base, uLip, lips * (uFace.w > 0.5 ? 0.85 : 0.45));
      if (uMouth.x > 0.02 && cavity(h) < 0.014) { base = vec3(0.23,0.06,0.08); spec = 0.; wrap = 0.2; }
      else { float ln = (1. - smoothstep(0.0025, 0.007, abs(my))) * inMouth * (1. - smoothstep(0.0,0.06,uMouth.x)); base = mix(base, base*0.45, ln); }
      spec = 0.16; gloss = 18.;
    }
    // warme gloed op de schaduwgrens (huid laat licht door)
    base += vec3(0.10,0.02,0.0) * smoothstep(0.35, 0., abs(ndl)) * 0.6;
  } else if (mat < 2.5) {
    base = uHair;
    if (uStyle.x < 4.5) {
      float strand = sin(h.x*46. + sin(h.y*7.)*2.5 + h.z*20.) * 0.5 + 0.5;
      base *= 0.93 + 0.12*strand;
      vec3 tng = normalize(cross(n, vec3(1.,0.,0.)));
      float aniso = pow(max(0., 1. - abs(dot(tng, normalize(key + v)))), 14.);
      emis += (uHair*0.9 + 0.25) * aniso * 0.35;
      spec = 0.05;
    } else { spec = 0.06; base *= 0.96 + 0.06*sin(h.y*40. + h.x*10.); }
  } else if (mat < 3.5) {
    base = uCloth; spec = 0.06; gloss = 10.;
    float o = uStyle.z;
    if (o < 0.5) {
      float vneck = smoothstep(0.0, 0.012, (p.y + 0.88)*0.30 - abs(p.x));
      if (p.z > 0. && vneck > 0.) {
        base = mix(base, vec3(0.93,0.94,0.97), vneck);
        if (uFace.w < 0.5) base = mix(base, uAccent, (1. - smoothstep(0.03, 0.04, abs(p.x))) * step(p.y, -0.38));
      }
      float lapel = 1. - smoothstep(0.0, 0.012, abs((p.y + 0.88)*0.30 + 0.055 - abs(p.x)));
      base = mix(base, base*0.7, lapel*step(0.,p.z));
    } else if (o < 1.5) {
      float cord = (1. - smoothstep(0.008, 0.014, abs(abs(p.x) - 0.075))) * step(p.y, -0.38) * step(-0.74, p.y) * step(0., p.z);
      base = mix(base, uAccent, cord);
    } else if (o < 2.5) {
      float ring = 1. - smoothstep(0.0, 0.014, abs(length(p - vec3(0.,-0.22,0.10)) - 0.26));
      base = mix(base, uAccent, ring*0.9);
    } else if (o > 3.5) {
      float lines = (1. - smoothstep(0.004, 0.010, abs(abs(p.x) - 0.30 - (p.y+0.76)*0.25))) * step(0., p.z);
      base = mix(base, uAccent, lines);
      emis += uAccent * lines * (0.5 + 0.5*uFx.x);
    }
  } else if (mat < 5.5) {
    float side = h.x < 0. ? -1. : 1.;
    vec3 q = normalize(h - eyeCenter(side));
    vec3 g = normalize(vec3(uEyes.y*0.42, uEyes.z*0.34, 1.));
    float ang = acos(clamp(dot(q, g), -1., 1.));
    vec3 sclera = vec3(0.97,0.96,0.95) * (0.78 + 0.22*smoothstep(0.6,-0.3,q.y));
    vec3 iris = mix(uEye*1.5 + 0.06, uEye*0.55, smoothstep(0.18, 0.5, ang));
    iris *= 0.9 + 0.1*sin(atan(q.y - g.y, q.x - g.x)*22.);
    base = mix(iris, sclera, smoothstep(0.50, 0.545, ang));
    base = mix(vec3(0.02), base, smoothstep(0.20, 0.235, ang));
    base = mix(base, base*0.35, smoothstep(0.47,0.52,ang)*(1.-smoothstep(0.52,0.57,ang))*0.8);
    float hl = 1. - smoothstep(0.07, 0.10, acos(clamp(dot(q, normalize(vec3(-0.28,0.34,1.))), -1., 1.)));
    float hl2 = 1. - smoothstep(0.03, 0.05, acos(clamp(dot(q, normalize(vec3(0.22,-0.18,1.))), -1., 1.)));
    emis += vec3(1.)*hl*0.95 + vec3(0.8)*hl2*0.5;
    spec = 0.5; gloss = 70.; wrap = 0.7;
  } else if (mat < 7.5) { base = vec3(0.07,0.08,0.10); spec = 0.6; gloss = 50.; }
  else if (mat < 8.5) { base = vec3(0.96,0.95,0.92); spec = 0.3; wrap = 0.7; }
  else if (mat < 9.5) { base = uStyle.x > 4.5 ? uSkin*0.32 : mix(uHair*0.75, uSkin*0.3, step(0.75, dot(uHair, vec3(0.33)))); spec = 0.03; }
  else { base = uAccent; emis += uAccent*(0.25 + 0.5*uFx.x); spec = 0.5; gloss = 40.; }

  float diff = pow(clamp((ndl + wrap)/(1. + wrap), 0., 1.), 1.25);
  float fl = clamp(dot(n, fill)*0.5 + 0.5, 0., 1.);
  vec3 col = base * (vec3(1.0,0.96,0.90)*diff*1.02 + vec3(0.50,0.58,0.74)*fl*0.42 + vec3(0.30,0.30,0.33));
  col *= ao;
  vec3 hv = normalize(key + v);
  col += spec * pow(max(0., dot(n, hv)), gloss) * vec3(1.,0.97,0.92) * ao;
  float rimF = pow(1. - max(0., dot(n, v)), 3.);
  col += mix(vec3(0.35,0.45,0.65), uAccent, 0.35 + 0.65*uFx.x) * rimF * (0.22 + 0.5*uFx.x) * smoothstep(-0.4, 0.5, n.y + 0.3);
  col += emis;
  col = col / (1. + 0.10*col);            // zachte toonmapping
  col = pow(col, vec3(0.86));
  pixel = vec4(clamp(col, 0., 1.), 1.);
}`;

function compile(gl: WebGL2RenderingContext, type: number, src: string): WebGLShader {
  const sh = gl.createShader(type);
  if (!sh) throw new Error("WebGL-shader kon niet worden aangemaakt");
  gl.shaderSource(sh, src);
  gl.compileShader(sh);
  if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) {
    const log = gl.getShaderInfoLog(sh);
    gl.deleteShader(sh);
    throw new Error("WebGL compilefout: " + log);
  }
  return sh;
}

export type AvatarQuality = "hoog" | "laag";

export interface LivingAvatarRenderer {
  render: (pose: AvatarPose) => void;
  /** Tekent één beeld en meet hoe lang dat echt duurt (milliseconden). */
  measure: (pose: AvatarPose) => number;
  setQuality: (q: AvatarQuality) => void;
  quality: () => AvatarQuality;
  dispose: () => void;
}

/** Bij welke meettijd (ms per beeld) de kwaliteit omlaag gaat of de eenvoudige buste het overneemt. */
export const SLOW_FRAME_MS = 28;
export const TOO_SLOW_FRAME_MS = 70;

export function chooseQuality(frameMs: number): AvatarQuality | "te_traag" {
  if (!Number.isFinite(frameMs) || frameMs < 0) return "te_traag";
  if (frameMs > TOO_SLOW_FRAME_MS) return "te_traag";
  return frameMs > SLOW_FRAME_MS ? "laag" : "hoog";
}

/** Maakt de tekenroutine; null als WebGL2 ontbreekt of de shader niet werkt op deze computer. */
export function createLivingAvatarRenderer(canvas: HTMLCanvasElement, look: AvatarLookUniforms, size: number, initial: AvatarQuality = "hoog"): LivingAvatarRenderer | null {
  let gl: WebGL2RenderingContext | null;
  try { gl = canvas.getContext("webgl2", { alpha: true, antialias: false, premultipliedAlpha: true, powerPreference: "low-power" }); }
  catch { return null; }
  if (!gl) return null;
  const gpu = gl;
  let vs: WebGLShader | undefined, fs: WebGLShader | undefined, prog: WebGLProgram | null = null, vao: WebGLVertexArrayObject | null = null;
  try {
    vs = compile(gpu, gpu.VERTEX_SHADER, VERT);
    fs = compile(gpu, gpu.FRAGMENT_SHADER, AVATAR_SDF_FRAG);
    prog = gpu.createProgram();
    if (!prog) throw new Error("Geen WebGL-programma");
    gpu.attachShader(prog, vs);
    gpu.attachShader(prog, fs);
    gpu.linkProgram(prog);
    if (!gpu.getProgramParameter(prog, gpu.LINK_STATUS)) throw new Error("WebGL linkfout: " + gpu.getProgramInfoLog(prog));
    vao = gpu.createVertexArray();
    gpu.bindVertexArray(vao);
    gpu.useProgram(prog);
    gpu.disable(gpu.DEPTH_TEST);
    const u = (name: string) => gpu.getUniformLocation(prog!, name);
    const loc = {
      head: u("uHead"), body: u("uBody"), eyes: u("uEyes"), brow: u("uBrow"), mouth: u("uMouth"), fx: u("uFx"),
    };
    gpu.uniform3fv(u("uSkin"), look.skin);
    gpu.uniform3fv(u("uHair"), look.hair);
    gpu.uniform3fv(u("uCloth"), look.cloth);
    gpu.uniform3fv(u("uAccent"), look.accent);
    gpu.uniform3fv(u("uEye"), look.eye);
    gpu.uniform3fv(u("uLip"), look.lip);
    gpu.uniform4fv(u("uShape"), look.shape);
    gpu.uniform4fv(u("uFace"), look.face);
    gpu.uniform4fv(u("uStyle"), look.style);
    gpu.uniform4fv(u("uAcc"), look.acc);

    let quality: AvatarQuality = initial;
    let px = 1;
    const resize = () => {
      const ratio = Math.min(quality === "hoog" ? 1.5 : 1, Math.max(1, typeof window === "undefined" ? 1 : window.devicePixelRatio || 1));
      px = Math.max(1, Math.round(size * ratio * (quality === "hoog" ? 1 : 0.7)));
      canvas.width = px;
      canvas.height = px;
      gpu.viewport(0, 0, px, px);
    };
    resize();

    const draw = (raw: AvatarPose) => {
      if (gpu.isContextLost()) return;
      const p = sanitizePose(raw);
      gpu.uniform3f(loc.head, p.headYaw, p.headPitch, p.headRoll);
      gpu.uniform4f(loc.body, p.bob, p.breath, p.shoulder, 0.305 * 2 / px);
      gpu.uniform4f(loc.eyes, p.blink, p.gazeX, p.gazeY, p.squint);
      gpu.uniform3f(loc.brow, p.browL, p.browR, p.browTilt);
      gpu.uniform3f(loc.mouth, p.mouthOpen, p.mouthWide, p.smile);
      gpu.uniform2f(loc.fx, p.glow, quality === "hoog" ? 1 : 0);
      gpu.clearColor(0, 0, 0, 0);
      gpu.clear(gpu.COLOR_BUFFER_BIT);
      gpu.drawArrays(gpu.TRIANGLES, 0, 3);
    };
    const one = new Uint8Array(4);

    return {
      render: draw,
      measure(pose) {
        draw(pose); // opwarmen (shader wordt soms pas bij het eerste beeld klaargezet)
        gpu.readPixels(0, 0, 1, 1, gpu.RGBA, gpu.UNSIGNED_BYTE, one);
        const start = performance.now();
        draw(pose);
        gpu.readPixels(0, 0, 1, 1, gpu.RGBA, gpu.UNSIGNED_BYTE, one); // wacht tot de GPU echt klaar is
        return performance.now() - start;
      },
      setQuality(q) {
        if (q === quality) return;
        quality = q;
        resize();
      },
      quality: () => quality,
      dispose() {
        gpu.deleteVertexArray(vao);
        gpu.deleteProgram(prog);
        gpu.deleteShader(vs!);
        gpu.deleteShader(fs!);
      },
    };
  } catch (e) {
    if (typeof console !== "undefined") console.warn("ARNET-avatar: levende weergave niet beschikbaar", e);
    if (vao) gpu.deleteVertexArray(vao);
    if (prog) gpu.deleteProgram(prog);
    if (vs) gpu.deleteShader(vs);
    if (fs) gpu.deleteShader(fs);
    return null;
  }
}
