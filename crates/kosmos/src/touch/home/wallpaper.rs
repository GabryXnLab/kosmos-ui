use std::cell::RefCell;
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::glass::Glasses;
use super::later::{Later, Pictures};
use super::raster::{Buf, split};
use crate::Kosmos;
use crate::tokens::contrast;
use crate::tokens::glass::{BACKDROP_SATURATION, BACKDROP_SIGMA, TEXT_CONTRAST};
use crate::tokens::{Palette, mix};

/// Lato in pixel dell'immagine da cui nasce un gradiente (poi si stende con interpolazione).
const GRADIENT_SIDE: usize = 128;
/// Lato in pixel dello sfondo a onde sovrapposte: morbido, leggero e definito anche su tablet grandi.
const WAVES_SIDE: usize = 384;
/// Lato in pixel della copia sfocata pronta subito di [`Wallpaper::frosted`].
const FROST_SIDE: usize = 128;
/// Velo predefinito dello sfondo sfocato per arretrare dietro cassetto, tendina e recenti.
fn frost_veil(dark: bool) -> f32 {
    if dark { 0.22 } else { 0.16 }
}

/// Sfondo di schermata. Un'immagine, un gradiente o onde a strati: si crea una volta e si tiene nella vista (`clone` è
/// economico).
///
/// Una sorgente più piccola della finestra si mostra così com'è, ingrandita dalla GPU. La copia a misura di finestra di
/// una più grande, o da velare, e quella sfocata per le superfici traslucide si calcolano in sottofondo e si rifanno solo
/// se cambiano misura o tema: il disegno non le aspetta, e intanto mostra l'ultima pronta (la prima volta, la sorgente).
#[derive(Clone)]
pub struct Wallpaper(Arc<Inner>);

struct Inner {
    /// La sorgente, che si può mostrare prima di ogni calcolo.
    source: Arc<RenderImage>,
    /// Velo opzionale verso cui arretrare in [`Wallpaper::frosted`] (colore del tema, intensità).
    frost_dim: Option<(Hsla, f32)>,
    /// L'ultima scena calcolata, comune a tutti i `Backdrop` di questo sfondo. Il thread della finestra non aspetta mai qui.
    made: Mutex<Option<Arc<Scene>>>,
    /// La copia di [`Wallpaper::frosted`], una per sfondo.
    frosted: OnceLock<Wallpaper>,
}

/// Gli sfondi a onde ancora in uso, per tema: calcolarne uno ferma il thread della finestra (0,3 s su un Cortex-A53).
static WAVES: Mutex<Vec<(Palette, Weak<Inner>)>> = Mutex::new(Vec::new());

#[derive(Clone, Copy, PartialEq)]
struct SceneKey {
    size: (usize, usize),
    scale: f32,
    fg: Hsla,
    bg: Hsla,
}

/// Lo sfondo pronto per una finestra.
pub(super) struct Scene {
    key: SceneKey,
    /// Ciò che riempie la finestra; `None` se è la sorgente.
    pub image: Option<Arc<RenderImage>>,
    pub blurred: Buf,
    /// La copia sfocata come immagine: la usano le superfici mentre si muovono.
    pub blurred_image: Arc<RenderImage>,
    /// Le superfici già calcolate su questa scena: una vista che rinasce uguale le ritrova.
    pub glasses: Glasses,
}

/// La scena mostrata da un `Backdrop`. La sua copia di `blurred_image` conta chi la mostra: gli `Arc<Scene>` li tengono anche le
/// superfici e i calcoli in corso.
struct Stage {
    scene: Arc<Scene>,
    image: Option<Arc<RenderImage>>,
    blurred_image: Arc<RenderImage>,
}

impl Stage {
    fn new(scene: Arc<Scene>) -> Self {
        Self { image: scene.image.clone(), blurred_image: scene.blurred_image.clone(), scene }
    }
}

impl Pictures for Stage {
    fn pictures(&self) -> Vec<Arc<RenderImage>> {
        self.image.iter().chain([&self.blurred_image]).cloned().collect()
    }

    /// Oltre a chi la lascia c'è la scena stessa: con un'altra vista che la mostra le immagini restano sulla GPU.
    fn shared(&self) -> bool {
        Arc::strong_count(&self.blurred_image) > 2
    }

