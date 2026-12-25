use std::{collections::BTreeSet, fs};

use kosmos_scene_core::{
    Interpolation, Mesh, Model, Node, NodeId, SceneError, Tint, TrackValues, glam::DMat4, glam::DVec3, load_glb,
};
use serde_json::{Value, json};

const MODEL: &[u8] = include_bytes!("../fixtures/modello.glb");
/// Written by `fixtures/three.mjs`.
const THREE: &str = include_str!("../fixtures/modello.three.json");

fn model() -> Model {
    load_glb(MODEL).expect("the fixture loads")
}

fn numbers(value: &Value) -> Vec<f64> {
    value.as_array().expect("a list").iter().map(|v| v.as_f64().expect("a number")).collect()
}

fn count(value: &Value) -> usize {
    value.as_u64().expect("a count") as usize
}

#[track_caller]
fn near(found: &[f32], expected: &Value, tolerance: f64, what: &str) {
    let expected = numbers(expected);
    assert_eq!(found.len(), expected.len(), "{what}");
    let ok = found.iter().zip(&expected).all(|(a, b)| (f64::from(*a) - b).abs() <= tolerance);
    assert!(ok, "{what}: {found:?} instead of {expected:?}");
}

fn narrow(p: DVec3) -> [f32; 3] {
    p.as_vec3().to_array()
}

/// Displacement of one vertex in a target.
fn displacement(vertices: &[u32], values: &[[f32; 3]], vertex: u32) -> [f32; 3] {
    vertices.iter().position(|&v| v == vertex).map_or([0.0; 3], |at| values[at])
}

/// A vertex morphed, skinned and in the space of the scene.
fn rest(model: &Model, node: &Node, mesh: &Mesh, world: &[Option<DMat4>], at: DMat4, vertex: usize) -> [f32; 3] {
    let mut p = DVec3::from_array(mesh.positions[vertex].map(f64::from));
    for (morph, weight) in mesh.morphs.iter().zip(&node.morph_weights) {
        let delta = displacement(&morph.vertices, &morph.positions, vertex as u32);
        p += DVec3::from_array(delta.map(f64::from)) * f64::from(*weight);
    }
    let (Some(skin), Some(weights)) = (node.skin.and_then(|s| model.scene.skin(s)), &mesh.skin) else {
        return narrow(at.transform_point3(p));
    };
    let skinned = weights.joints[vertex]
        .iter()
        .zip(weights.weights[vertex])
        .map(|(&joint, weight)| {
            let joint = usize::from(joint);
            let bind = kosmos_scene_core::glam::Mat4::from_cols_array_2d(&skin.inverse_bind[joint]).as_dmat4();
            let world = world[skin.joints[joint].index()].expect("visible joint");
            (world * bind).transform_point3(p) * f64::from(weight)
        })
        .sum();
    narrow(skinned)
}

fn flat(values: &TrackValues) -> (&'static str, Vec<f32>) {
    match values {
        TrackValues::Position(v) => ("position", v.as_flattened().to_vec()),
        TrackValues::Rotation(v) => ("quaternion", v.as_flattened().to_vec()),
        TrackValues::Scale(v) => ("scale", v.as_flattened().to_vec()),
        TrackValues::Morph { weights, .. } => ("morphTargetInfluences", weights.clone()),
    }
}

