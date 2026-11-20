/** Inverse deformation in the artist's 1254px portrait coordinate system.
 * The room is a static DOM image. Only the transparent character uses bone/feature warps.
 */
export const vertexSource = `
attribute vec2 corner;
varying vec2 uv;
void main() {
  uv = corner * vec2(.5,-.5) + .5;
  gl_Position = vec4(corner,0.,1.);
}`;

export const fragmentSource = `
precision highp float;
varying vec2 uv;
uniform sampler2D character, features;
uniform vec4 head, eyes, lips, body;
uniform vec2 brows;

float region(vec2 p, vec2 c, vec2 r) {
  return 1. - smoothstep(.55,1.,length((p-c)/r));
}
vec4 feature(vec2 p) {
  return texture2D(features,(p-vec2(400.,520.))/vec2(480.,420.));
}
vec4 eyelid(vec4 color,vec2 p,vec2 center,float slope) {
  vec2 local=p-center;
  local.y-=slope*local.x;
  float weight=region(local,vec2(0.),vec2(98.,61.));
  if(weight<.001) return color;
  float blink=eyes.z;
  float inside=region(local,vec2(0.),vec2(65.,36.));
  vec2 source=p-vec2(eyes.x*9.,eyes.y*5.)*inside;
  // Squeeze the visible aperture while the upper eyelid travels down.
  source.y+=(local.y-19.)*blink*.85*inside;
  vec4 openEye=texture2D(character,source/1254.);
  vec2 lid=p;
  lid.y+=(1.-blink)*44.;
  float edge=mix(-62.,63.,blink);
  float cover=(1.-smoothstep(edge-4.,edge+4.,local.y)) * smoothstep(0.,.19,blink);
  return mix(color,mix(openEye,feature(lid),cover),weight);
}
void main() {
  vec2 p=uv*1254.;
  float headWeight=1.-smoothstep(845.,1085.,p.y);
  float torsoWeight=smoothstep(780.,1110.,p.y);
  float hairWeight=max(region(p,vec2(350.,740.),vec2(130.,250.)),
                       region(p,vec2(977.,705.),vec2(97.,225.)));
  p.y-=body.x*4.+body.y*torsoWeight*100.;
  p.x-=(head.x*93.+(p.y-870.)*head.z*.43)*headWeight;
  p.y-=(head.y*58.-(p.x-640.)*head.z*.43)*headWeight;
  p.x-=hairWeight*head.w;
  float face=region(p,vec2(655.,649.),vec2(278.,310.));
  p.x-=head.x*45.*face;
  p.y-=7.*brows.x*region(p,vec2(510.,540.),vec2(102.,53.));
  p.y-=7.*brows.y*region(p,vec2(765.,510.),vec2(116.,57.));
  // The smile corners, lip width and jaw share a continuous falloff.
  vec2 mouth=p-vec2(667.,806.);
  float mouthZone=region(mouth,vec2(0.,15.),vec2(145.,96.));
  p.x-=mouth.x*(lips.y-1.)*.42*mouthZone;
  p.y+=(lips.z-.3)*10.*smoothstep(30.,84.,abs(mouth.x))*mouthZone;
  float seam=812.-.15*(p.x-658.)-.0011*(p.x-658.)*(p.x-658.);
  float halfWidth=(p.x-665.)/93.;
  float aperture=lips.x*40.*max(0.,1.-halfWidth*halfWidth);
  float y=p.y-seam;
  vec2 skin=p;
  skin.y-=aperture*smoothstep(-2.,4.,y)*mouthZone;
  vec4 fg=texture2D(character,clamp(skin/1254.,0.,1.));
  if(aperture>.35 && y>=0. && y<aperture) {
    // Map reconstructed teeth, tongue and cavity into the current lip opening.
    vec2 cavity=vec2(671.+halfWidth*76.,813.-halfWidth*9.+y/aperture*(65.-30.*halfWidth*halfWidth));
    fg=mix(fg,feature(cavity),smoothstep(0.,1.2,min(y,aperture-y)));
  }
  fg=eyelid(fg,p,vec2(509.,623.),.12);
  fg=eyelid(fg,p,vec2(778.,595.),-.20);
  // The browser composites the transparent moving character over the static room.
  gl_FragColor=fg;
}`;