    /// Le superfici chiedono da sé la loro parte: qui conta solo lo sfondo nudo.
    fn seen(&self, old: Option<&Self>) -> bool {
        self.image.is_some() || old.is_some_and(|o| o.image.is_some())
    }
}

impl Wallpaper {
    /// Da un'immagine già decodificata (`Image::use_render_image`): riempie la finestra tagliando ciò che avanza.
    /// Un'immagine vuota diventa una tinta trasparente.
    pub fn image(image: Arc<RenderImage>) -> Self {
        Self(Arc::new(Inner::new(image, None)))
    }

    /// Gradiente in diagonale, dall'angolo in alto a sinistra, a fermate equidistanti.
    pub fn gradient(stops: impl IntoIterator<Item = Hsla>) -> Self {
        let stops: Vec<_> = stops.into_iter().map(|c| split(c).0).collect();
        let last = stops.len().saturating_sub(1);
        let buf = Buf::from_fn(GRADIENT_SIDE, GRADIENT_SIDE, |x, y| {
            let t = (x + y) as f32 / (2 * GRADIENT_SIDE - 2) as f32 * last as f32;
            let i = (t as usize).min(last.saturating_sub(1));
            match (stops.get(i), stops.get((i + 1).min(last))) {
                (Some(a), Some(b)) => {
                    let c: [f32; 3] = std::array::from_fn(|c| a[c] + (b[c] - a[c]) * (t - i as f32));
                    [c[0], c[1], c[2], 1.]
                }
                _ => [0.; 4],
            }
        });
        Self::image(buf.to_image())
    }

    /// Sfondo a onde morbide sovrapposte derivato solo dai ruoli della [`Palette`]: punto caldo in alto, quattro creste
    /// con filo di luce e profondità verso il basso. In scuro passa dal crepuscolo caldo al petrolio profondo; in chiaro
    /// dall'alba pesca a salvia e cielo tenue.
    ///
    /// Lo stesso tema dà lo stesso sfondo finché qualcuno lo tiene: viste diverse ne dividono scena e superfici.
    pub fn waves(p: &Palette) -> Self {
        let mut known = WAVES.lock().unwrap_or_else(PoisonError::into_inner);
        known.retain(|(_, w)| w.strong_count() > 0);
        if let Some(inner) = known.iter().find(|(k, _)| k == p).and_then(|(_, w)| w.upgrade()) {
            return Self(inner);
        }
        let made = Self::compute_waves(p);
        known.push((*p, Arc::downgrade(&made.0)));
        made
    }