fn assert_like_three(model: &Model, three: &Value) {
    let scene = &model.scene;
    let nodes: Vec<(NodeId, &Node)> = scene.nodes().collect();
    let meshes: Vec<_> = nodes.iter().filter(|(_, n)| n.mesh.is_some()).collect();
    let mesh_of = |n: &Node| scene.mesh(n.mesh.expect("a mesh node")).expect("known mesh");
    let joints: BTreeSet<_> = meshes.iter().filter_map(|(_, n)| n.skin).collect();
    assert_eq!(nodes.len(), count(&three["nodes"]), "nodes");
    assert_eq!(meshes.len(), count(&three["meshes"]), "meshes");
    let total = |f: &dyn Fn(&Mesh) -> usize| meshes.iter().map(|(_, n)| f(mesh_of(n))).sum::<usize>();
    assert_eq!(total(&|m| m.positions.len()), count(&three["vertices"]), "vertices");
    assert_eq!(total(&|m| m.triangle_count()), count(&three["triangles"]), "triangles");
    assert_eq!(total(&|m| m.morphs.len()), count(&three["morph_targets"]), "morph targets");
    let joint_count: usize = joints.iter().map(|&s| scene.skin(s).expect("known skin").joints.len()).sum();
    assert_eq!(joint_count, count(&three["joints"]), "joints");
    for (skin, expected) in joints.iter().zip(three["inverse_bind"].as_array().expect("skins")) {
        for (found, expected) in scene.skin(*skin).expect("known skin").inverse_bind.iter().zip(expected.as_array().expect("matrices")) {
            near(found.as_flattened(), expected, 1e-5, "inverse bind");
        }
    }

    let mut world = Vec::new();
    scene.world_matrices(&mut world);
    for ((id, _), expected) in nodes.iter().zip(three["node_positions"].as_array().expect("nodes")) {
        let at = world[id.index()].expect("visible").w_axis.truncate();
        near(&narrow(at), expected, 1e-5, "node position");
    }

    for ((id, node), sample) in meshes.iter().zip(three["samples"].as_array().expect("samples")) {
        let mesh = mesh_of(node);
        let order = nodes.iter().position(|(other, _)| other == id);
        assert_eq!(order, Some(count(&sample["node"])), "order of the nodes");
        assert_eq!(mesh.positions.len(), count(&sample["vertices"]));
        assert_eq!(mesh.triangle_count(), count(&sample["triangles"]));
        assert_eq!(mesh.morphs.len(), count(&sample["morphs"]));
        let mut influences = node.morph_weights.clone();
        influences.resize(mesh.morphs.len(), 0.0);
        near(&influences, &sample["influences"], 1e-5, "default weights");
        let material = node.material.and_then(|m| scene.material(m)).expect("a material");
        near(&material.specular, &sample["specular"], 1e-5, "specular");
        near(&[material.ior], &json!([sample["ior"]]), 1e-5, "ior");
        assert_eq!(material.double_sided, sample["double_sided"] == true);
        for picked in sample["picked"].as_array().expect("vertices") {
            let i = count(&picked["index"]);
            near(&mesh.positions[i], &picked["position"], 1e-5, "position");
            if !picked["normal"].is_null() {
                near(&mesh.normals.as_ref().expect("normals")[i], &picked["normal"], 1e-5, "normal");
            }
            if !picked["uv"].is_null() {
                near(&mesh.uvs.as_ref().expect("uvs")[i], &picked["uv"], 1e-5, "uv");
            }
            if !picked["joints"].is_null() {
                let skin = mesh.skin.as_ref().expect("skin weights");
                near(&skin.weights[i], &picked["weights"], 1e-5, "weights");
                for ((joint, weight), expected) in skin.joints[i].iter().zip(skin.weights[i]).zip(numbers(&picked["joints"])) {
                    assert!(weight == 0.0 || f64::from(*joint) == expected, "joint of vertex {i}");
                }
            }
            for (number, morph) in mesh.morphs.iter().enumerate() {
                let found = displacement(&morph.vertices, &morph.positions, i as u32);
                near(&found, &picked["morph_positions"][number], 1e-5, "morph position");
                if picked["morph_normals"].as_array().is_some_and(|n| !n.is_empty()) {
                    let normals = morph.normals.as_ref().expect("morph normals");
                    let found = displacement(&morph.vertices, normals, i as u32);
                    near(&found, &picked["morph_normals"][number], 1e-5, "morph normal");
                }
            }
            let at = world[id.index()].expect("visible");
            near(&rest(model, node, mesh, &world, at, i), &picked["rest"], 1e-4, "rest position");
        }
    }

    let clips = three["clips"].as_array().expect("clips");
    assert_eq!(model.clips.len(), clips.len(), "clips");
    for (clip, expected) in model.clips.iter().zip(clips) {
        assert_eq!(clip.name, expected["name"].as_str().expect("a name"));
        near(&[clip.duration_s], &json!([expected["duration"]]), 1e-5, "duration");
        let tracks = expected["tracks"].as_array().expect("tracks");
        assert_eq!(clip.tracks.len(), tracks.len(), "tracks of {}", clip.name);
        assert_eq!(clip.tracks.iter().map(|t| t.times.len()).sum::<usize>(), count(&expected["keys"]), "keys");
        for (track, expected) in clip.tracks.iter().zip(tracks) {
            let (path, values) = flat(&track.values);
            assert_eq!(expected["path"], path, "{}", clip.name);
            let order = nodes.iter().position(|(id, _)| *id == track.node);
            assert_eq!(order, Some(count(&expected["node"])), "target of {path} in {}", clip.name);
            near(&track.times, &expected["times"], 1e-5, "times");
            near(&values, &expected["values"], 1e-4, "values");
        }
    }
}

