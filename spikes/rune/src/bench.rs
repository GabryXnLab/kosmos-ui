//! ms per fotogramma, headless e offscreen come `pinch_bench` di Rune: a ogni passo lo stato cambia, quindi vista,
//! diff, layout e preparazione del disegno girano per intero (lo stesso caso del contatore di Kosmos, che misura
//! render + prepaint + paint di GPUI). Tempo CPU del thread (`rune::thread_cpu_ns`) e tempo a muro fino alla fine
//! della GPU (lavapipe, CPU).

use rune::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer};
use rune::text::TextSystem;
use rune::{Env, Runtime};

fn cpu() -> f64 { rune::thread_cpu_ns().unwrap_or(0.0) / 1e6 }

use crate::{FAMILIES, FONTS, SIZE, State, view};

fn stats(name: &str, mut v: Vec<f64>) {
    v.sort_by(f64::total_cmp);
    let mean = v.iter().sum::<f64>() / v.len() as f64;
    let p = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
    println!("{name:<28} n={} media={mean:.3} p50={:.3} p95={:.3} max={:.3} ms", v.len(), p(0.5), p(0.95), p(1.0));
}

pub fn run(frames: usize) {
    if cfg!(debug_assertions) { eprintln!("bench in debug: usare --release"); }
    let scale = std::env::var("RUNE_DASH_SCALE").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0f32);
    let gpu = Gpu::headless();
    let mut renderer = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
    let out = Offscreen::new(&gpu.device, (SIZE.0 * scale) as u32, (SIZE.1 * scale) as u32);
    let mut rt = Runtime::with_text(State::default(), view, SIZE, Env::new(true, scale), TextSystem::new(FONTS, FAMILIES));
    let mut draw = |rt: &mut Runtime<State>| {
        renderer.upload_images(&gpu.device, &gpu.queue, &mut rt.images);
        renderer.prepare(&gpu.device, &gpu.queue, &mut rt.text.atlas, &rt.instances, (out.width, out.height));
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        renderer.draw(&mut encoder, &out.view, rt.clear_color());
        renderer.submit(&gpu.queue, encoder);
    };
    let t0 = std::time::Instant::now();
    rt.frame(0.0);
    draw(&mut rt);
    gpu.device.poll(wgpu::PollType::wait_indefinitely()).ok();
    println!("primo fotogramma (con GPU): {:.1} ms", t0.elapsed().as_secs_f64() * 1e3);
    for _ in 0..60 { rt.frame(1.0 / 60.0); }
    let (mut cpu_rt, mut cpu_enc, mut wall) = (vec![], vec![], vec![]);
    for _ in 0..frames {
        let w0 = std::time::Instant::now();
        let c0 = cpu();
        rt.update(|s, _| s.tick += 1);
        rt.frame(1.0 / 60.0);
        let c1 = cpu();
        draw(&mut rt);
        let c2 = cpu();
        gpu.device.poll(wgpu::PollType::wait_indefinitely()).ok();
        cpu_rt.push(c1 - c0);
        cpu_enc.push(c2 - c1);
        wall.push(w0.elapsed().as_secs_f64() * 1e3);
    }
    println!("istanze disegnate: {}", rt.instances.len());
    stats("CPU vista+layout (runtime)", cpu_rt);
    stats("CPU prepare+encode", cpu_enc);
    stats("muro, GPU compresa", wall);
}
