// ARNET Visual Engine 3D (B229) — een klein, zelfgemaakt 3D-proefpersonage.
// Bedoeld om de hele route te bewijzen zonder een bestand van buiten: maken → als GLB opslaan → laden →
// skelet en gezichtsvormen vinden → animatie afspelen → vrijgeven. Het is GEEN avatar van ARIA en wordt
// nergens als zodanig getoond.

import * as THREE from "three";
import { GLTFExporter } from "three/addons/exporters/GLTFExporter.js";

/** Een eenvoudige figuur: romp, hals en hoofd aan een skelet, met twee gezichtsvormen en een "idle"-animatie. */
export function buildTestFigure(): { scene: THREE.Group; clips: THREE.AnimationClip[] } {
  const scene = new THREE.Group();
  scene.name = "ARNET-proeffiguur";
  const root = new THREE.Bone(); root.name = "Root";
  const spine = new THREE.Bone(); spine.name = "Spine"; spine.position.y = 0.6;
  const neck = new THREE.Bone(); neck.name = "Neck"; neck.position.y = 0.45;
  const head = new THREE.Bone(); head.name = "Head"; head.position.y = 0.2;
  root.add(spine); spine.add(neck); neck.add(head);
  const bones = [root, spine, neck, head];

  // Lichaam: een afgeronde cilinder; elk punt hangt aan het dichtstbijzijnde bot (zacht overlopend).
  const body = new THREE.CylinderGeometry(0.22, 0.32, 1.25, 16, 10);
  body.translate(0, 0.62, 0);
  const pos = body.attributes.position;
  const skinIndex: number[] = [], skinWeight: number[] = [];
  for (let i = 0; i < pos.count; i++) {
    const y = pos.getY(i);
    const t = Math.max(0, Math.min(1, (y - 0.6) / 0.6));
    skinIndex.push(1, 2, 0, 0);
    skinWeight.push(1 - t, t, 0, 0);
  }
  body.setAttribute("skinIndex", new THREE.Uint16BufferAttribute(skinIndex, 4));
  body.setAttribute("skinWeight", new THREE.Float32BufferAttribute(skinWeight, 4));
  const bodyMesh = new THREE.SkinnedMesh(body, new THREE.MeshStandardMaterial({ color: 0x1e2a4a, roughness: 0.6 }));
  bodyMesh.name = "Romp";
  bodyMesh.add(root);
  bodyMesh.bind(new THREE.Skeleton(bones));
  scene.add(bodyMesh);

  // Hoofd: bol met twee gezichtsvormen ("jawOpen" en "eyeBlinkLeft"), hangt aan het hoofdbot.
  const headGeo = new THREE.SphereGeometry(0.2, 24, 16);
  const base = headGeo.attributes.position;
  const jaw = new Float32Array(base.count * 3), blink = new Float32Array(base.count * 3);
  for (let i = 0; i < base.count; i++) {
    const y = base.getY(i), x = base.getX(i);
    if (y < -0.05) jaw[i * 3 + 1] = -0.06 * Math.min(1, (-0.05 - y) / 0.1);
    if (x < 0 && y > 0.02 && y < 0.08) blink[i * 3 + 1] = -0.02;
  }
  headGeo.morphAttributes.position = [new THREE.Float32BufferAttribute(jaw, 3), new THREE.Float32BufferAttribute(blink, 3)];
  headGeo.morphTargetsRelative = true;
  const headMesh = new THREE.Mesh(headGeo, new THREE.MeshStandardMaterial({ color: 0xe9b99a, roughness: 0.5 }));
  headMesh.name = "Hoofd";
  headMesh.position.y = 0.12;
  headMesh.morphTargetDictionary = { jawOpen: 0, eyeBlinkLeft: 1 };
  headMesh.morphTargetInfluences = [0, 0];
  head.add(headMesh);

  // Rustig ademen en een klein hoofdknikje, 3 seconden, herhalend.
  const times = [0, 1.5, 3];
  const q = (x: number) => new THREE.Quaternion().setFromEuler(new THREE.Euler(x, 0, 0)).toArray();
  const idle = new THREE.AnimationClip("idle", 3, [
    new THREE.QuaternionKeyframeTrack("Spine.quaternion", times, [...q(0), ...q(0.04), ...q(0)]),
    new THREE.QuaternionKeyframeTrack("Neck.quaternion", times, [...q(0), ...q(-0.06), ...q(0)]),
  ]);
  return { scene, clips: [idle] };
}

/** Sla een 3D-object met animaties op als GLB (binair glTF). */
export async function toGlb(scene: THREE.Object3D, clips: THREE.AnimationClip[]): Promise<ArrayBuffer> {
  const result = await new GLTFExporter().parseAsync(scene, { binary: true, animations: clips });
  if (!(result instanceof ArrayBuffer)) throw new Error("GLB verwacht");
  return result;
}
