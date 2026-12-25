//! La pagina GPUI attorno al riquadro 3D e le misure, comune a L1 (gpui-pre) e L2 (gpui-fast).
//! Fasi: 5 s di riscaldamento, misura, 10 s a riposo, uscita. Una sezione di testo su stdout per caso.
use crate::misura::{carico, processo, riga, Processo};
use gpui::*;
use std::{cell::RefCell, rc::Rc, sync::atomic::{AtomicU64, Ordering}, time::{Duration, Instant}};

/// Fotogrammi 3D inviati alla GPU, contati da chi disegna: a riposo devono fermarsi.
pub static RESI: AtomicU64 = AtomicU64::new(0);

pub trait Trasporto: 'static {
    /// Dentro `paint`: disegna il riquadro e dice l'istante della posa mostrata, se il fotogramma 3D è nuovo.
    fn dipingi(&mut self, w: &mut Window, b: Bounds<Pixels>) -> Option<Instant>;
    /// Righe in più (tempo GPU) e azzeramento a inizio misura.
    fn azzera(&mut self) {}
    fn righe(&mut self) -> Vec<String> { vec![] }
    fn png(&mut self, _via: &str) {}
}

pub struct Conf { pub modo: String, pub w: u32, pub h: u32, pub secondi: u64, pub via: String }
impl Conf {
    /// `modo larghezza altezza secondi prefisso-dei-file`
    pub fn da_argomenti() -> Self {
        let a: Vec<String> = std::env::args().collect();
        Conf { modo: a[1].clone(), w: a[2].parse().unwrap(), h: a[3].parse().unwrap(), secondi: a[4].parse().unwrap(), via: a[5].clone() }
    }
}

#[derive(Default)]
struct Registro {
    inizio: Option<(Instant, f64)>, nuovo: Option<Instant>, posa: Option<Instant>,
    intervallo: Vec<f64>, intervallo3d: Vec<f64>, cpu: Vec<f64>, muro: Vec<f64>, dipinto: Vec<f64>, latenza: Vec<f64>,
    disegni: u64,
}

fn cpu_ms() -> f64 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) };
    t.tv_sec as f64 * 1e3 + t.tv_nsec as f64 / 1e6
}
fn ms(d: Duration) -> f64 { d.as_secs_f64() * 1e3 }

struct Pagina { conf: Rc<Conf>, attivo: bool, reg: Rc<RefCell<Registro>>, tr: Rc<RefCell<dyn Trasporto>> }

impl Pagina {
    fn nuova(conf: Rc<Conf>, tr: Rc<RefCell<dyn Trasporto>>, cx: &mut Context<Self>) -> Self {
        let reg = Rc::new(RefCell::new(Registro::default()));
        let (c, r, t) = (conf.clone(), reg.clone(), tr.clone());
        cx.spawn(async move |this, cx| {
            let pausa = |s| cx.background_executor().timer(Duration::from_secs(s));
            pausa(5).await;
            println!("## {} {}x{} {} s", c.modo, c.w, c.h, c.secondi);
            println!("carico prima: {}", carico());
            *r.borrow_mut() = Registro::default();
            t.borrow_mut().azzera();
            let (p0, resi0, t0) = (processo(), RESI.load(Ordering::Relaxed), Instant::now());
            let mut memorie = vec![];
            for _ in 0..10 {
                cx.background_executor().timer(Duration::from_millis(c.secondi * 100)).await;
                memorie.push(processo());
            }
            let (p1, durata) = (*memorie.last().unwrap(), t0.elapsed().as_secs_f64());
            {
                let r = r.borrow();
                let n = r.disegni as f64;
                println!("fotogrammi: finestra={n} ({:.1}/s) 3d_resi={} 3d_mostrati={}", n / durata, RESI.load(Ordering::Relaxed) - resi0, r.latenza.len());
                for (k, v) in [("intervallo_finestra_ms", &r.intervallo), ("intervallo_3d_ms", &r.intervallo3d), ("ui_cpu_ms", &r.cpu),
                    ("ui_muro_ms", &r.muro), ("ui_paint_3d_ms", &r.dipinto), ("posa_schermo_ms", &r.latenza)] {
                    println!("{}", riga(k, v));
                }
                println!("gpu_processo_ms_per_fotogramma={:.2}", (p1.gfx_ms - p0.gfx_ms) / n);
            }
            t.borrow_mut().righe().iter().for_each(|l| println!("{l}"));
            let m = |f: fn(&Processo) -> f64| memorie.iter().map(|p| format!("{:.0}", f(p))).collect::<Vec<_>>().join(" ");
            println!("memoria_mb: pss={:.0} rss={:.0} vram={:.0} gtt={:.0} | pss nel tempo {} | gtt+vram nel tempo {}", p1.pss_mb, p1.rss_mb, p1.vram_mb, p1.gtt_mb, m(|p| p.pss_mb), m(|p| p.vram_mb + p.gtt_mb));
            println!("carico dopo: {}", carico());
            this.update(cx, |p, _| p.attivo = false).ok();
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let (a, b) = (RESI.load(Ordering::Relaxed), r.borrow().disegni);
            cx.background_executor().timer(Duration::from_secs(10)).await;
            println!("riposo_10s: 3d={} finestra={}\n", RESI.load(Ordering::Relaxed) - a, r.borrow().disegni - b);
            t.borrow_mut().png(&format!("{}.png", c.via));
            cx.update(|cx| cx.quit());
        }).detach();
        Pagina { conf, attivo: true, reg, tr }
    }
}