    fn compute_waves(p: &Palette) -> Self {
        let lerp = |a: Hsla, b: Hsla, t: f32| split(mix(a, b, t)).0;
        let mix_rgb = |a: [f32; 3], b: [f32; 3], t: f32| -> [f32; 3] {
            let t = t.clamp(0., 1.);
            std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
        };
        let smoothstep = |e0: f32, e1: f32, x: f32| {
            let t = ((x - e0) / (e1 - e0)).clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let dark = p.dark;
        let (sky_top, sky_mid, glow_col, glow2_col, w_cols, rim_cols, rim_alpha, base_depth, depth_k, glow_k, glow2_k) = if dark {
            (
                lerp(p.desk, p.info, 0.14),
                lerp(p.desk, p.accent, 0.38),
                lerp(p.desk, p.accent, 0.56),
                lerp(p.desk, p.accent, 0.24),
                [
                    lerp(p.desk, p.accent, 0.34),
                    lerp(p.desk, p.highlight, 0.24),
                    lerp(p.desk, p.info, 0.28),
                    lerp(p.desk, p.info, 0.14),
                ],
                [
                    lerp(p.accent, p.fg, 0.22),
                    lerp(p.highlight, p.accent, 0.40),
                    lerp(p.info, p.highlight, 0.38),
                    lerp(p.info, p.fg, 0.18),
                ],
                [0.24_f32, 0.19, 0.17, 0.13],
                split(p.desk).0,
                0.42_f32,
                0.64_f32,
                0.35_f32,
            )
        } else {
            (
                lerp(p.surface, p.bg, 0.55),
                lerp(p.bg, p.accent, 0.18),
                lerp(p.surface, p.accent, 0.28),
                lerp(p.surface, p.highlight, 0.10),
                [
                    lerp(p.surface, p.accent, 0.15),
                    lerp(p.surface, p.highlight, 0.19),
                    lerp(p.bg, p.info, 0.18),
                    lerp(p.surface, p.highlight, 0.10),
                ],
                [split(p.surface).0; 4],
                [0.58_f32, 0.52, 0.46, 0.40],
                split(p.bg).0,
                0.18_f32,
                0.55_f32,
                0.20_f32,
            )
        };
        let specs: [(f32, f32, f32, f32, f32, f32); 4] = [
            (0.45, 0.042, 0.014, 1.00, 0.35, 1.4),
            (0.56, 0.050, 0.018, 0.90, 2.10, -1.6),
            (0.69, 0.040, 0.016, 1.15, 4.00, 1.2),
            (0.83, 0.036, 0.012, 0.85, 5.20, -0.9),
        ];
        let tau = std::f32::consts::TAU;
        let inv = 1. / WAVES_SIDE as f32;
        let at = |i: usize| (i as f32 + 0.5) * inv;
        let bell = |x: f32, k: f32| (-(x * x) * k).exp();
        // Seni ed esponenziali dipendono da una sola coordinata: per colonna e per riga, non per pixel (all'avvio di ogni app).
        let columns: Vec<([f32; 2], [f32; 4])> = (0..WAVES_SIDE)
            .map(|xi| {
                let u = at(xi);
                let crests = specs.map(|(y0, amp1, amp2, freq, phase, tilt)| {
                    y0 + tilt * 0.055 * (u - 0.5)
                        + amp1 * (u * tau * freq + phase).sin()
                        + amp2 * (u * tau * 2. * freq - phase * 0.7).sin()
                });
                ([bell((u - 0.72) * 1.15, 3.1), bell(u - 0.22, 4.5)], crests)
            })
            .collect();
        let rows: Vec<([f32; 2], [f32; 3])> = (0..WAVES_SIDE)
            .map(|yi| {
                let v = at(yi);
                ([bell((v - 0.30) * 1.35, 3.1), bell((v - 0.46) * 1.5, 4.5)], mix_rgb(sky_top, sky_mid, smoothstep(0., 0.52, v)))
            })
            .collect();
        let buf = Buf::from_fn(WAVES_SIDE, WAVES_SIDE, |xi, yi| {
            let v = at(yi);
            let (across, crests) = &columns[xi];
            let (down, sky) = &rows[yi];
            let glow = across[0] * down[0];
            let mut c = mix_rgb(*sky, glow_col, glow * glow_k);
            c = mix_rgb(c, glow2_col, across[1] * down[1] * glow2_k);
            for (idx, wy) in crests.iter().enumerate() {
                let d = v - wy;
                if d > -0.025 {
                    let fill = smoothstep(-0.008, 0.008, d);
                    let depth = smoothstep(0., 0.26, d);
                    let layer = mix_rgb(w_cols[idx], mix_rgb(w_cols[idx], base_depth, depth_k), depth);
                    c = mix_rgb(c, layer, fill);
                    // Oltre 0,055 il filo di luce vale meno di un miliardesimo.
                    if d < 0.055 {
                        let crest_mod = if idx == 0 { 0.4 + 0.6 * glow } else { 1. };
                        let crest = bell((d - 0.002) / 0.011, 1.) * crest_mod;
                        c = mix_rgb(c, rim_cols[idx], crest * rim_alpha[idx]);
                    }
                }
            }
            [c[0], c[1], c[2], 1.]
        });
        let dim = if dark { mix(p.desk, p.bg, 0.35) } else { mix(p.bg, p.surface, 0.30) };
        Self(Arc::new(Inner::new(buf.to_image(), Some((dim, frost_veil(dark))))))
    }

    /// Versione sfocata e leggermente arretrata dello stesso sfondo (cassetto, tendina, recenti): mantiene la firma
    /// cromatica delle onde anche prima del calcolo asincrono della finestra.
    pub fn frosted(&self) -> Self {
        self.0.frosted.get_or_init(|| self.compute_frosted()).clone()
    }

    fn compute_frosted(&self) -> Self {
        let mut buf = Buf::from_image(&self.0.source)
            .map(|b| b.cover(FROST_SIDE, FROST_SIDE))
            .unwrap_or_else(|| Buf::from_fn(1, 1, |_, _| [0.; 4]));
        buf.blur(9.);
        if let Some((dim, amount)) = self.0.frost_dim {
            buf.veil((split(dim).0, amount));
        } else if !buf.px.is_empty() {
            let mut sum = [0.0_f32; 3];
            for p in &buf.px {
                (0..3).for_each(|i| sum[i] += p[i]);
            }
            let inv = 1. / buf.px.len() as f32;
            let mean = sum.map(|v| v * inv);
            let luma = 0.2126 * mean[0] + 0.7152 * mean[1] + 0.0722 * mean[2];
            let dark = luma < 0.45;
            let target = mean.map(|v| if dark { v * 0.55 } else { v + (1. - v) * 0.35 });
            buf.veil((target, frost_veil(dark)));
        }
        buf.saturate(1.15);
        Self(Arc::new(Inner::new(buf.to_image(), self.0.frost_dim)))
    }
}

impl Inner {
    fn new(source: Arc<RenderImage>, frost_dim: Option<(Hsla, f32)>) -> Self {
        Self { source, frost_dim, made: Mutex::new(None), frosted: OnceLock::new() }
    }

