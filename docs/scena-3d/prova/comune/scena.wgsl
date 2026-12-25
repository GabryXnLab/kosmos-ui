struct Quadro { vp: mat4x4f, luce_vp: mat4x4f, occhio: vec4f, luce: vec4f }
struct Oggetto { m: mat4x4f, colore: vec4f }
@group(0) @binding(0) var<uniform> q: Quadro;
@group(0) @binding(1) var<storage, read> oggetti: array<Oggetto>;
@group(0) @binding(2) var<storage, read> ossa: array<mat4x4f>;
@group(1) @binding(0) var ombra: texture_depth_2d;
@group(1) @binding(1) var confronto: sampler_comparison;

struct In { @location(0) p: vec3f, @location(1) n: vec3f, @location(2) g: vec4u, @location(3) w: vec4f, @builtin(instance_index) i: u32 }
struct Out { @builtin(position) pos: vec4f, @location(0) mondo: vec3f, @location(1) n: vec3f, @location(2) @interpolate(flat) i: u32 }

fn matrice(v: In, pelle: bool) -> mat4x4f {
    if pelle { return ossa[v.g.x] * v.w.x + ossa[v.g.y] * v.w.y + ossa[v.g.z] * v.w.z + ossa[v.g.w] * v.w.w; }
    return oggetti[v.i].m;
}
fn vertice(v: In, pelle: bool) -> Out {
    let m = matrice(v, pelle);
    let mondo = m * vec4f(v.p, 1.0);
    return Out(q.vp * mondo, mondo.xyz, (m * vec4f(v.n, 0.0)).xyz, v.i);
}
@vertex fn rigida(v: In) -> Out { return vertice(v, false); }
@vertex fn pelle(v: In) -> Out { return vertice(v, true); }
@vertex fn ombra_rigida(v: In) -> @builtin(position) vec4f { return q.luce_vp * (matrice(v, false) * vec4f(v.p, 1.0)); }
@vertex fn ombra_pelle(v: In) -> @builtin(position) vec4f { return q.luce_vp * (matrice(v, true) * vec4f(v.p, 1.0)); }

@fragment fn colore(v: Out) -> @location(0) vec4f {
    let n = normalize(v.n);
    let l = -normalize(q.luce.xyz);
    let e = normalize(q.occhio.xyz - v.mondo);
    let c = q.luce_vp * vec4f(v.mondo + n * 0.02, 1.0);
    let uv = c.xy * vec2f(0.5, -0.5) + 0.5;
    var s = 0.0;
    for (var x = -1; x <= 1; x++) { for (var y = -1; y <= 1; y++) {
        s += textureSampleCompareLevel(ombra, confronto, uv + vec2f(f32(x), f32(y)) / f32(textureDimensions(ombra).x), c.z - 0.0015);
    } }
    s /= 9.0;
    // Lambert e GGX con ruvidità fissa 0,45
    let h = normalize(l + e);
    let nl = max(dot(n, l), 0.0); let nh = max(dot(n, h), 0.0); let ne = max(dot(n, e), 0.001);
    let a2 = 0.041; let d = nh * nh * (a2 - 1.0) + 1.0; let k = 0.263;
    let spec = a2 / (3.1416 * d * d) * 0.25 / ((nl * (1.0 - k) + k) * (ne * (1.0 - k) + k)) * 0.04;
    let base = oggetti[v.i].colore.rgb;
    let lin = base * (0.22 + 0.10 * n.y) + (base * 0.85 + spec * 3.0) * nl * s;
    // Il bersaglio non è sRGB (come quello di GPUI): la codifica sta qui, uguale in L1 e L2.
    return vec4f(select(1.055 * pow(lin, vec3f(1.0 / 2.4)) - 0.055, lin * 12.92, lin <= vec3f(0.0031308)), 1.0);
}
