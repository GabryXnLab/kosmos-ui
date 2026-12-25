//! L2: la scena si disegna sul device di GPUI Fast in una `WgpuDynamicTexture`, dentro `paint`. Modi: `vuota`, `l2`.
#[path = "../../comune/misura.rs"] mod misura;
#[path = "../../comune/motore.rs"] mod motore;
#[path = "../../comune/pagina.rs"] mod pagina;
#[path = "../../comune/scena.rs"] mod scena;
use gpui::{Bounds, DevicePixels, Pixels, Window, size};
use gpui_wgpu::{WgpuContext, WgpuDynamicTexture, wgpu_context};
use pagina::{Conf, RESI, Trasporto};
use std::{sync::{Arc, Mutex, atomic::Ordering}, time::Instant};
use wgpu::*;

// Le due differenze fra le versioni: qui `open_window` torna un Task e wgpu 31 chiede la dimensione della vista.
fn aperta<T: 'static>(t: gpui::Task<T>) { t.detach() }
fn tela(d: &Device, w: u32, h: u32, n: u32, format: TextureFormat, usage: TextureUsages) -> Texture {
    d.create_texture(&TextureDescriptor { label: None, size: Extent3d { width: w, height: h, depth_or_array_layers: 1 }, mip_level_count: 1,
        sample_count: n, dimension: TextureDimension::D2, format, usage, view_formats: &[], texture_binding_view_dimension: None })
}

struct Diretto { spento: bool, w: u32, h: u32, zero: Instant, t: f32, gpu: Arc<Mutex<Vec<f64>>>, s: Option<Stato> }
struct Stato { cx: WgpuContext, tex: WgpuDynamicTexture, m: motore::Motore, risolti: Buffer }

impl Trasporto for Diretto {
    fn dipingi(&mut self, w: &mut Window, b: Bounds<Pixels>) -> Option<Instant> {
        if self.spento { return None }
        let s = self.s.get_or_insert_with(|| {
            let cx = wgpu_context().expect("contesto di GPUI Fast");
            let i = cx.adapter.get_info();
            println!("adattatore: {} | {} {} | {:?} {:?} | timestamp={} formato={:?}", i.name, i.driver, i.driver_info, i.backend, i.device_type, cx.device.features().contains(Features::TIMESTAMP_QUERY), cx.color_texture_format());
            let tex = cx.create_dynamic_texture(size(DevicePixels(self.w as i32), DevicePixels(self.h as i32))).unwrap();
            let m = motore::Motore::nuovo(&cx.device, &cx.queue, self.w, self.h, cx.color_texture_format());
            let risolti = cx.device.create_buffer(&BufferDescriptor { label: None, size: 256, usage: BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC, mapped_at_creation: false });
            Stato { cx, tex, m, risolti }
        });
        let posa = Instant::now();
        self.t = self.zero.elapsed().as_secs_f32();
        let (d, q) = (&s.cx.device, &s.cx.queue);
        s.tex.render(w, |vista| {
            let mut e = d.create_command_encoder(&Default::default());
            s.m.disegna(q, &mut e, vista, self.t);
            // Solo con la feature `tempi` (device con TIMESTAMP_QUERY): un buffer piccolo per fotogramma.
            let letto = s.m.tempi.as_ref().map(|t| {
                let buf = d.create_buffer(&BufferDescriptor { label: None, size: 16, usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ, mapped_at_creation: false });
                e.resolve_query_set(t, 0..2, &s.risolti, 0);
                e.copy_buffer_to_buffer(&s.risolti, 0, &buf, 0, 16);
                buf
            });
            q.submit([e.finish()]);
            if let Some(buf) = letto {
                let (b2, gpu, passo) = (buf.clone(), self.gpu.clone(), q.get_timestamp_period() as f64 / 1e6);
                buf.slice(..).map_async(MapMode::Read, move |r| {
                    r.unwrap();
                    let ts: [u64; 2] = bytemuck::pod_read_unaligned(&b2.slice(..).get_mapped_range().unwrap());
                    gpu.lock().unwrap().push(ts[1].wrapping_sub(ts[0]) as f64 * passo);
                });
            }
            Ok(())
        }).unwrap();
        RESI.fetch_add(1, Ordering::Relaxed);
        s.tex.paint(w, b).unwrap();
        Some(posa)
    }
    fn azzera(&mut self) { self.gpu.lock().unwrap().clear() }
    fn righe(&mut self) -> Vec<String> { vec![misura::riga("gpu_scena_ms", &self.gpu.lock().unwrap())] }
    /// La texture di GPUI non si può rileggere: stesso motore e stesso istante su una tela nostra, stesso device.
    fn png(&mut self, via: &str) {
        let Some(s) = &self.s else { return };
        let (d, q, est) = (&s.cx.device, &s.cx.queue, Extent3d { width: self.w, height: self.h, depth_or_array_layers: 1 });
        let f = s.cx.color_texture_format();
        let tela = self::tela(d, self.w, self.h, 1, f, TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC);
        let buf = d.create_buffer(&BufferDescriptor { label: None, size: (self.w * self.h * 4) as u64, usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut e = d.create_command_encoder(&Default::default());
        s.m.disegna(q, &mut e, &tela.create_view(&Default::default()), self.t);
        e.copy_texture_to_buffer(tela.as_image_copy(), TexelCopyBufferInfo { buffer: &buf, layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(self.w * 4), rows_per_image: None } }, est);
        q.submit([e.finish()]);
        buf.slice(..).map_async(MapMode::Read, |r| r.unwrap());
        d.poll(PollType::wait_indefinitely()).unwrap();
        let mut p = buf.slice(..).get_mapped_range().unwrap().to_vec();
        if f == TextureFormat::Bgra8Unorm { p.chunks_exact_mut(4).for_each(|p| p.swap(0, 2)) }
        image::RgbaImage::from_raw(self.w, self.h, p).unwrap().save(via).unwrap();
    }
}

fn main() {
    let c = Conf::da_argomenti();
    let tr = Diretto { spento: c.modo == "vuota", w: c.w, h: c.h, zero: Instant::now(), t: 0., gpu: Default::default(), s: None };
    pagina::avvia(c, tr);
}