    /// La scena per `key` se c'è già, senza aspettare chi la sta calcolando.
    fn made(&self, key: SceneKey) -> Option<Arc<Scene>> {
        self.made.try_lock().ok()?.clone().filter(|s| s.key == key)
    }

    /// Fuori dal thread della finestra: calcola la scena, o prende quella che un altro `Backdrop` ha appena fatto.
    fn make(&self, key: SceneKey) -> Arc<Scene> {
        let mut made = self.made.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(s) = made.as_ref().filter(|s| s.key == key) {
            return s.clone();
        }
        let source = Buf::from_image(&self.source).unwrap_or_else(|| Buf::from_fn(1, 1, |_, _| [0.; 4]));
        let scene = Arc::new(Scene::new(&source, key));
        *made = Some(scene.clone());
        scene
    }
}

impl Scene {
    fn new(source: &Buf, key: SceneKey) -> Self {
        let (w, h) = key.size;
        // La sfocatura toglie i dettagli: basta un pixel ogni quattro logici.
        let step = (4. * key.scale).max(1.);
        let small = |n: usize| ((n as f32 / step).ceil() as usize).max(1);
        let mut blurred = source.cover(small(w), small(h));
        blurred.blur(BACKDROP_SIGMA * key.scale / step);
        let veil = veil_for(&blurred, key.fg, key.bg);
        // Ingrandire lo fa meglio il campionatore: niente texture a tutto schermo da calcolare e caricare.
        let image = (veil > 0. || source.w > w || source.h > h).then(|| {
            let mut full = if source.w > w || source.h > h { source.cover(w, h) } else { source.clone() };
            full.veil((split(key.bg).0, veil));
            full.to_image()
        });
        if veil > 0. {
            blurred.veil((split(key.bg).0, veil));
        }
        blurred.saturate(BACKDROP_SATURATION);
        Self { key, image, blurred_image: blurred.to_image(), blurred, glasses: Glasses::default() }
    }

    /// Colore sfocato sotto il pixel `x`, `y` della finestra.
    pub fn under(&self, x: f32, y: f32) -> [f32; 3] {
        let (w, h) = self.key.size;
        let p = self.blurred.sample(x * self.blurred.w as f32 / w as f32, y * self.blurred.h as f32 / h as f32);
        [p[0], p[1], p[2]]
    }
}

/// Quanto velo del colore di fondo serve perché il testo si legga ovunque sullo sfondo nudo; 0 se si legge già.
fn veil_for(blurred: &Buf, fg: Hsla, bg: Hsla) -> f32 {
    let ground = split(bg).0;
    (0..20).map(|i| i as f32 * 0.05).find(|a| {
        blurred.px.iter().step_by(17).all(|p| {
            let c: [f32; 3] = std::array::from_fn(|i| p[i] + (ground[i] - p[i]) * a);
            contrast(fg, Rgba { r: c[0], g: c[1], b: c[2], a: 1. }.into()) >= TEXT_CONTRAST
        })
    }).unwrap_or(0.95)
}

/// Lo sfondo sotto il contenuto che si sta disponendo.
#[derive(Clone)]
pub(super) struct Ground {
    /// L'ultima scena pronta; `None` finché non c'è la prima.
    pub scene: Option<Arc<Scene>>,
    /// Dove la scena si stende in finestra.
    pub at: Bounds<Pixels>,
    /// L'origine della scena di questa misura, anche mentre se ne mostra un'altra: il posto delle superfici si conta da qui.
    pub origin: Point<Pixels>,
    pub wanted: Wanted,
}

/// La scena di questa misura e di questo tema, che ci sia già o no.
#[derive(Clone)]
pub(super) struct Wanted(Arc<Inner>, SceneKey);

impl Wanted {
    /// Una finestra Wayland si disegna una prima volta a 1×1, prima di sapere quanto è grande: lì non si calcola niente,
    /// o la scena di quella misura scaccia quella buona e le superfici credono di essersi spostate.
    pub fn has_size(&self) -> bool {
        let one = device(Pixels::from(1.), self.1.scale);
        self.1.size.0 > one && self.1.size.1 > one
    }

