import type { AvatarPose } from "../avatarAnimator";
import { vertexSource, fragmentSource } from "./portraitShader";

const images = new Map<string, Promise<HTMLImageElement>>();
function loadImage(url: string) {
  let pending = images.get(url);
  if (!pending) {
    pending = new Promise<HTMLImageElement>((resolve, reject) => {
      const image = new Image();
      image.onload = () => resolve(image);
      image.onerror = () => { images.delete(url); reject(new Error(url)); };
      image.src = url;
    });
    images.set(url, pending);
  }
  return pending;
}

export async function preparePortrait(canvas: HTMLCanvasElement, base: string, signal?: AbortSignal) {
  // Load the room before signalling ready, but keep it as a static DOM image.
  const artworkNames = ["room", "character", "features"] as const;
  const artwork = await Promise.all(artworkNames.map(name => loadImage(base + name + ".webp")));
  if (signal?.aborted) throw new DOMException("Unmounted","AbortError");
  const gl = canvas.getContext("webgl", {alpha:true, premultipliedAlpha:false, antialias:false, depth:false, stencil:false});
  if (!gl) throw new Error("WebGL unavailable");
  const cleanup: (() => void)[] = [];
  const dispose = () => { while (cleanup.length) cleanup.pop()!(); };
  try {
    const program = gl.createProgram();
    if (!program) throw new Error("Program allocation failed");
    cleanup.push(() => gl.deleteProgram(program));
    for (const [kind, source] of [[gl.VERTEX_SHADER, vertexSource], [gl.FRAGMENT_SHADER, fragmentSource]] as const) {
      const shader = gl.createShader(kind);
      if (!shader) throw new Error("Shader allocation failed");
      cleanup.push(() => gl.deleteShader(shader));
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader) || "Shader compilation failed");
      gl.attachShader(program, shader);
    }
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) || "Link failed");
    gl.useProgram(program);
    const buffer = gl.createBuffer();
    if (!buffer) throw new Error("Buffer allocation failed");
    cleanup.push(() => gl.deleteBuffer(buffer));
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER,new Float32Array([-1,-1,1,-1,-1,1,1,1]),gl.STATIC_DRAW);
    const corner = gl.getAttribLocation(program,"corner");
    gl.enableVertexAttribArray(corner);
    gl.vertexAttribPointer(corner,2,gl.FLOAT,false,0,0);
    // Only animated artwork occupies GPU textures; the camera and room do not move.
    (["character", "features"] as const).forEach((name, i) => {
      const texture=gl.createTexture();
      if (!texture) throw new Error("Texture allocation failed");
      cleanup.push(() => gl.deleteTexture(texture));
      gl.activeTexture(gl.TEXTURE0+i);
      gl.bindTexture(gl.TEXTURE_2D,texture);
      for (const axis of [gl.TEXTURE_WRAP_S,gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D,axis,gl.CLAMP_TO_EDGE);
      for (const filter of [gl.TEXTURE_MAG_FILTER,gl.TEXTURE_MIN_FILTER]) gl.texParameteri(gl.TEXTURE_2D,filter,gl.LINEAR);
      gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA,gl.RGBA,gl.UNSIGNED_BYTE,artwork[i + 1]);
      gl.uniform1i(gl.getUniformLocation(program,name),i);
    });
    const loc=(name:string) => gl.getUniformLocation(program,name);
    const head=loc("head"), eyes=loc("eyes"), lips=loc("lips"), body=loc("body"), brows=loc("brows");
    return {dispose() {
      dispose();
      if (!canvas.isConnected && !gl.isContextLost()) gl.getExtension("WEBGL_lose_context")?.loseContext();
    }, draw(p: AvatarPose, hair: number) {
      gl.viewport(0,0,canvas.width,canvas.height);
      gl.uniform4f(head,p.headYaw,p.headPitch,p.headRoll,hair);
      gl.uniform4f(eyes,p.gazeX,p.gazeY,p.blink,0);
      gl.uniform4f(lips,p.mouthOpen,p.mouthWide,p.smile,0);
      gl.uniform4f(body,p.breath,p.shoulder,0,0);
      gl.uniform2f(brows,p.browL,p.browR);
      gl.drawArrays(gl.TRIANGLE_STRIP,0,4);
    }};
  } catch (error) { dispose(); throw error; }
}
