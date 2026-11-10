import { type Avatar3DMotion, type AvatarMesh, poseAt } from "./avatar3dScene";
import { bindBustMeshes, posedBustMeshes } from "./avatarRigBinding";

const VERT = `#version 300 es
precision highp float;
layout(location=0) in vec3 position;
layout(location=1) in vec3 normal;
uniform mat4 projection;
uniform vec3 center;
uniform vec3 scaleXYZ;
uniform vec2 yawCS;
out vec3 surfaceNormal;
out vec3 worldPosition;
void main() {
  mat2 yaw = mat2(yawCS.x, -yawCS.y, yawCS.y, yawCS.x);
  vec3 p = position * scaleXYZ;
  p.xz = yaw * p.xz;
  p += center;
  vec3 n = normalize(normal / scaleXYZ);
  n.xz = yaw * n.xz;
  surfaceNormal = n;
  worldPosition = p;
  gl_Position = projection * vec4(p - vec3(0.0, 0.05, 4.5), 1.0);
}`;
const FRAG = `#version 300 es
precision highp float;
in vec3 surfaceNormal;
in vec3 worldPosition;
uniform vec3 colorRGB;
out vec4 pixel;
void main() {
  vec3 n = normalize(surfaceNormal);
  vec3 light = normalize(vec3(-0.5, 0.9, 1.6));
  float diffuse = max(0.0, dot(n, light));
  float edge = pow(1.0 - max(0.0, dot(n, vec3(0.0, 0.0, 1.0))), 2.0);
  vec3 lit = colorRGB * (0.55 + diffuse * 0.45);
  lit += vec3(0.11, 0.14, 0.20) * edge * 0.22;
  pixel = vec4(lit, 1.0);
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

function sphereGeometry(latitude = 15, longitude = 24) {
  const vertices: number[] = [], indices: number[] = [];
  for (let a = 0; a <= latitude; a++) {
    const theta = (a / latitude) * Math.PI;
    for (let b = 0; b <= longitude; b++) {
      const phi = (b / longitude) * Math.PI * 2;
      const x = Math.sin(theta) * Math.cos(phi);
      const y = Math.cos(theta);
      const z = Math.sin(theta) * Math.sin(phi);
      vertices.push(x, y, z, x, y, z);
    }
  }
  for (let a = 0; a < latitude; a++) {
    for (let b = 0; b < longitude; b++) {
      const i = a * (longitude + 1) + b;
      indices.push(i, i + longitude + 1, i + 1, i + 1, i + longitude + 1, i + longitude + 2);
    }
  }
  return { vertices: new Float32Array(vertices), indices: new Uint16Array(indices) };
}

export function makeProjection(aspect: number): Float32Array {
  const f = 1 / Math.tan((43 * Math.PI / 180) / 2);
  const near = 0.1, far = 30;
  return new Float32Array([
    f / aspect, 0, 0, 0,
    0, f, 0, 0,
    0, 0, (far + near) / (near - far), -1,
    0, 0, (2 * far * near) / (near - far), 0,
  ]);
}

function rgb(hex: string): [number, number, number] {
  const n = parseInt(hex.slice(1), 16);
  return [(n >> 16) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255];
}

export interface AvatarRenderer {
  render: (state: Avatar3DMotion, elapsed: number, moving: boolean) => void;
  dispose: () => void;
}

/** Native WebGL2: echte diepte, z-buffer en shaders, zonder extra libraries of downloads. */
export function createAvatarRenderer(canvas: HTMLCanvasElement, meshes: readonly AvatarMesh[], size: number): AvatarRenderer | null {
  let gl: WebGL2RenderingContext | null;
  try { gl = canvas.getContext("webgl2", { alpha: true, antialias: true, powerPreference: "low-power" }); }
  catch { return null; }
  if (!gl) return null;
  const gpu = gl;

  let vs: WebGLShader | undefined, fs: WebGLShader | undefined, prog: WebGLProgram | null = null;
  let vertex: WebGLBuffer | null = null, index: WebGLBuffer | null = null;
  try {
    vs = compile(gpu, gpu.VERTEX_SHADER, VERT);
    fs = compile(gpu, gpu.FRAGMENT_SHADER, FRAG);
    prog = gpu.createProgram();
    if (!prog) throw new Error("Geen WebGL-programma");
    gpu.attachShader(prog, vs);
    gpu.attachShader(prog, fs);
    gpu.linkProgram(prog);
    if (!gpu.getProgramParameter(prog, gpu.LINK_STATUS)) throw new Error("WebGL linkfout: " + gpu.getProgramInfoLog(prog));
    vertex = gpu.createBuffer();
    index = gpu.createBuffer();
    if (!vertex || !index) throw new Error("Geen WebGL-buffers");
    const g = sphereGeometry();
    gpu.bindBuffer(gpu.ARRAY_BUFFER, vertex);
    gpu.bufferData(gpu.ARRAY_BUFFER, g.vertices, gpu.STATIC_DRAW);
    gpu.bindBuffer(gpu.ELEMENT_ARRAY_BUFFER, index);
    gpu.bufferData(gpu.ELEMENT_ARRAY_BUFFER, g.indices, gpu.STATIC_DRAW);
    gpu.enableVertexAttribArray(0);
    gpu.vertexAttribPointer(0, 3, gpu.FLOAT, false, 24, 0);
    gpu.enableVertexAttribArray(1);
    gpu.vertexAttribPointer(1, 3, gpu.FLOAT, false, 24, 12);
    gpu.useProgram(prog);
    gpu.enable(gpu.DEPTH_TEST);
    gpu.depthFunc(gpu.LEQUAL);

    const uniforms = {
      projection: gpu.getUniformLocation(prog, "projection"),
      center: gpu.getUniformLocation(prog, "center"),
      scale: gpu.getUniformLocation(prog, "scaleXYZ"),
      yawCS: gpu.getUniformLocation(prog, "yawCS"),
      color: gpu.getUniformLocation(prog, "colorRGB"),
    };
    const count = g.indices.length;
    const bound = bindBustMeshes("renderer", meshes);
    const colors = meshes.map(m => rgb(m.color));
    const pixelRatio = Math.min(1.5, Math.max(1, typeof window === "undefined" ? 1 : window.devicePixelRatio || 1));
    const px = Math.max(1, Math.round(size * pixelRatio));
    canvas.width = px;
    canvas.height = px;
    gpu.viewport(0, 0, px, px);
    gpu.uniformMatrix4fv(uniforms.projection, false, makeProjection(1));

    return {
      render(state, elapsed, moving) {
        if (gpu.isContextLost()) return;
        const pose = poseAt(state, elapsed, moving);
        gpu.clearColor(0, 0, 0, 0);
        gpu.clear(gpu.COLOR_BUFFER_BIT | gpu.DEPTH_BUFFER_BIT);
        const posed = posedBustMeshes(bound, pose.yaw, pose.bob);
        // Match the CPU rig pose limits, including invalid animation timestamps.
        const yaw = Number.isFinite(pose.yaw) ? Math.max(-0.35, Math.min(0.35, pose.yaw)) : 0;
        const c = Math.cos(yaw), s = Math.sin(yaw);
        for (let i = 0; i < posed.length; i++) {
          const m = posed[i];
          const rotates = bound[i].jointIndex === 3 || bound[i].jointIndex === 4;
          gpu.uniform2f(uniforms.yawCS, rotates ? c : 1, rotates ? s : 0);
          gpu.uniform3fv(uniforms.center, m.center);
          gpu.uniform3fv(uniforms.scale, m.size);
          gpu.uniform3fv(uniforms.color, colors[i]);
          gpu.drawElements(gpu.TRIANGLES, count, gpu.UNSIGNED_SHORT, 0);
        }
      },
      dispose() {
        gpu.deleteBuffer(vertex);
        gpu.deleteBuffer(index);
        gpu.deleteProgram(prog);
        gpu.deleteShader(vs!);
        gpu.deleteShader(fs!);
      },
    };
  } catch {
    if (vertex) gpu.deleteBuffer(vertex);
    if (index) gpu.deleteBuffer(index);
    if (prog) gpu.deleteProgram(prog);
    if (vs) gpu.deleteShader(vs);
    if (fs) gpu.deleteShader(fs);
    return null;
  }
}
