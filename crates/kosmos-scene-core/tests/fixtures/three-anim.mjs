// How three.js 0.188.0 animates the model: the reference the Rust mixer is compared with.
//   mkdir /tmp/x && (cd /tmp/x && npm install three@0.188.0)
//   THREE_DIR=/tmp/x node three-anim.mjs modello.glb > modello.anim.json
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const root = `${process.env.THREE_DIR}/node_modules/three`;
const load = (path) => import(pathToFileURL(`${root}/${path}`).href);
const THREE = await load("build/three.module.js");
const { GLTFLoader } = await load("examples/jsm/loaders/GLTFLoader.js");
const version = JSON.parse(readFileSync(`${root}/package.json`)).version;

globalThis.self = globalThis;
const bytes = readFileSync(process.argv[2]);
const parse = () => {
  const loader = new GLTFLoader();
  // Node has no image decoder: textures play no part here.
  loader.register(() => ({ name: "no_images", loadTexture: () => Promise.resolve(new THREE.Texture()) }));
  return loader.parseAsync(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.length), "");
};

const round = (v) => Math.round(v * 1e6) / 1e6;
const list = (a) => Array.from(a, round);

// The operations are `play [clip, fade, looped]`, `overlay [clip, rest, takes, weight, fade]` and `advance [dt]`.
async function run(name, ops) {
  const gltf = await parse();
  const mixer = new THREE.AnimationMixer(gltf.scene);
  const clips = Object.fromEntries(gltf.animations.map((c) => [c.name, c]));
  const taken = [];
  let current = null;
  const play = (clip, fade, looped) => {
    const next = mixer.clipAction(clips[clip]);
    const previous = current;
    next.reset().setEffectiveTimeScale(1).setEffectiveWeight(1);
    next.setLoop(looped ? THREE.LoopRepeat : THREE.LoopOnce, Infinity);
    next.clampWhenFinished = !looped;
    next.play();
    if (previous && previous !== next && fade > 0) previous.crossFadeTo(next, fade, false);
    else if (previous && previous !== next) previous.stop();
    else if (fade > 0 && !previous) next.fadeIn(fade);
    current = next;
  };
  // As an app does it: the taken bones leave the additive clip and replace the pose afterwards.
  const overlay = (name, rest, takes, weight, fade) => {
    const clip = clips[name].clone();
    const bones = takes.map((n) => gltf.scene.getObjectByName(n));
    const owner = (t) => bones.find((b) => b.name === t.name.slice(0, t.name.lastIndexOf(".")));
    const list = clip.tracks.filter(owner).map((t) => ({ bone: owner(t), prop: t.name.slice(t.name.lastIndexOf(".") + 1), at: t.createInterpolant() }));
    clip.tracks = clip.tracks.filter((t) => !owner(t));
    THREE.AnimationUtils.makeClipAdditive(clip, 0, rest ? clips[rest] : clip);
    const action = mixer.clipAction(clip);
    action.blendMode = THREE.AdditiveAnimationBlendMode;
    action.reset().setEffectiveWeight(weight).setEffectiveTimeScale(1).play();
    if (fade > 0) action.fadeIn(fade);
    if (list.length) taken.push({ action, list });
  };
  for (const [op, ...args] of ops) {
    if (op === "play") play(...args);
    else if (op === "overlay") overlay(...args);
    else {
      mixer.update(Math.fround(args[0]));
      for (const { action, list } of taken) {
        const w = action.isRunning() ? Math.min(Math.max(action.getEffectiveWeight(), 0), 1) : 0;
        if (!w) continue;
        for (const { bone, prop, at } of list) {
          const v = at.evaluate(action.time);
          if (prop === "quaternion") bone.quaternion.slerp(new THREE.Quaternion().fromArray(v), w);
          else bone[prop].lerp(new THREE.Vector3().fromArray(v), w);
        }
      }
    }
  }
  gltf.scene.updateMatrixWorld(true);
  const meshes = [];
  gltf.scene.traverse((o) => o.isMesh && meshes.push(o));
  const { skeleton } = meshes.find((m) => m.isSkinnedMesh);
  return {
    name,
    ops,
    joints: skeleton.bones.map((bone, i) => list(new THREE.Matrix4().multiplyMatrices(bone.matrixWorld, skeleton.boneInverses[i]).elements)),
    morphs: meshes.filter((m) => m.morphTargetInfluences).map((m) => list(m.morphTargetInfluences)),
  };
}

const cases = [];
for (const clip of (await parse()).animations) {
  for (const fraction of [0.07, 0.31, 0.55, 0.83, 1.37]) {
    cases.push([`${clip.name} at ${fraction}`, [["play", clip.name, 0, true], ["advance", round(clip.duration * fraction)]]]);
  }
}
cases.push(
  ["once, past the end", [["play", "smooth", 0, false], ["advance", 1], ["advance", 2]]],
  ["fade in from rest", [["play", "wave", 0.5, true], ["advance", 0.2]]],
  ["crossfade, half way", [["play", "wave", 0, true], ["advance", 0.4], ["play", "smooth", 0.5, true], ["advance", 0.25]]],
  ["three clips fading", [["play", "wave", 0, true], ["advance", 0.3], ["play", "smooth", 0.6, true], ["advance", 0.2], ["play", "blink", 0.4, true], ["advance", 0.1]]],
  ["additive rotations", [["play", "wave", 0, true], ["overlay", "add_nod", null, [], 0.6, 0], ["advance", 0.27]]],
  ["additive weights", [["play", "blink", 0, true], ["overlay", "talk", null, [], 0.6, 0], ["advance", 0.15]]],
  ["additive spline", [["play", "wave", 0, true], ["overlay", "smooth", null, [], 0.6, 0], ["advance", 0.8]]],
  ["taken, fading in", [["play", "smooth", 0, true], ["overlay", "wave", "smooth", ["arm"], 0.7, 0.5], ["advance", 0.2]]],
  ["taken", [["play", "smooth", 0, true], ["overlay", "wave", "smooth", ["arm"], 0.7, 0], ["advance", 0.45]]],
);

const out = [];
for (const [name, ops] of cases) out.push(await run(name, ops));
console.log(`{"three":"${version}","cases":[\n${out.map((c) => JSON.stringify(c)).join(",\n")}\n]}`);