#[test]
fn the_model_reads_like_three() {
    assert_like_three(&model(), &serde_json::from_str(THREE).expect("valid JSON"));
}

#[test]
fn what_three_does_not_check() {
    let model = model();
    let scene = &model.scene;
    assert_eq!(model.extras.as_deref().map(|e| serde_json::from_str(e).ok()), Some(Some(json!({"units": "m", "up": "y"}))));
    let named = |name: &str| scene.nodes().find(|(_, n)| &*n.name == name).expect("a node with that name");
    assert_eq!(model.node_extras.len(), 2);
    assert!(model.node_extras[&named("rig").0].contains("\"contract\""));
    let (_, part) = named("body_0");
    let mesh = scene.mesh(part.mesh.expect("a mesh")).expect("known mesh");
    assert_eq!(mesh.morphs.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(), ["puff", "smile"]);
    // Only what moves: the upper half for the dense target, the four stored ones for the sparse one.
    assert_eq!(mesh.morphs.iter().map(|m| m.vertices.len()).collect::<Vec<_>>(), [mesh.positions.len() / 2, 4]);
    // Linear 0.5 is sRGB 188.
    assert_eq!(mesh.colors.as_ref().map(|c| c[0]), Some([255, 188, 0, 255]));
    let material = scene.material(part.material.expect("a material")).expect("known material");
    assert_eq!(material.base, Tint::Srgb([231, 188, 124, 255]));
    let texture = scene.image(material.texture.expect("a texture")).expect("known image");
    assert_eq!((texture.size(), &texture.rgba()[4..8]), ([4, 4], &[60, 0, 200, 255][..]));
    assert!(scene.nodes().all(|(_, n)| n.skin.is_some() == n.name.starts_with("body_")));
    let kinds: BTreeSet<_> = model.clips.iter().flat_map(|c| &c.tracks).map(|t| format!("{:?}", t.interpolation)).collect();
    assert_eq!(kinds.len(), 3);
    let cubic = model.clips[2].tracks.iter().all(|t| t.interpolation == Interpolation::CubicSpline);
    assert!(cubic, "the third clip is the cubic one");
    assert!(scene.bounds().is_some());
}

/// The model with its JSON changed, and the BIN chunk as it is.
fn edited(change: impl FnOnce(&mut Value)) -> Result<Model, SceneError> {
    let length = u32::from_le_bytes(MODEL[12..16].try_into().expect("four bytes")) as usize;
    let mut document: Value = serde_json::from_slice(&MODEL[20..20 + length]).expect("valid JSON");
    change(&mut document);
    load_glb(&glb(&document, &MODEL[28 + length..]))
}

fn glb(document: &Value, bin: &[u8]) -> Vec<u8> {
    let mut text = serde_json::to_vec(document).expect("serializable");
    text.resize(text.len().next_multiple_of(4), b' ');
    let mut glb = b"glTF\x02\0\0\0".to_vec();
    glb.extend(((28 + text.len() + bin.len()) as u32).to_le_bytes());
    for (kind, data) in [(b"JSON", text.as_slice()), (b"BIN\0", bin)] {
        glb.extend((data.len() as u32).to_le_bytes());
        glb.extend(kind);
        glb.extend(data);
    }
    glb
}

