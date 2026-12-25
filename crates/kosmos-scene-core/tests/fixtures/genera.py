#!/usr/bin/env python3
"""Writes modello.glb, the model the glTF tests read. Standard library only; the output is always the same bytes."""

import json
import math
import struct
import zlib
from pathlib import Path

F32, U16, U8, I16 = 5126, 5123, 5121, 5122
FORMAT = {F32: "f", U16: "H", U8: "B", I16: "h"}
WIDTH = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}

blob = bytearray()
views, accessors = [], []


def view(data):
    while len(blob) % 4:
        blob.append(0)
    views.append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(data)})
    blob.extend(data)
    return len(views) - 1


def pack(component, rows):
    flat = [v for row in rows for v in (row if isinstance(row, (list, tuple)) else [row])]
    return struct.pack(f"<{len(flat)}{FORMAT[component]}", *flat)


def accessor(rows, type_, component=F32, normalized=False, bounds=False):
    entry = {"bufferView": view(pack(component, rows)), "componentType": component, "count": len(rows), "type": type_}
    if normalized:
        entry["normalized"] = True
    if bounds:
        columns = list(zip(*rows)) if WIDTH[type_] > 1 else [rows]
        # Through f32, so that min and max are the stored values.
        f32 = lambda v: struct.unpack("<f", struct.pack("<f", v))[0]
        entry["min"] = [f32(min(c)) for c in columns]
        entry["max"] = [f32(max(c)) for c in columns]
    accessors.append(entry)
    return len(accessors) - 1


def sparse(count, changes):
    """A VEC3 accessor of zeros with a few values replaced."""
    indices = view(pack(U16, [i for i, _ in changes]))
    values = view(pack(F32, [v for _, v in changes]))
    accessors.append({
        "componentType": F32, "count": count, "type": "VEC3",
        "min": [min(0.0, *(v[a] for _, v in changes)) for a in range(3)],
        "max": [max(0.0, *(v[a] for _, v in changes)) for a in range(3)],
        "sparse": {"count": len(changes), "indices": {"bufferView": indices, "componentType": U16},
                   "values": {"bufferView": values}},
    })
    return len(accessors) - 1


def quat(axis, degrees):
    length = math.sqrt(sum(v * v for v in axis))
    half = math.radians(degrees) / 2
    return [v / length * math.sin(half) for v in axis] + [math.cos(half)]


def png(size):
    rows = b"".join(
        b"\0" + b"".join(bytes([60 * x, 60 * y, 200, 255]) for x in range(size)) for y in range(size))
    chunk = lambda kind, data: struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    header = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b"")


# Joints: a chain along +y with a side branch. World positions at rest.
JOINTS = ["hips", "spine", "chest", "head", "arm"]
WORLD = [(0.0, 1.0, 0.0), (0.0, 1.4, 0.0), (0.0, 1.8, 0.0), (0.0, 2.2, 0.0), (0.5, 1.8, 0.0)]


def tube(rings, sides, y0, y1, radius, joint_component, weight_component, color_component, morphs):
    positions, normals, uvs, colors, joints, weights, indices = [], [], [], [], [], [], []
    for r in range(rings):
        t = r / (rings - 1)
        y = y0 + (y1 - y0) * t
        for s in range(sides):
            a = 2 * math.pi * s / sides
            positions.append([radius * math.cos(a), y, radius * math.sin(a)])
            normals.append([math.cos(a), 0.0, math.sin(a)])
            uvs.append([s / sides, t])
            colors.append([1.0, 0.5 + 0.5 * t, s / sides] + ([1.0] if color_component == U8 else []))
            # Four influences that change with the height and, a little, around the ring.
            near = sorted(range(len(JOINTS)), key=lambda j: math.dist(positions[-1], WORLD[j]))[:4]
            raw = [1 / (0.05 + math.dist(positions[-1], WORLD[j]) ** 2) for j in near]
            joints.append(near)
            weights.append([w / sum(raw) for w in raw])
    for r in range(rings - 1):
        for s in range(sides):
            a, b = r * sides + s, r * sides + (s + 1) % sides
            indices += [a, a + sides, b, b, a + sides, b + sides]
    if color_component == U8:
        colors = [[round(v * 255) for v in c] for c in colors]
    if weight_component == U8:
        # Integers that add up to 255.
        stored = [[round(v * 255) for v in w] for w in weights]
        for w in stored:
            w[0] += 255 - sum(w)
        weights = stored
    attributes = {
        "POSITION": accessor(positions, "VEC3", bounds=True),
        "NORMAL": accessor(normals, "VEC3"),
        "TEXCOORD_0": accessor(uvs, "VEC2"),
        "COLOR_0": accessor(colors, "VEC4" if color_component == U8 else "VEC3", color_component, color_component == U8),
        "JOINTS_0": accessor(joints, "VEC4", joint_component),
        "WEIGHTS_0": accessor(weights, "VEC4", weight_component, weight_component == U8),
    }
    primitive = {"attributes": attributes, "indices": accessor(indices, "SCALAR", U16), "material": 0}
    if morphs:
        # "puff": dense, the upper half swells and its normals tilt.
        half = len(positions) // 2
        puff = [[p[0] * 0.5, 0.02, p[2] * 0.5] if i >= half else [0.0] * 3 for i, p in enumerate(positions)]
        tilt = [[0.0, 0.3, 0.0] if i >= half else [0.0] * 3 for i in range(len(positions))]
        # "smile": sparse, a few vertices of one ring.
        moved = [sides + s for s in (0, 1, 2, sides - 1)]
        primitive["targets"] = [
            {"POSITION": accessor(puff, "VEC3", bounds=True), "NORMAL": accessor(tilt, "VEC3")},
            {
                "POSITION": sparse(len(positions), [(i, [0.0, 0.05, 0.03]) for i in moved]),
                "NORMAL": sparse(len(positions), [(i, [0.0, 0.2, -0.1]) for i in moved]),
            },
        ]
    return primitive


