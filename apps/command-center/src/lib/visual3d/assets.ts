// ARNET Visual Engine 3D (B229) — 3D-bestanden (GLB/glTF) laden, delen en weer vrijgeven.
// Eén bestand wordt één keer geladen, ook als meerdere agents hetzelfde personage gebruiken; elke
// weergave krijgt een eigen kopie van het skelet, maar deelt vormen en materialen. Wie loslaat, telt af;
// bij nul wordt het geheugen op de grafische kaart vrijgegeven.

import * as THREE from "three";
import { GLTFLoader, type GLTF } from "three/addons/loaders/GLTFLoader.js";
import { clone as cloneSkinned } from "three/addons/utils/SkeletonUtils.js";

export interface LoadedModel {
  scene: THREE.Object3D;
  animations: THREE.AnimationClip[];
}

/** Uit geheugen of bestand. Alleen lokale bestanden van de app of door de gebruiker gekozen bestanden. */
export async function parseGlb(data: ArrayBuffer): Promise<LoadedModel> {
  const gltf: GLTF = await new GLTFLoader().parseAsync(data, "");
  return { scene: gltf.scene, animations: gltf.animations };
}

export async function loadGlb(url: string): Promise<LoadedModel> {
  const gltf: GLTF = await new GLTFLoader().loadAsync(url);
  return { scene: gltf.scene, animations: gltf.animations };
}

/** Geeft alles van een 3D-object vrij op de grafische kaart. Geeft terug hoeveel onderdelen. */
export function disposeObject(root: THREE.Object3D): number {
  const seen = new Set<{ dispose: () => void }>();
  root.traverse((o) => {
    const mesh = o as THREE.Mesh;
    if (mesh.geometry) seen.add(mesh.geometry);
    const mats = Array.isArray(mesh.material) ? mesh.material : mesh.material ? [mesh.material] : [];
    for (const m of mats) {
      seen.add(m);
      for (const value of Object.values(m)) if (value instanceof THREE.Texture) seen.add(value);
    }
    const skinned = o as THREE.SkinnedMesh;
    if (skinned.isSkinnedMesh && skinned.skeleton) seen.add(skinned.skeleton);
  });
  for (const d of seen) d.dispose();
  return seen.size;
}

interface Entry {
  model: Promise<LoadedModel>;
  users: number;
}

const library = new Map<string, Entry>();

/** Hoeveel 3D-bestanden er nu in het geheugen staan (voor de meting en de tests). */
export function loadedModelCount(): number {
  return library.size;
}

/** Vraag een eigen kopie van een model. `load` alleen voor tests; standaard het bestand op `url`. */
export async function acquireModel(url: string, load: (url: string) => Promise<LoadedModel> = loadGlb): Promise<LoadedModel> {
  let entry = library.get(url);
  if (!entry) {
    entry = { model: load(url), users: 0 };
    library.set(url, entry);
    entry.model.catch(() => library.delete(url));
  }
  entry.users++;
  const base = await entry.model;
  return { scene: cloneSkinned(base.scene), animations: base.animations };
}

/** Kopie teruggeven. Bij de laatste gebruiker wordt het model zelf vrijgegeven. */
export async function releaseModel(url: string): Promise<void> {
  const entry = library.get(url);
  if (!entry) return;
  entry.users--;
  if (entry.users > 0) return;
  library.delete(url);
  disposeObject((await entry.model).scene);
}