type Change = fn(&mut Value);

#[test]
fn a_broken_file_says_why() {
    assert!(edited(|_| ()).is_ok());
    let cases: [(&str, Change); 12] = [
        ("external buffers", |d| d["buffers"][0]["uri"] = json!("other.bin")),
        ("external images", |d| d["images"][0] = json!({"uri": "skin.png"})),
        ("KHR_draco_mesh_compression", |d| d["extensionsRequired"] = json!(["KHR_draco_mesh_compression"])),
        ("cycle", |d| {
            d["nodes"][0]["children"] = json!([]);
            d["nodes"][4]["children"] = json!([7, 1]);
        }),
        ("two parents", |d| d["nodes"][4]["children"] = json!([7, 5])),
        ("child node", |d| d["nodes"][4]["children"] = json!([99])),
        ("joint is not a node", |d| d["skins"][0]["joints"][0] = json!(99)),
        ("skin does not have", |d| d["skins"][0]["joints"] = json!([1, 2])),
        ("accessor 99", |d| d["meshes"][0]["primitives"][0]["attributes"]["NORMAL"] = json!(99)),
        ("buffer view", |d| d["bufferViews"][0]["byteLength"] = json!(u64::MAX)),
        ("more data", |d| d["accessors"][0]["count"] = json!(u64::MAX)),
        ("triangle", |d| d["meshes"][0]["primitives"][0]["mode"] = json!(1)),
    ];
    for (reason, change) in cases {
        match edited(change) {
            Err(SceneError::Gltf(text)) => assert!(text.contains(reason), "{text} does not say {reason}"),
            other => panic!("{reason}: {:?}", other.map(|_| "a model")),
        }
    }
    // Indices out of the vertices are refused by the scene itself.
    let out_of_range = edited(|d| {
        let positions = d["meshes"][1]["primitives"][0]["attributes"]["POSITION"].as_u64().expect("an index");
        d["accessors"][positions as usize]["count"] = json!(3);
    });
    assert!(matches!(out_of_range, Err(SceneError::IndexOutOfRange { .. })));
}

/// Whatever loads must hold together.
fn assert_sound(model: &Model) {
    let mut world = Vec::new();
    model.scene.world_matrices(&mut world);
    model.scene.bounds();
    for (_, node) in model.scene.nodes() {
        let Some(mesh) = node.mesh.and_then(|m| model.scene.mesh(m)) else { continue };
        if let (Some(skin), Some(weights)) = (node.skin.and_then(|s| model.scene.skin(s)), &mesh.skin) {
            assert!(weights.joints.iter().flatten().all(|&j| usize::from(j) < skin.joints.len()));
        }
    }
    assert!(model.clips.iter().flat_map(|c| &c.tracks).all(|t| model.scene.node(t.node).is_some()));
}

#[test]
fn a_truncated_file_is_an_error() {
    for length in (0..MODEL.len()).step_by(13).chain([MODEL.len() - 1]) {
        assert!(load_glb(&MODEL[..length]).is_err(), "{length} bytes");
        // The same cut with a header that agrees with it: the damage reaches the chunks.
        if length >= 12 {
            let mut bytes = MODEL[..length].to_vec();
            bytes[8..12].copy_from_slice(&(length as u32).to_le_bytes());
            assert!(load_glb(&bytes).is_err(), "{length} bytes, header rewritten");
        }
    }
}

#[test]
fn corrupted_bytes_never_panic() {
    let mut seed = 0x2545_f491_4f6c_dd1d_u64;
    let mut random = move |below: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % below as u64) as usize
    };
    let json = u32::from_le_bytes(MODEL[12..16].try_into().expect("four bytes")) as usize;
    for round in 0..400 {
        let mut bytes = MODEL.to_vec();
        // Half of the rounds hit the JSON with another digit, which keeps it readable: indices, counts and offsets move.
        if round % 2 == 0 {
            let digits: Vec<usize> = (20..20 + json).filter(|&i| bytes[i].is_ascii_digit()).collect();
            for _ in 0..1 + random(3) {
                bytes[digits[random(digits.len())]] = b'0' + random(10) as u8;
            }
        } else {
            for _ in 0..1 + random(8) {
                let at = random(bytes.len());
                bytes[at] = random(256) as u8;
            }
        }
        if let Ok(model) = load_glb(&bytes) {
            assert_sound(&model);
        }
    }
}