def octahedron(radius):
    positions = [[radius, 0, 0], [-radius, 0, 0], [0, radius, 0], [0, -radius, 0], [0, 0, radius], [0, 0, -radius]]
    indices = [0, 2, 4, 2, 1, 4, 1, 3, 4, 3, 0, 4, 2, 0, 5, 1, 2, 5, 3, 1, 5, 0, 3, 5]
    return {"attributes": {"POSITION": accessor(positions, "VEC3", bounds=True)},
            "indices": accessor(indices, "SCALAR", U16), "material": 1}


def inverse_bind(position):
    x, y, z = position
    return [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, -x, -y, -z, 1]


body = [tube(6, 8, 0.8, 1.8, 0.25, U8, F32, U8, True), tube(4, 6, 1.8, 2.4, 0.18, U16, U8, F32, True)]
eye = [octahedron(0.06)]
# A matrix node: a quarter turn around y, scale 2, translation; column by column.
matrix = [0, 0, -2, 0, 0, 2, 0, 0, 2, 0, 0, 0, 0.1, 0.05, 0.2, 1]
nodes = [
    {"name": "rig", "children": [1], "extras": {"contract": 1, "kind": "rig"}},
    {"name": "hips", "translation": [0, 1, 0], "children": [2]},
    {"name": "spine", "translation": [0, 0.4, 0], "children": [3]},
    {"name": "chest", "translation": [0, 0.4, 0], "children": [4, 5]},
    {"name": "head", "translation": [0, 0.4, 0], "children": [7]},
    {"name": "arm", "translation": [0.5, 0, 0]},
    {"name": "body", "mesh": 0, "skin": 0},
    {"name": "eye", "mesh": 1, "matrix": matrix, "extras": {"look": True}},
]
HIPS, SPINE, CHEST, HEAD, ARM, BODY, EYE = 1, 2, 3, 4, 5, 6, 7

animations = []


def clip(name, channels):
    """channels: (node, path, interpolation, times, output accessor)."""
    samplers, out = [], []
    for node, path, interpolation, times, output in channels:
        samplers.append({"input": accessor(times, "SCALAR", bounds=True), "output": output,
                         "interpolation": interpolation})
        out.append({"sampler": len(samplers) - 1, "target": {"node": node, "path": path}})
    animations.append({"name": name, "samplers": samplers, "channels": out})


def rotations(keys, component=F32):
    rows = [quat(axis, angle) for axis, angle in keys]
    if component == I16:
        return accessor([[round(v * 32767) for v in q] for q in rows], "VEC4", I16, True)
    return accessor(rows, "VEC4")


def cubic(values, tangent, type_):
    """In-tangent, value, out-tangent of every key."""
    rows = []
    for k, value in enumerate(values):
        slope = [t * (-1) ** k for t in tangent]
        rows += [slope, value, slope]
    return accessor(rows if type_ != "SCALAR" else [r[0] for r in rows], type_)


