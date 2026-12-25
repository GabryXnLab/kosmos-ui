//! kiss3d 0.47 `OffscreenSurface`: stessa scena, senza finestra, rilettura con tre buffer. Metro del solo motore.
//! La pelle passa da un GLB creato in memoria: `set_skin` è privata, il caricatore glTF è l'unica porta.
#[path = "../../comune/misura.rs"] mod misura;
#[path = "../../comune/scena.rs"] mod scena;
use kiss3d::{context::Context, prelude::*, procedural::{IndexBuffer, RenderMesh}, window::NumSamples};
use scena::*;
use std::time::{Duration, Instant};
use wgpu::{BufferDescriptor, BufferUsages, Extent3d, MapMode, PollType, TexelCopyBufferInfo, TexelCopyBufferLayout};

fn glb() -> Vec<u8> {
    let (v, i) = corpo();
    let (mut bin, mut viste, mut acc) = (Vec::<u8>::new(), vec![], vec![]);
    let mut metti = |byte: Vec<u8>, n: usize, comp: u32, tipo: &str, extra: &str| {
        viste.push(format!(r#"{{"buffer":0,"byteOffset":{},"byteLength":{}}}"#, bin.len(), byte.len()));
        acc.push(format!(r#"{{"bufferView":{},"componentType":{comp},"count":{n},"type":"{tipo}"{extra}}}"#, viste.len() - 1));
        bin.extend(byte);
        acc.len() - 1
    };
    let b = |f: &dyn Fn(&Vertice) -> Vec<u8>| v.iter().flat_map(f).collect::<Vec<u8>>();
    metti(b(&|q| bytemuck::cast_slice(&q.p).to_vec()), v.len(), 5126, "VEC3", r#","min":[-1,0,-1],"max":[1,4,1]"#);
    metti(b(&|q| bytemuck::cast_slice(&q.n).to_vec()), v.len(), 5126, "VEC3", "");
    metti(b(&|q| q.giunti.to_vec()), v.len(), 5121, "VEC4", "");
    metti(b(&|q| q.pesi.to_vec()), v.len(), 5121, "VEC4", r#","normalized":true"#);
    metti(bytemuck::cast_slice(&i).to_vec(), i.len(), 5125, "SCALAR", "");
    let inv: Vec<[[f32; 4]; 4]> = (0..GIUNTI).map(|g| glam::Mat4::from_translation(-passo(1) * g as f32).to_cols_array_2d()).collect();
    metti(bytemuck::cast_slice(&inv).to_vec(), GIUNTI, 5126, "MAT4", "");
    const CHIAVI: usize = 65;
    let tempi: Vec<f32> = (0..CHIAVI).map(|k| k as f32 / 64. * PERIODO).collect();
    metti(bytemuck::cast_slice(&tempi).to_vec(), CHIAVI, 5126, "SCALAR", &format!(r#","min":[0],"max":[{PERIODO}]"#));
    for g in 0..GIUNTI {
        let r: Vec<[f32; 4]> = tempi.iter().map(|t| giunto(g, *t).to_array()).collect();
        metti(bytemuck::cast_slice(&r).to_vec(), CHIAVI, 5126, "VEC4", "");
    }
    let nodi: String = (0..GIUNTI).map(|g| {
        let figli = if g + 1 < GIUNTI { format!(r#","children":[{}]"#, g + 1) } else { String::new() };
        format!(r#"{{"translation":{:?}{figli}}},"#, passo(g).to_array())
    }).collect();
    let ossa = (0..GIUNTI).map(|g| g.to_string()).collect::<Vec<_>>().join(",");
    let camp = (0..GIUNTI).map(|g| format!(r#"{{"input":6,"output":{}}}"#, 7 + g)).collect::<Vec<_>>().join(",");
    let can = (0..GIUNTI).map(|g| format!(r#"{{"sampler":{g},"target":{{"node":{g},"path":"rotation"}}}}"#)).collect::<Vec<_>>().join(",");
    let mut json = format!(r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0,{GIUNTI}]}}],"nodes":[{nodi}{{"mesh":0,"skin":0}}],
"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"NORMAL":1,"JOINTS_0":2,"WEIGHTS_0":3}},"indices":4,"material":0}}]}}],
"materials":[{{"pbrMetallicRoughness":{{"baseColorFactor":[0.75,0.42,0.25,1],"metallicFactor":0,"roughnessFactor":0.45}}}}],
"skins":[{{"joints":[{ossa}],"inverseBindMatrices":5}}],"animations":[{{"samplers":[{camp}],"channels":[{can}]}}],
"buffers":[{{"byteLength":{}}}],"bufferViews":[{}],"accessors":[{}]}}"#, bin.len(), viste.join(","), acc.join(",")).into_bytes();
    while json.len() % 4 != 0 { json.push(b' ') }
    let mut o = b"glTF".to_vec();
    for n in [2, 28 + json.len() + bin.len(), json.len()] { o.extend((n as u32).to_le_bytes()) }
    o.extend(b"JSON"); o.extend(json);
    o.extend((bin.len() as u32).to_le_bytes()); o.extend(b"BIN\0"); o.extend(bin);
    o
}

fn v3(a: glam::Vec3) -> Vec3 { Vec3::from_array(a.to_array()) }

#[kiss3d::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (w, h, secondi): (u32, u32, u64) = (a[2].parse().unwrap(), a[3].parse().unwrap(), a[4].parse().unwrap());
    let mut sup = OffscreenSurface::new(w, h).await;
    sup.set_samples(NumSamples::Four);
    sup.set_shadow_resolution(2048);
    sup.set_background_color(Color::new(0.12, 0.13, 0.16, 1.));
    let mut cam = OrbitCamera3d::new_with_frustum(FOV, 0.1, 60., v3(OCCHIO), v3(MIRA));
    let mut sc = SceneNode3d::empty();
    sc.add_light(Light::directional(v3(LUCE)).with_intensity(2.5));
    let mut nodi: Vec<_> = (0..MESH).map(|k| {
        let (v, i) = mesh(k);
        let c = colore(k);
        sc.add_render_mesh(RenderMesh::new(v.iter().map(|q| q.p.into()).collect(), Some(v.iter().map(|q| q.n.into()).collect()), None,
            Some(IndexBuffer::Unified(i.chunks(3).map(|t| [t[0], t[1], t[2]]).collect()))), Vec3::ONE).set_color(Color::new(c[0], c[1], c[2], 1.))
    }).collect();
    sc.add_cube(16., 0.02, 16.).set_position(Vec3::new(0., -0.01, 0.)).set_color(Color::new(0.5, 0.52, 0.56, 1.));
    let mut corpo = sc.add_gltf_from_memory(&glb(), Vec3::ONE);
    corpo.player.play_index(0);
    corpo.player.set_looping(true);

    let cx = Context::get();
    let i = cx.adapter.get_info();
    println!("adattatore: {} | {} {} | {:?} {:?}", i.name, i.driver, i.driver_info, i.backend, i.device_type);
    let est = Extent3d { width: w, height: h, depth_or_array_layers: 1 };
    let mut giri: Vec<_> = (0..3).map(|_| (cx.device.create_buffer(&BufferDescriptor { label: None, size: (w * h * 4) as u64, usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ, mapped_at_creation: false }), None)).collect();
    let (zero, mut n, mut ultimo) = (Instant::now(), 0usize, vec![]);
    let (mut inter, mut cpu, mut gpu, mut lat, mut passi) = (vec![], vec![], vec![], vec![], String::new());
    let (mut p0, mut inizio, mut prima) = (misura::processo(), Instant::now(), Instant::now());
    let mut caldo = false;
    while inizio.elapsed() < Duration::from_secs(if caldo { secondi } else { 5 }) || !caldo {
        if !caldo && zero.elapsed() > Duration::from_secs(5) {
            println!("## kiss3d {w}x{h} {secondi} s\ncarico prima: {}", misura::carico());
            (caldo, n, p0, inizio, prima) = (true, 0, misura::processo(), Instant::now(), Instant::now());
            (inter, cpu, gpu, lat) = (vec![], vec![], vec![], vec![]);
        }
        // Il buffer più vecchio: se la GPU è indietro si aspetta qui, con due fotogrammi in volo.
        let g = &mut giri[n % 3];
        if let Some((fine, posa)) = g.1.take() {
            cx.device.poll(PollType::Wait { submission_index: Some(fine), timeout: None }).unwrap();
            ultimo = g.0.slice(..).get_mapped_range().unwrap().to_vec();
            g.0.unmap();
            lat.push(Instant::elapsed(&posa).as_secs_f64() * 1e3);
        }
        let posa_ora = Instant::now();
        let t = zero.elapsed().as_secs_f32();
        for (k, nodo) in nodi.iter_mut().enumerate() {
            let (p, r) = posa(k, t);
            nodo.set_position(v3(p));
            nodo.set_rotation(Quat::from_array(r.to_array()));
        }
        corpo.player.seek(t % PERIODO);
        corpo.player.update(0.);
        sup.render_3d(&mut sc, &mut cam).await;
        let vista = sup.output_view();
        let mut e = cx.create_command_encoder(None);
        e.copy_texture_to_buffer(vista.texture().as_image_copy(), TexelCopyBufferInfo { buffer: &g.0, layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: None } }, est);
        let fine = cx.queue.submit([e.finish()]);
        g.0.slice(..).map_async(MapMode::Read, |r| r.unwrap());
        g.1 = Some((fine, posa_ora));
        cpu.push(posa_ora.elapsed().as_secs_f64() * 1e3);
        if let Some(x) = sup.window().render_timings() {
            if let Some(g) = x.gpu_total() { gpu.push(g.as_secs_f64() * 1e3) }
            passi = format!("{:?}", x.gpu_steps);
        }
        inter.push(prima.elapsed().as_secs_f64() * 1e3);
        prima = Instant::now();
        n += 1;
    }
    let p1 = misura::processo();
    for (k, v) in [("intervallo_ms", &inter), ("cpu_disegno_ms", &cpu), ("gpu_passate_ms", &gpu), ("posa_byte_ms", &lat)] { println!("{}", misura::riga(k, v)) }
    println!("gpu_processo_ms_per_fotogramma={:.2}\npassate: {passi}", (p1.gfx_ms - p0.gfx_ms) / n as f64);
    println!("memoria_mb: pss={:.0} rss={:.0} vram={:.0} gtt={:.0}\ncarico dopo: {}\n", p1.pss_mb, p1.rss_mb, p1.vram_mb, p1.gtt_mb, misura::carico());
    image::RgbaImage::from_raw(w, h, ultimo).unwrap().save(format!("{}.png", a[5])).unwrap();
}