/// By hand, on a real model: `KOSMOS_GLB=<file.glb> [KOSMOS_GLB_THREE=<its three.mjs output>]`, then
/// `cargo test -p kosmos-scene-core --test it real_model -- --ignored --nocapture`.
#[test]
#[ignore = "needs a real file: KOSMOS_GLB"]
fn a_real_model() {
    // ermetico: ignorato, solo a mano
    let Ok(path) = std::env::var("KOSMOS_GLB") else { return };
    let model = load_glb(&fs::read(path).expect("readable file")).expect("the model loads");
    assert_sound(&model);
    let meshes: Vec<&Mesh> = model.scene.nodes().filter_map(|(_, n)| model.scene.mesh(n.mesh?)).map(|m| &**m).collect();
    let tracks: Vec<usize> = model.clips.iter().map(|c| c.tracks.len()).collect();
    println!(
        "nodes {}, primitives {}, vertices {}, triangles {}, morph targets (largest) {}, clips {}, tracks {tracks:?}",
        model.scene.nodes().count(),
        meshes.len(),
        meshes.iter().map(|m| m.positions.len()).sum::<usize>(),
        meshes.iter().map(|m| m.triangle_count()).sum::<usize>(),
        meshes.iter().map(|m| m.morphs.len()).max().unwrap_or(0),
        model.clips.len(),
    );
    // ermetico: ignorato, solo a mano
    if let Ok(three) = std::env::var("KOSMOS_GLB_THREE") {
        let three = serde_json::from_str(&fs::read_to_string(three).expect("readable file")).expect("valid JSON");
        assert_like_three(&model, &three);
        println!("same as three");
    }
}

const F32: u32 = 5126;
const U32: u32 = 5125;
const U8: u32 = 5121;

/// A file built by hand: the BIN chunk and what points into it.
#[derive(Default)]
struct Build {
    bin: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
}

impl Build {
    fn view(&mut self, bytes: &[u8]) -> usize {
        self.bin.resize(self.bin.len().next_multiple_of(4), 0);
        self.views.push(json!({"buffer": 0, "byteOffset": self.bin.len(), "byteLength": bytes.len()}));
        self.bin.extend(bytes);
        self.views.len() - 1
    }

    fn accessor(&mut self, accessor: Value) -> usize {
        self.accessors.push(accessor);
        self.accessors.len() - 1
    }

    /// An accessor over `bytes`.
    fn stored(&mut self, component: u32, kind: &str, count: usize, bytes: &[u8]) -> usize {
        let view = self.view(bytes);
        self.accessor(json!({"bufferView": view, "componentType": component, "type": kind, "count": count}))
    }

    /// Positions of `vertices` vertices, all in the origin.
    fn positions(&mut self, vertices: usize) -> usize {
        self.stored(F32, "VEC3", vertices, &vec![0; vertices * 12])
    }

    /// An accessor without bytes: `count` zeros.
    fn empty(&mut self, component: u32, kind: &str, count: usize) -> usize {
        self.accessor(json!({"componentType": component, "type": kind, "count": count}))
    }

    fn load(mut self, mut document: Value) -> Result<Model, SceneError> {
        self.bin.resize(self.bin.len().next_multiple_of(4), 0);
        document["asset"] = json!({"version": "2.0"});
        document["buffers"] = json!([{"byteLength": self.bin.len()}]);
        document["bufferViews"] = Value::Array(self.views);
        document["accessors"] = Value::Array(self.accessors);
        load_glb(&glb(&document, &self.bin))
    }
}

