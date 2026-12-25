// What three.js 0.188.0 reads from a GLB: the reference the Rust loader is compared with.
//   mkdir /tmp/x && (cd /tmp/x && npm install three@0.188.0)
//   THREE_DIR=/tmp/x node three.mjs modello.glb > modello.three.json
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const root = `${process.env.THREE_DIR}/node_modules/three`;
const load = (path) => import(pathToFileURL(`${root}/${path}`).href);
const THREE = await load("build/three.module.js");
const { GLTFLoader } = await load("examples/jsm/loaders/GLTFLoader.js");
const version = JSON.parse(readFileSync(`${root}/package.json`)).version;

globalThis.self = globalThis;
const bytes = readFileSync(process.argv[2]);
const loader = new GLTFLoader();
// Node has no image decoder: textures are not compared.
loader.register(() => ({ name: "no_images", loadTexture: () => Promise.resolve(new THREE.Texture()) }));
const gltf = await loader.parseAsync(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.length), "");
gltf.scene.updateMatrixWorld(true);

const round = (v) => Math.round(v * 1e6) / 1e6;
const list = (a) => Array.from(a, round);
const nodes = [];
gltf.scene.traverse((o) => o !== gltf.scene && nodes.push(o));
const meshes = nodes.filter((o) => o.isMesh);
const skeletons = [...new Map(meshes.filter((m) => m.isSkinnedMesh).map((m) => [m.skeleton.bones.map((b) => b.id).join(), m.skeleton])).values()];

const element = (attribute, i) => list(Array.from({ length: attribute.itemSize }, (_, c) => attribute.getComponent(i, c)));
const sample = (mesh) => {
  const g = mesh.geometry;
  const count = g.attributes.position.count;
  const picked = [...new Set([0, 1, Math.floor(count / 2) + 1, count - 1])];
  return {
    node: nodes.indexOf(mesh),
    vertices: count,
    triangles: (g.index ? g.index.count : count) / 3,
    morphs: g.morphAttributes.position?.length ?? 0,
    influences: list(mesh.morphTargetInfluences ?? []),
    specular: list(mesh.material.specularColor?.toArray().map((c) => c * mesh.material.specularIntensity) ?? [1, 1, 1]),
    ior: mesh.material.ior ?? 1.5,
    double_sided: mesh.material.side === THREE.DoubleSide,
    picked: picked.map((i) => ({
      index: i,
      position: element(g.attributes.position, i),
      normal: g.attributes.normal ? element(g.attributes.normal, i) : null,
      uv: g.attributes.uv ? element(g.attributes.uv, i) : null,
      joints: g.attributes.skinIndex ? element(g.attributes.skinIndex, i) : null,
      weights: g.attributes.skinWeight ? element(g.attributes.skinWeight, i) : null,
      morph_positions: (g.morphAttributes.position ?? []).map((a) => element(a, i)),
      morph_normals: (g.morphAttributes.normal ?? []).map((a) => element(a, i)),
      // Morphed, skinned and in the space of the scene.
      rest: list(mesh.getVertexPosition(i, new THREE.Vector3()).applyMatrix4(mesh.matrixWorld).toArray()),
    })),
  };
};

const sum = (items, f) => items.reduce((total, item) => total + f(item), 0);
const out = {
  three: version,
  nodes: nodes.length,
  meshes: meshes.length,
  vertices: sum(meshes, (m) => m.geometry.attributes.position.count),
  triangles: sum(meshes, (m) => (m.geometry.index ? m.geometry.index.count : m.geometry.attributes.position.count) / 3),
  joints: sum(skeletons, (s) => s.bones.length),
  morph_targets: sum(meshes, (m) => m.geometry.morphAttributes.position?.length ?? 0),
  inverse_bind: skeletons.map((s) => s.boneInverses.map((m) => list(m.elements))),
  node_positions: nodes.map((o) => list(new THREE.Vector3().setFromMatrixPosition(o.matrixWorld).toArray())),
  samples: meshes.map(sample),
  clips: gltf.animations.map((clip) => ({
    name: clip.name,
    duration: round(clip.duration),
    keys: sum(clip.tracks, (t) => t.times.length),
    tracks: clip.tracks.map((t) => ({
      node: nodes.findIndex((o) => [o.name, o.uuid].includes(THREE.PropertyBinding.parseTrackName(t.name).nodeName)),
      path: t.name.slice(t.name.lastIndexOf(".") + 1),
      times: list(t.times),
      values: list(t.values),
    })),
  })),
};
console.log(JSON.stringify(out));
