//! L1: device wgpu proprio su un thread di resa, tre buffer di rilettura, `paint_image` nella finestra GPUI.
//! Modi: `vuota` (pagina senza 3D), `atlante` (immagine sintetica nuova a ogni fotogramma), `l1`.
#[path = "../../comune/misura.rs"] mod misura;
#[path = "../../comune/motore.rs"] mod motore;
#[path = "../../comune/pagina.rs"] mod pagina;
#[path = "../../comune/scena.rs"] mod scena;
use gpui::{Bounds, Corners, Pixels, RenderImage, Window};
use image::{Frame, RgbaImage};
use pagina::{Conf, RESI, Trasporto};
use std::{sync::{Arc, Mutex, atomic::Ordering, mpsc::*}, thread, time::Instant};
use wgpu::*;

// Le due differenze fra le versioni: qui `open_window` torna un Result e la texture non ha il campo della vista.
fn aperta<T, E: std::fmt::Debug>(r: Result<T, E>) { r.map(|_| ()).unwrap() }
fn tela(d: &Device, w: u32, h: u32, n: u32, format: TextureFormat, usage: TextureUsages) -> Texture {
    d.create_texture(&TextureDescriptor { label: None, size: Extent3d { width: w, height: h, depth_or_array_layers: 1 }, mip_level_count: 1,
        sample_count: n, dimension: TextureDimension::D2, format, usage, view_formats: &[] })
}

struct Fatto { img: Arc<RenderImage>, posa: Instant }
#[derive(Default)]
struct Condiviso { pronto: Mutex<Option<Fatto>>, gpu: Mutex<Vec<f64>>, lettura: Mutex<Vec<f64>>, giro: Mutex<Vec<f64>> }

struct Immagini { via: Option<SyncSender<()>>, c: Arc<Condiviso>, corrente: Option<Arc<RenderImage>>, da_togliere: Option<Arc<RenderImage>> }

impl Trasporto for Immagini {
    fn dipingi(&mut self, w: &mut Window, b: Bounds<Pixels>) -> Option<Instant> {
        self.via.as_ref()?.try_send(()).ok();
        if let Some(i) = self.da_togliere.take() { w.drop_image(i).unwrap() }
        let nuovo = self.c.pronto.lock().unwrap().take();
        let posa = nuovo.map(|f| { self.da_togliere = self.corrente.replace(f.img); f.posa });
        if let Some(i) = &self.corrente { w.paint_image(b, b, Corners::default(), i.clone(), 0, false).unwrap() }
        posa
    }
    fn azzera(&mut self) { for v in [&self.c.gpu, &self.c.lettura, &self.c.giro] { v.lock().unwrap().clear() } }
    fn righe(&mut self) -> Vec<String> {
        [("gpu_scena_ms", &self.c.gpu), ("copia_da_buffer_ms", &self.c.lettura), ("posa_immagine_pronta_ms", &self.c.giro)]
            .map(|(k, v)| misura::riga(k, &v.lock().unwrap())).into()
    }
    fn png(&mut self, via: &str) {
        let Some(i) = &self.corrente else { return };
        let (s, mut p) = (i.size(0), i.as_bytes(0).unwrap().to_vec());
        p.chunks_exact_mut(4).for_each(|p| p.swap(0, 2));
        RgbaImage::from_raw(s.width.0 as u32, s.height.0 as u32, p).unwrap().save(via).unwrap();
    }
}

fn immagine(w: u32, h: u32, byte: Vec<u8>) -> Arc<RenderImage> {
    Arc::new(RenderImage::new(vec![Frame::new(RgbaImage::from_raw(w, h, byte).unwrap())]))
}

fn sintetico(rx: Receiver<()>, c: Arc<Condiviso>, w: u32, h: u32) {
    let mut k = 0u8;
    for () in rx {
        let posa = Instant::now();
        k = k.wrapping_add(3);
        *c.pronto.lock().unwrap() = Some(Fatto { img: immagine(w, h, vec![k | 1; (w * h * 4) as usize]), posa });
    }
}

struct Giro { buf: Buffer, tempi: Buffer, posa: Instant, fine: SubmissionIndex }