#[track_caller]
fn refused(result: Result<Model, SceneError>, reason: &str) {
    match result {
        Err(SceneError::Gltf(text)) => assert!(text.contains(reason), "{text} does not say {reason}"),
        other => panic!("{reason}: {:?}", other.map(|_| "a model")),
    }
}

/// A square RGBA PNG of zeros, a few thousand times smaller than its pixels: one deflate block of fixed codes, a zero
/// and then copies of the byte before.
fn png(side: u32) -> Vec<u8> {
    let raw = (side as usize * 4 + 1) * side as usize;
    let (mut data, mut held, mut bits) = (vec![0x78, 0x01], 0_u64, 0);
    let mut put = |data: &mut Vec<u8>, code: u64, length: u32| {
        held |= code << bits;
        bits += length;
        while bits >= 8 {
            data.push(held as u8);
            (held, bits) = (held >> 8, bits - 8);
        }
    };
    // Huffman codes go from their highest bit, everything else from the lowest.
    let code = |value: u64, length: u32| value.reverse_bits() >> (64 - length);
    put(&mut data, 0b011, 3);
    put(&mut data, code(0x30, 8), 8);
    for _ in 0..(raw - 1) / 258 {
        put(&mut data, code(0xc5, 8), 8);
        put(&mut data, 0, 5);
    }
    for _ in 0..(raw - 1) % 258 {
        put(&mut data, code(0x30, 8), 8);
    }
    put(&mut data, 0, 7);
    put(&mut data, 0, 7);
    data.extend((((raw % 65521) as u32) << 16 | 1).to_be_bytes());
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = [side.to_be_bytes(), side.to_be_bytes()].concat();
    header.extend([8, 6, 0, 0, 0]);
    for (kind, data) in [(b"IHDR", header), (b"IDAT", data), (b"IEND", Vec::new())] {
        out.extend((data.len() as u32).to_be_bytes());
        let body = [kind.as_slice(), &data].concat();
        let crc = !body.iter().fold(!0_u32, |crc, &byte| {
            (0..8).fold(crc ^ u32::from(byte), |c, _| (c >> 1) ^ (0xedb8_8320 & 0_u32.wrapping_sub(c & 1)))
        });
        out.extend(body);
        out.extend(crc.to_be_bytes());
    }
    out
}

/// One mesh with a primitive per image, every image a `side`×`side` PNG over the same bytes.
fn textured(side: u32, images: usize) -> Result<Model, SceneError> {
    let mut file = Build::default();
    let position = file.positions(3);
    let view = file.view(&png(side));
    let primitives: Vec<_> = (0..images).map(|i| json!({"attributes": {"POSITION": position}, "material": i})).collect();
    let textured = |i: usize| json!({"pbrMetallicRoughness": {"baseColorTexture": {"index": i}}});
    file.load(json!({
        "nodes": [{"mesh": 0}],
        "meshes": [{"primitives": primitives}],
        "materials": (0..images).map(textured).collect::<Vec<_>>(),
        "textures": (0..images).map(|i| json!({"source": i})).collect::<Vec<_>>(),
        "images": vec![json!({"bufferView": view, "mimeType": "image/png"}); images],
    }))
}

#[test]
fn images_have_a_limit_of_pixels() {
    let model = textured(2048, 1).expect("a compressed texture loads");
    let (_, node) = model.scene.nodes().next().expect("a node");
    let material = node.material.and_then(|m| model.scene.material(m)).expect("a material");
    let image = material.texture.and_then(|t| model.scene.image(t)).expect("an image");
    assert_eq!((image.size(), image.rgba().iter().all(|&b| b == 0)), ([2048, 2048], true));
    // 151 million pixels out of some hundreds of kilobytes.
    refused(textured(4096, 9), "too many pixels");
}

/// `nodes` nodes showing the same mesh.
fn instances(nodes: usize) -> Value {
    json!(vec![json!({"mesh": 0}); nodes])
}