    pub fn made(&self) -> Option<Arc<Scene>> {
        self.0.made(self.1)
    }

    /// Solo fuori dal thread della finestra.
    pub fn make(&self) -> Arc<Scene> {
        self.0.make(self.1)
    }
}

impl PartialEq for Wanted {
    fn eq(&self, o: &Self) -> bool {
        Arc::ptr_eq(&self.0, &o.0) && self.1 == o.1
    }
}

thread_local! {
    /// Gli sfondi dentro cui si sta disponendo il contenuto, dal più esterno.
    static CURRENT: RefCell<Vec<Ground>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn current() -> Option<Ground> {
    CURRENT.with_borrow(|c| c.last().cloned())
}

/// Chiude lo sfondo aperto anche se il contenuto va in panico mentre si dispone.
struct Inside;

impl Inside {
    fn open(ground: Ground) -> Self {
        CURRENT.with_borrow_mut(|c| c.push(ground));
        Self
    }
}

impl Drop for Inside {
    fn drop(&mut self) {
        CURRENT.with_borrow_mut(|c| c.pop());
    }
}

type Shown = Later<(usize, SceneKey), Stage>;

/// Sfondo sotto il contenuto. Le [`super::GlassSurface`] che contiene ne mostrano la copia sfocata; i
/// testi del tema vi si leggono sempre, perché uno sfondo troppo vicino al loro colore si vela da sé.
#[derive(IntoElement)]
pub struct Backdrop {
    id: ElementId,
    wallpaper: Wallpaper,
    radius: Pixels,
    children: Vec<AnyElement>,
}

impl Backdrop {
    pub fn new(id: impl Into<ElementId>, wallpaper: &Wallpaper) -> Self {
        Self { id: id.into(), wallpaper: wallpaper.clone(), radius: Pixels::ZERO, children: Vec::new() }
    }

    /// Angoli tondi dello sfondo, per un'anteprima in un riquadro (raggio da `Shape`). Ritaglia solo l'immagine:
    /// il contenuto tiene i suoi margini.
    pub fn corner_radius(mut self, radius: Pixels) -> Self {
        self.radius = radius;
        self
    }
}

impl ParentElement for Backdrop {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Backdrop {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Kosmos::get(cx).palette();
        let (fg, bg) = (p.fg, p.bg);
        let shown = Shown::state(self.id, window, cx);
        Scoped { wallpaper: self.wallpaper, radius: self.radius, shown, fg, bg, child: div().size_full().text_color(fg).children(self.children).into_any_element() }
    }
}

struct Scoped {
    wallpaper: Wallpaper,
    radius: Pixels,
    shown: Entity<Shown>,
    fg: Hsla,
    bg: Hsla,
    child: AnyElement,
}

impl Scoped {
    fn ground(&self, bounds: Bounds<Pixels>, scale: f32, cx: &mut App) -> Ground {
        let inner = self.wallpaper.0.clone();
        let key = SceneKey { size: (device(bounds.size.width, scale), device(bounds.size.height, scale)), scale, fg: self.fg, bg: self.bg };
        let whole = (Arc::as_ptr(&inner) as usize, key);
        let sync_bake = std::env::var_os("KOSMOS_DUMP_TREE").is_some();
        let wanted = Wanted(inner.clone(), key);
        let scene = self.shown.update(cx, |shown, cx| {
            if wanted.has_size() && !shown.ready(&whole) {
                match inner.made(key) {
                    Some(s) => shown.put(whole, Stage::new(s), cx),
                    None if sync_bake => shown.put(whole, Stage::new(inner.make(key)), cx),
                    None => shown.ask(whole, move || Stage::new(inner.make(key)), cx),
                }
            }
            shown.done.as_ref().map(|(_, s)| s.scene.clone())
        });
        let from = scene.as_ref().map_or_else(|| self.wallpaper.0.source.size(0).map(|v| v.0 as f32), |s| size(s.key.size.0 as f32, s.key.size.1 as f32));
        let origin = covering(size(key.size.0 as f32, key.size.1 as f32), bounds).origin;
        Ground { scene, at: covering(from, bounds), origin, wanted }
    }
}

/// Il rettangolo che un'immagine di misura `from` occupa per riempire `bounds`, centrata, tagliando ciò che avanza.
fn covering(from: Size<f32>, bounds: Bounds<Pixels>) -> Bounds<Pixels> {
    if from.width <= 0. || from.height <= 0. {
        return bounds;
    }
    let k = (f32::from(bounds.size.width) / from.width).max(f32::from(bounds.size.height) / from.height);
    Bounds::centered_at(bounds.center(), size(Pixels::from(from.width * k), Pixels::from(from.height * k)))
}

/// Come [`covering`], senza il texel di bordo: ingrandito, il campionatore lo mescolerebbe con chi sta accanto
/// nell'atlante. Uno intero per lato: `paint_image` arrotonda il ritaglio ai texel e di mezzo ne lascerebbe un orlo scoperto.
fn spread(from: Size<f32>, bounds: Bounds<Pixels>) -> Bounds<Pixels> {
    let at = covering(from, bounds);
    let grown = |len: Pixels, texels: f32| if texels > 2. { len * (texels / (texels - 2.)) } else { len };
    Bounds::centered_at(at.center(), size(grown(at.size.width, from.width), grown(at.size.height, from.height)))
}

/// Come `whole`, espanso di 1,5 texel per lato: quando `paint_image` ritaglia una sotto-regione (es. un vetro vicino al
/// bordo dello schermo), `round(start) + round(len)` può superare `from - 1` con un solo texel per lato (`.5 + .5`).
/// Con 1,5 per lato `first >= 2` e `first + texels <= from - 1` valgono per ogni sotto-regione interna a `whole`.
pub(super) fn inset_for_clip(whole: Bounds<Pixels>, texels: Size<f32>) -> Bounds<Pixels> {
    let grown = |len: Pixels, n: f32| if n > 3. { len * (n / (n - 3.)) } else { len };
    Bounds::centered_at(whole.center(), size(grown(whole.size.width, texels.width), grown(whole.size.height, texels.height)))
}

impl Element for Scoped {
    type RequestLayoutState = ();
    type PrepaintState = Ground;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        let child = self.child.request_layout(window, cx);
        let style = Style { size: Size::full(), ..Style::default() };
        (window.request_layout(style, [child], cx), ())
    }

    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, bounds: Bounds<Pixels>, _: &mut (), window: &mut Window, cx: &mut App) -> Ground {
        let ground = self.ground(bounds, window.scale_factor(), cx);
        let _inside = Inside::open(ground.clone());
        self.child.prepaint(window, cx);
        ground
    }

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, bounds: Bounds<Pixels>, _: &mut (), ground: &mut Ground, window: &mut Window, cx: &mut App) {
        let image = ground.scene.as_ref().and_then(|s| s.image.as_ref()).unwrap_or(&self.wallpaper.0.source);
        let from = image.size(0).map(|v| v.0 as usize);
        let full = ground.scene.as_ref().is_some_and(|s| s.key.size == (from.width, from.height));
        let at = if full { ground.at } else { spread(from.map(|v| v as f32), bounds) };
        window.paint_image(bounds, at, Corners::all(self.radius), image.clone(), 0, false).ok();
        self.child.paint(window, cx);
    }
}

/// Lunghezza in pixel dello schermo.
pub(super) fn device(v: Pixels, scale: f32) -> usize {
    (f32::from(v) * scale).round().max(0.) as usize
}

#[cfg(test)]
#[path = "wallpaper_tests.rs"]
mod tests;