fn resa(rx: Receiver<()>, c: Arc<Condiviso>, w: u32, h: u32) {
    assert!(w % 64 == 0, "righe allineate a 256 byte");
    let ist = Instance::new(InstanceDescriptor { backends: Backends::VULKAN, ..InstanceDescriptor::new_without_display_handle() });
    let ad = pollster::block_on(ist.request_adapter(&RequestAdapterOptions { power_preference: PowerPreference::HighPerformance, ..Default::default() })).unwrap();
    let i = ad.get_info();
    println!("adattatore: {} | {} {} | {:?} {:?} | timestamp={}", i.name, i.driver, i.driver_info, i.backend, i.device_type, ad.features().contains(Features::TIMESTAMP_QUERY));
    let (d, q) = pollster::block_on(ad.request_device(&DeviceDescriptor { required_features: ad.features() & Features::TIMESTAMP_QUERY, required_limits: ad.limits(),
        // Come GPUI: con `Performance` (predefinito) i blocchi di memoria presi in anticipo sono molto più grandi.
        memory_hints: if std::env::var_os("MEMORIA_AMPIA").is_some() { MemoryHints::Performance } else { MemoryHints::MemoryUsage }, ..Default::default() })).unwrap();
    let m = motore::Motore::nuovo(&d, &q, w, h, TextureFormat::Bgra8Unorm);
    let est = Extent3d { width: w, height: h, depth_or_array_layers: 1 };
    let tela = self::tela(&d, w, h, 1, TextureFormat::Bgra8Unorm, TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC);
    let vista = tela.create_view(&Default::default());
    let risolti = d.create_buffer(&BufferDescriptor { label: None, size: 256, usage: BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC, mapped_at_creation: false });
    let (libero, liberi) = channel();
    let leggi = |n| d.create_buffer(&BufferDescriptor { label: None, size: n, usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ, mapped_at_creation: false });
    for _ in 0..3 { libero.send((leggi((w * h * 4) as u64), leggi(16))).unwrap() }
    let (pieno, pieni) = channel::<Giro>();
    let (d2, passo) = (d.clone(), q.get_timestamp_period() as f64 / 1e6);
    // Lettore: aspetta la GPU senza fermare chi disegna, copia, restituisce il buffer.
    thread::spawn(move || for g in pieni {
        d2.poll(PollType::Wait { submission_index: Some(g.fine), timeout: None }).unwrap();
        let t = Instant::now();
        let byte = g.buf.slice(..).get_mapped_range().unwrap().to_vec();
        c.lettura.lock().unwrap().push(t.elapsed().as_secs_f64() * 1e3);
        let ts: [u64; 2] = bytemuck::pod_read_unaligned(&g.tempi.slice(..).get_mapped_range().unwrap());
        c.gpu.lock().unwrap().push(ts[1].wrapping_sub(ts[0]) as f64 * passo);
        g.buf.unmap();
        g.tempi.unmap();
        *c.pronto.lock().unwrap() = Some(Fatto { img: immagine(w, h, byte), posa: g.posa });
        c.giro.lock().unwrap().push(g.posa.elapsed().as_secs_f64() * 1e3);
        libero.send((g.buf, g.tempi)).unwrap();
    });
    let zero = Instant::now();
    for () in rx {
        let (buf, tempi) = liberi.recv().unwrap();
        let posa = Instant::now();
        let mut e = d.create_command_encoder(&Default::default());
        m.disegna(&q, &mut e, &vista, zero.elapsed().as_secs_f32());
        e.copy_texture_to_buffer(tela.as_image_copy(), TexelCopyBufferInfo { buffer: &buf, layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: None } }, est);
        if let Some(t) = &m.tempi {
            e.resolve_query_set(t, 0..2, &risolti, 0);
            e.copy_buffer_to_buffer(&risolti, 0, &tempi, 0, 16);
        }
        let fine = q.submit([e.finish()]);
        buf.slice(..).map_async(MapMode::Read, |r| r.unwrap());
        tempi.slice(..).map_async(MapMode::Read, |r| r.unwrap());
        RESI.fetch_add(1, Ordering::Relaxed);
        pieno.send(Giro { buf, tempi, posa, fine }).unwrap();
    }
}

fn main() {
    let conf = Conf::da_argomenti();
    let c = Arc::new(Condiviso::default());
    let (tx, rx) = sync_channel(1);
    let (c2, w, h) = (c.clone(), conf.w, conf.h);
    let via = match conf.modo.as_str() {
        "vuota" => None,
        "atlante" => { thread::spawn(move || sintetico(rx, c2, w, h)); Some(tx) }
        "l1" => { thread::spawn(move || resa(rx, c2, w, h)); Some(tx) }
        m => panic!("modo ignoto: {m}"),
    };
    pagina::avvia(conf, Immagini { via, c, corrente: None, da_togliere: None });
}