#[test]
fn what_is_repeated_is_paid() {
    // Default weights copied into every node.
    let mut file = Build::default();
    let position = file.positions(3);
    let primitive = json!({"attributes": {"POSITION": position}, "targets": vec![json!({}); 3000]});
    let mesh = json!({"primitives": [primitive], "weights": vec![0; 3000]});
    refused(file.load(json!({"nodes": instances(3000), "meshes": [mesh]})), "more data");
    // The name of a node copied into the child of every primitive.
    let mut file = Build::default();
    let position = file.positions(3);
    let primitives = vec![json!({"attributes": {"POSITION": position}}); 1000];
    let node = json!({"mesh": 0, "name": "n".repeat(100_000)});
    refused(file.load(json!({"nodes": [node], "meshes": [{"primitives": primitives}]})), "more data");
    // The name of a morph target copied into the mesh of every primitive.
    let mut file = Build::default();
    let position = file.positions(3);
    let primitives = vec![json!({"attributes": {"POSITION": position}, "targets": [{}]}); 1000];
    let mesh = json!({"primitives": primitives, "extras": {"targetNames": ["t".repeat(100_000)]}});
    refused(file.load(json!({"nodes": [{"mesh": 0}], "meshes": [mesh]})), "more data");
}

#[test]
fn an_accessor_of_another_length_is_refused_before_it_is_read() {
    let semantics = [("NORMAL", "VEC3"), ("TEXCOORD_0", "VEC2"), ("COLOR_0", "VEC4"), ("JOINTS_0", "VEC4")];
    for (semantic, kind) in semantics.into_iter().chain([("WEIGHTS_0", "VEC4"), ("target", "VEC3")]) {
        let mut file = Build::default();
        let position = file.positions(3);
        let component = if semantic == "JOINTS_0" { U8 } else { F32 };
        let long = file.empty(component, kind, 1_000_000_000);
        let mut primitive = json!({"attributes": {"POSITION": position}});
        match semantic {
            "target" => primitive["targets"] = json!([{"POSITION": long}]),
            "JOINTS_0" | "WEIGHTS_0" => {
                primitive["attributes"]["JOINTS_0"] = json!(file.stored(U8, "VEC4", 3, &[0; 12]));
                primitive["attributes"]["WEIGHTS_0"] = json!(file.stored(F32, "VEC4", 3, &[0; 48]));
                primitive["attributes"][semantic] = json!(long);
            }
            _ => primitive["attributes"][semantic] = json!(long),
        }
        let result = file.load(json!({"nodes": [{"mesh": 0}], "meshes": [{"primitives": [primitive]}]}));
        refused(result, "one value per vertex");
    }
    // Indices have no length to agree with: the budget answers, and it is a small multiple of the file.
    let mut file = Build::default();
    let position = file.positions(90_000);
    let indices = file.empty(U32, "SCALAR", 9_000_000);
    let primitive = json!({"attributes": {"POSITION": position}, "indices": indices});
    refused(file.load(json!({"nodes": [{"mesh": 0}], "meshes": [{"primitives": [primitive]}]})), "more data");
}

/// Loads in a time that work proportional to the file leaves far behind.
fn quickly(file: Build, document: Value) -> Model {
    // ermetico: solo un tetto largo al tempo, mai un valore (1-2 s; senza il limite oltre 150)
    let start = std::time::Instant::now();
    let model = file.load(document).expect("the file loads");
    let taken = start.elapsed();
    assert!(taken.as_secs() < 60, "{taken:?}");
    model
}

#[test]
fn a_target_without_accessors_costs_no_work_per_vertex() {
    let mut file = Build::default();
    let position = file.positions(300_000);
    let primitive = json!({"attributes": {"POSITION": position}, "targets": vec![json!({}); 5000]});
    let model = quickly(file, json!({"nodes": [{"mesh": 0}], "meshes": [{"primitives": [primitive]}]}));
    let (_, node) = model.scene.nodes().next().expect("a node");
    let mesh = node.mesh.and_then(|m| model.scene.mesh(m)).expect("a mesh");
    assert!(mesh.morphs.len() == 5000 && mesh.morphs.iter().all(|m| m.vertices.is_empty()));
}