times = [0.0, 0.25, 0.5, 0.75, 1.0]
clip("wave", [
    (HIPS, "translation", "LINEAR", times,
     accessor([[0, 1, 0], [0.1, 1.05, 0], [0, 1, 0.1], [-0.1, 0.95, 0], [0, 1, 0]], "VEC3")),
    (HIPS, "rotation", "LINEAR", times,
     rotations([((0, 1, 0), 0), ((0, 1, 0), 30), ((1, 1, 0), 45), ((0, 1, 1), -30), ((0, 1, 0), 0)])),
    (SPINE, "rotation", "LINEAR", times,
     rotations([((1, 0, 0), 0), ((1, 0, 1), 20), ((1, 0, 0), -15), ((0, 0, 1), 25), ((1, 0, 0), 0)], I16)),
    (ARM, "rotation", "LINEAR", [0.0, 0.6, 1.2],
     rotations([((0, 0, 1), 0), ((0.3, 0.2, 1), 110), ((0, 0, 1), 200)])),
])
clip("blink", [
    (BODY, "weights", "STEP", [0.0, 0.1, 0.2], accessor([0, 0, 1, 0.5, 0, 0], "SCALAR")),
    (HEAD, "scale", "STEP", [0.0, 0.15], accessor([[1, 1, 1], [1.1, 0.9, 1]], "VEC3")),
])
clip("smooth", [
    (CHEST, "rotation", "CUBICSPLINE", [0.0, 0.5, 1.5],
     cubic([quat((0, 1, 0), 0), quat((1, 2, 0), 60), quat((0, 1, 0), 0)], [0.1, 0.4, -0.2, 0.0], "VEC4")),
    (HIPS, "translation", "CUBICSPLINE", [0.0, 1.0], cubic([[0, 1, 0], [0.2, 1.1, 0]], [0.3, 0.6, 0.0], "VEC3")),
    (BODY, "weights", "CUBICSPLINE", [0.0, 1.0],
     accessor([0, 0, 0, 0, 1, 1, 1, 0, 0, 0.5, 0, 0], "SCALAR")),
])
clip("add_nod", [
    (HEAD, "rotation", "LINEAR", [0.0, 0.2, 0.4], rotations([((1, 0, 0), 0), ((1, 0, 0), 8), ((1, 0, 0), 0)])),
    (CHEST, "rotation", "LINEAR", [0.0, 0.2, 0.4], rotations([((1, 0, 0), 0), ((1, 0.2, 0), 3), ((1, 0, 0), 0)])),
])
clip("talk", [
    (BODY, "weights", "LINEAR", [0.0, 0.1, 0.3, 0.6], accessor([0, 0, 0.2, 1, 0.8, 0.3, 0, 0.25], "SCALAR")),
])

image = view(png(4))
document = {
    "asset": {"version": "2.0", "generator": "genera.py"},
    "extensionsUsed": ["KHR_materials_specular", "KHR_materials_ior"],
    "scene": 0,
    "scenes": [{"nodes": [0, BODY], "extras": {"units": "m", "up": "y"}}],
    "nodes": nodes,
    "meshes": [
        {"name": "body", "primitives": body, "weights": [0, 0.25], "extras": {"targetNames": ["puff", "smile"]}},
        {"name": "eye", "primitives": eye},
    ],
    "skins": [{
        "joints": [HIPS, SPINE, CHEST, HEAD, ARM],
        "inverseBindMatrices": accessor([inverse_bind(p) for p in WORLD], "MAT4"),
    }],
    "materials": [
        {"name": "skin", "doubleSided": True,
         "pbrMetallicRoughness": {"baseColorFactor": [0.8, 0.5, 0.2, 1], "baseColorTexture": {"index": 0},
                                  "metallicFactor": 0, "roughnessFactor": 0.6}},
        {"name": "eye", "doubleSided": True, "emissiveFactor": [0.1, 0.05, 0],
         "pbrMetallicRoughness": {"baseColorFactor": [0.02, 0.02, 0.02, 1], "metallicFactor": 0, "roughnessFactor": 0.1},
         "extensions": {"KHR_materials_specular": {"specularColorFactor": [1.4, 1.4, 1.6]},
                        "KHR_materials_ior": {"ior": 1.45}}},
    ],
    "textures": [{"source": 0}],
    "images": [{"bufferView": image, "mimeType": "image/png"}],
    "animations": animations,
    "accessors": accessors,
    "bufferViews": views,
}
while len(blob) % 4:
    blob.append(0)
document["buffers"] = [{"byteLength": len(blob)}]
text = json.dumps(document, separators=(",", ":")).encode()
text += b" " * (-len(text) % 4)
glb = struct.pack("<4sII", b"glTF", 2, 28 + len(text) + len(blob))
glb += struct.pack("<I4s", len(text), b"JSON") + text + struct.pack("<I4s", len(blob), b"BIN\0") + bytes(blob)
out = Path(__file__).with_name("modello.glb")
out.write_bytes(glb)
print(f"{out.name}: {len(glb)} bytes")