impl Render for Pagina {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let reg = self.reg.clone();
        reg.borrow_mut().disegni += 1;
        if self.attivo {
            // Inizio del prossimo fotogramma: prima di layout, paint, draw e present.
            let r = reg.clone();
            w.on_next_frame(move |_, _| {
                let (ora, cpu) = (Instant::now(), cpu_ms());
                let mut r = r.borrow_mut();
                if let Some((t, c)) = r.inizio.replace((ora, cpu)) {
                    r.intervallo.push(ms(ora - t));
                    r.cpu.push(cpu - c);
                }
            });
            w.request_animation_frame();
            // Primo compito dopo il present: chiude il fotogramma.
            let r = reg.clone();
            cx.spawn(async move |_, _| {
                let mut r = r.borrow_mut();
                let ora = Instant::now();
                if let Some((t, _)) = r.inizio { r.muro.push(ms(ora - t)) }
                if let Some(p) = r.posa.take() {
                    r.latenza.push(ms(ora - p));
                    if let Some(prima) = r.nuovo.replace(ora) { r.intervallo3d.push(ms(ora - prima)) }
                }
            }).detach();
        }
        let (tr, r) = (self.tr.clone(), reg);
        let riquadro = canvas(|_, _, _| {}, move |b, _, w, _| {
            let t = Instant::now();
            let posa = tr.borrow_mut().dipingi(w, b);
            let mut r = r.borrow_mut();
            r.dipinto.push(ms(t.elapsed()));
            r.posa = posa;
        }).w(px(self.conf.w as f32)).h(px(self.conf.h as f32));
        let voci = (0..18).map(|k| div().flex().justify_between().px_3().py_1().rounded_md().bg(rgb(if k % 2 == 0 { 0x23262d } else { 0x1c1f25 }))
            .child(format!("Giunto {k}")).child(format!("{:.1}°", k as f32 * 3.7)));
        div().size_full().flex().flex_col().bg(rgb(0x16181d)).text_color(rgb(0xd8dce4)).text_sm()
            .child(div().h(px(48.)).px_4().flex().items_center().child(format!("Prova {} — {}×{}", self.conf.modo, self.conf.w, self.conf.h)))
            .child(div().flex().child(div().w(px(240.)).p_2().flex().flex_col().gap_1().children(voci)).child(riquadro))
    }
}

pub fn avvia(conf: Conf, tr: impl Trasporto) {
    let conf = Rc::new(conf);
    let tr: Rc<RefCell<dyn Trasporto>> = Rc::new(RefCell::new(tr));
    gpui_platform::application().run(move |cx: &mut App| {
        let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(conf.w as f32 + 256.), px(conf.h as f32 + 64.)) };
        crate::aperta(cx.open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| cx.new(|cx| Pagina::nuova(conf, tr, cx))));
    });
}