#[test]
fn a_shared_mesh_is_scanned_once() {
    let mut file = Build::default();
    let position = file.positions(90_000);
    let joints = file.stored(U8, "VEC4", 90_000, &vec![0; 90_000 * 4]);
    let weights = file.stored(F32, "VEC4", 90_000, &vec![0; 90_000 * 16]);
    let attributes = json!({"POSITION": position, "JOINTS_0": joints, "WEIGHTS_0": weights});
    let extras = json!({"targetNames": vec!["name"; 20_000]});
    let mesh = json!({"primitives": [{"attributes": attributes}], "extras": extras});
    let mut nodes = vec![json!({"mesh": 0, "skin": 0}); 5000];
    nodes.push(json!({}));
    let model = quickly(file, json!({"nodes": nodes, "meshes": [mesh], "skins": [{"joints": [5000]}]}));
    assert!(model.scene.nodes().filter(|(_, n)| n.skin.is_some()).count() == 5000);
}

#[test]
fn a_matrix_with_a_column_of_zeros_hides_its_node() {
    // A quarter turn around y and a translation, with every choice of axes flattened.
    let columns = [[0.0, 0.0, -2.0], [0.0, 3.0, 0.0], [4.0, 0.0, 0.0]];
    for mask in 1..8 {
        let scale: Vec<f64> = (0..3).map(|i| if mask >> i & 1 == 1 { 0.0 } else { [2.0, 3.0, 4.0][i] }).collect();
        let mut matrix = vec![0.0; 16];
        for (i, column) in columns.iter().enumerate() {
            let kept = if mask >> i & 1 == 1 { 0.0 } else { 1.0 };
            matrix[i * 4..i * 4 + 3].copy_from_slice(&column.map(|v| v * kept));
        }
        matrix[12..].copy_from_slice(&[1.0, 2.0, 3.0, 1.0]);
        let file = Build::default();
        let model = file.load(json!({"nodes": [{"matrix": matrix}]})).unwrap_or_else(|e| panic!("{scale:?}: {e}"));
        let mut world = Vec::new();
        model.scene.world_matrices(&mut world);
        let found = world[0].expect("visible").to_cols_array();
        let near = found.iter().zip(&matrix).all(|(a, b)| (a - b).abs() < 1e-6);
        assert!(near, "{scale:?}: {found:?}");
    }
}

#[test]
fn many_sparse_targets_cost_what_they_store() {
    const VERTICES: usize = 10_002;
    let mut file = Build::default();
    let position = file.positions(VERTICES);
    let targets: Vec<_> = (0..200_u32)
        .map(|target| {
            let indices: Vec<u8> = (0..10).flat_map(|i| (target + i * 100).to_le_bytes()).collect();
            let values: Vec<u8> = (0..30).flat_map(|i| if i % 3 == 1 { 1.0_f32 } else { 0.0 }.to_le_bytes()).collect();
            let sparse = json!({"count": 10, "indices": {"bufferView": file.view(&indices), "componentType": U32},
                "values": {"bufferView": file.view(&values)}});
            let accessor = json!({"componentType": F32, "type": "VEC3", "count": VERTICES, "sparse": sparse});
            let accessor = file.accessor(accessor);
            json!({"POSITION": accessor, "NORMAL": accessor})
        })
        .collect();
    let primitive = json!({"attributes": {"POSITION": position}, "targets": targets});
    let model = file.load(json!({"nodes": [{"mesh": 0}], "meshes": [{"primitives": [primitive]}]})).expect("loads");
    let (_, node) = model.scene.nodes().next().expect("a node");
    let mesh = node.mesh.and_then(|m| model.scene.mesh(m)).expect("a mesh");
    assert_eq!(mesh.morphs.len(), 200);
    for (target, morph) in mesh.morphs.iter().enumerate() {
        assert_eq!(morph.vertices, (0..10).map(|i| target as u32 + i * 100).collect::<Vec<_>>());
        assert_eq!(morph.positions, vec![[0.0, 1.0, 0.0]; 10]);
        assert_eq!(morph.normals.as_deref(), Some(morph.positions.as_slice()));
    }
}
