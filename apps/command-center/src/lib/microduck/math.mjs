// Overgenomen uit de ARIA-3D-module (glTF-lezer en animatiespeler), zonder wijzigingen.
export const clamp=(x,a,b)=>Math.max(a,Math.min(b,x));
export const mix=(a,b,t)=>a+(b-a)*t;
export const vadd=(a,b)=>a.map((x,i)=>x+b[i]);
export const vsub=(a,b)=>a.map((x,i)=>x-b[i]);
export const vmul=(a,s)=>a.map(x=>x*s);
export const dot=(a,b)=>a.reduce((s,x,i)=>s+x*b[i],0);
export const cross=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
export const length=a=>Math.hypot(...a);
export const norm=a=>vmul(a,1/(length(a)||1));
export const identity=()=>new Float32Array([1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1]);
export function mul(a,b){const o=new Float32Array(16);for(let c=0;c<4;c++)for(let r=0;r<4;r++)for(let k=0;k<4;k++)o[c*4+r]+=a[k*4+r]*b[c*4+k];return o;}
export function invert(a){const rows=Array.from({length:4},(_,r)=>[...Array.from({length:4},(_,c)=>a[c*4+r]),...Array.from({length:4},(_,c)=>+(c===r))]);for(let c=0;c<4;c++){let p=c;for(let r=c+1;r<4;r++)if(Math.abs(rows[r][c])>Math.abs(rows[p][c]))p=r;if(Math.abs(rows[p][c])<1e-12)throw Error("Singular matrix");[rows[c],rows[p]]=[rows[p],rows[c]];const q=rows[c][c];for(let j=0;j<8;j++)rows[c][j]/=q;for(let r=0;r<4;r++)if(r!==c){const t=rows[r][c];for(let j=0;j<8;j++)rows[r][j]-=t*rows[c][j];}}const o=new Float32Array(16);for(let r=0;r<4;r++)for(let c=0;c<4;c++)o[c*4+r]=rows[r][4+c];return o;}
export function transform(m,p,w=1){const o=Array.from({length:4},(_,r)=>m[r]*p[0]+m[4+r]*p[1]+m[8+r]*p[2]+m[12+r]*w);return w&&o[3]&&o[3]!==1?o.slice(0,3).map(x=>x/o[3]):o.slice(0,3);}
export const qnorm=q=>q.map(x=>x/(Math.hypot(...q)||1));
export const qconj=q=>[-q[0],-q[1],-q[2],q[3]];
export function qmul(a,b){const [x,y,z,w]=a,[X,Y,Z,W]=b;return [w*X+x*W+y*Z-z*Y,w*Y-x*Z+y*W+z*X,w*Z+x*Y-y*X+z*W,w*W-x*X-y*Y-z*Z];}
export function qslerp(a,b,t){let c=dot(a,b);if(c<0){b=b.map(x=>-x);c=-c;}if(c>.9995)return qnorm(a.map((x,i)=>mix(x,b[i],t)));const angle=Math.acos(clamp(c,-1,1)),s=Math.sin(angle);return a.map((x,i)=>(x*Math.sin((1-t)*angle)+b[i]*Math.sin(t*angle))/s);}
export function qbetween(a,b){a=norm(a);b=norm(b);const d=dot(a,b);if(d<-.999999){let axis=cross(a,[1,0,0]);if(length(axis)<.01)axis=cross(a,[0,1,0]);return [...norm(axis),0];}return qnorm([...cross(a,b),1+d]);}
export function qaxis(axis,angle){return [...vmul(norm(axis),Math.sin(angle/2)),Math.cos(angle/2)];}
export function qrotate(q,p){const t=vmul(cross(q.slice(0,3),p),2);return vadd(p,vadd(vmul(t,q[3]),cross(q.slice(0,3),t)));}
export function compose(t=[0,0,0],q=[0,0,0,1],s=[1,1,1]){const [x,y,z,w]=q,[xx,yy,zz]=[x*x,y*y,z*z],xy=x*y,xz=x*z,yz=y*z,wx=w*x,wy=w*y,wz=w*z;return new Float32Array([(1-2*(yy+zz))*s[0],2*(xy+wz)*s[0],2*(xz-wy)*s[0],0,2*(xy-wz)*s[1],(1-2*(xx+zz))*s[1],2*(yz+wx)*s[1],0,2*(xz+wy)*s[2],2*(yz-wx)*s[2],(1-2*(xx+yy))*s[2],0,...t,1]);}
export function qmatrix(m){const sx=Math.hypot(m[0],m[1],m[2]),sy=Math.hypot(m[4],m[5],m[6]),sz=Math.hypot(m[8],m[9],m[10]);const a=m[0]/sx,b=m[4]/sy,c=m[8]/sz,d=m[1]/sx,e=m[5]/sy,f=m[9]/sz,g=m[2]/sx,h=m[6]/sy,i=m[10]/sz,tr=a+e+i;let q;if(tr>0){let s=Math.sqrt(tr+1)*2;q=[(h-f)/s,(c-g)/s,(d-b)/s,s/4];}else if(a>e&&a>i){let s=Math.sqrt(1+a-e-i)*2;q=[s/4,(b+d)/s,(c+g)/s,(h-f)/s];}else if(e>i){let s=Math.sqrt(1+e-a-i)*2;q=[(b+d)/s,s/4,(f+h)/s,(c-g)/s];}else{let s=Math.sqrt(1+i-a-e)*2;q=[(c+g)/s,(f+h)/s,s/4,(d-b)/s];}return qnorm(q);}
export function perspective(fov,aspect,near=.01,far=100){const f=1/Math.tan(fov/2),o=new Float32Array(16);o[0]=f/aspect;o[5]=f;o[10]=(far+near)/(near-far);o[11]=-1;o[14]=2*far*near/(near-far);return o;}
export function lookAt(eye,target,up=[0,1,0]){const z=norm(vsub(eye,target)),x=norm(cross(up,z)),y=cross(z,x);return new Float32Array([...x,0,...y,0,...z,0,...eye,1]);}
export function cameraMatrices(aspect,eye=[0,.50,1.65],target=[0,.49,0]){const world=lookAt(eye,target),view=invert(world),projection=perspective(.62,aspect);return {world,view,projection,vp:mul(projection,view),inverseVP:invert(mul(projection,view)),eye};}
export function screenTarget(x,y,rect,inverseVP,z=0){if(![x,y,rect.left,rect.top,rect.width,rect.height].every(Number.isFinite)||rect.width<=0||rect.height<=0)throw Error("Invalid viewport or target");const nx=(x-rect.left)/rect.width*2-1,ny=1-(y-rect.top)/rect.height*2;const a=transform(inverseVP,[nx,ny,-1]),b=transform(inverseVP,[nx,ny,1]),d=vsub(b,a);if(Math.abs(d[2])<1e-8)throw Error("Target plane is parallel to the camera ray");return vadd(a,vmul(d,(z-a[2])/d[2]));}
export function solveTwoBone(a,target,l1,l2,pole=[0,0,1]){if(!(l1>0&&l2>0)||![...a,...target,...pole].every(Number.isFinite))throw Error("Invalid IK input");const direction=norm(vsub(target,a)),distance=clamp(length(vsub(target,a)),Math.abs(l1-l2)+1e-5,l1+l2-1e-5);let perpendicular=vsub(pole,vmul(direction,dot(pole,direction)));if(length(perpendicular)<1e-5)perpendicular=cross(direction,[0,1,0]);if(length(perpendicular)<1e-5)perpendicular=cross(direction,[1,0,0]);perpendicular=norm(perpendicular);const along=(distance*distance+l1*l1-l2*l2)/(2*distance),height=Math.sqrt(Math.max(0,l1*l1-along*along));return {elbow:vadd(a,vadd(vmul(direction,along),vmul(perpendicular,height))),wrist:vadd(a,vmul(direction,distance)),clamped:Math.abs(distance-length(vsub(target,a)))>1e-4};}
