use std::cell::RefCell;
use std::sync::{Arc, Mutex, PoisonError};

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::later::{Later, Pictures};
use super::raster::{Buf, split};
use crate::Kosmos;
use crate::tokens::contrast;
use crate::tokens::glass::{BACKDROP_SATURATION, BACKDROP_SIGMA, TEXT_CONTRAST};

/// Lato in pixel dell'immagine da cui nasce un gradiente (poi si stende con interpolazione).
const GRADIENT_SIDE: usize = 128;

/// Sfondo di schermata. Un'immagine o un gradiente: si crea una volta e si tiene nella vista (`clone` è economico).
///
/// La copia a misura di finestra e quella sfocata per le superfici traslucide si calcolano in sottofondo, e si rifanno
/// solo se cambiano misura o tema: il disegno non le aspetta, e intanto mostra l'ultima pronta (la prima volta, la
/// sorgente così com'è).
#[derive(Clone)]
pub struct Wallpaper(Arc<Inner>);

struct Inner {
    /// La sorgente, che si può mostrare prima di ogni calcolo.
    source: Arc<RenderImage>,
    /// L'ultima scena calcolata, comune a tutti i `Backdrop` di questo sfondo. Il thread della finestra non aspetta mai qui.
    made: Mutex<Option<Arc<Scene>>>,
}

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
    pub image: Arc<RenderImage>,
    pub blurred: Buf,
    /// La copia sfocata come immagine: la usano le superfici mentre si muovono.
    pub blurred_image: Arc<RenderImage>,
}

impl Pictures for Arc<Scene> {
    fn pictures(&self) -> Vec<Arc<RenderImage>> {
        vec![self.image.clone(), self.blurred_image.clone()]
    }
}

impl Wallpaper {
    /// Da un'immagine già decodificata (`Image::use_render_image`): riempie la finestra tagliando ciò che avanza.
    /// Un'immagine vuota diventa una tinta trasparente.
    pub fn image(image: Arc<RenderImage>) -> Self {
        Self(Arc::new(Inner { source: image, made: Mutex::new(None) }))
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
}

impl Inner {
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
        let mut full = source.cover(w, h);
        // La sfocatura toglie i dettagli: basta un pixel ogni quattro logici.
        let step = (4. * key.scale).max(1.);
        let small = |n: usize| ((n as f32 / step).ceil() as usize).max(1);
        let mut blurred = full.cover(small(w), small(h));
        blurred.blur(BACKDROP_SIGMA * key.scale / step);
        let veil = veil_for(&blurred, key.fg, key.bg);
        if veil > 0. {
            let c = (split(key.bg).0, veil);
            full.veil(c);
            blurred.veil(c);
        }
        blurred.saturate(BACKDROP_SATURATION);
        Self { key, image: full.to_image(), blurred_image: blurred.to_image(), blurred }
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
    (0..10).map(|i| i as f32 * 0.1).find(|a| {
        blurred.px.iter().step_by(17).all(|p| {
            let c: [f32; 3] = std::array::from_fn(|i| p[i] + (ground[i] - p[i]) * a);
            contrast(fg, Rgba { r: c[0], g: c[1], b: c[2], a: 1. }.into()) >= TEXT_CONTRAST
        })
    }).unwrap_or(0.9)
}

/// Lo sfondo sotto il contenuto che si sta disponendo.
#[derive(Clone)]
pub(super) struct Ground {
    /// L'ultima scena pronta; `None` finché non c'è la prima.
    pub scene: Option<Arc<Scene>>,
    /// Dove la scena si stende in finestra.
    pub at: Bounds<Pixels>,
    /// La scena è quella di questa misura e di questo tema, non una vecchia in attesa della nuova.
    pub current: bool,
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

type Shown = Later<(usize, SceneKey), Arc<Scene>>;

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
        let (scene, current) = self.shown.update(cx, |shown, cx| {
            if key.size.0 > 0 && key.size.1 > 0 && !shown.ready(&whole) {
                match inner.made(key) {
                    Some(s) => shown.put(whole, s, cx),
                    None => shown.ask(whole, move || inner.make(key), cx),
                }
            }
            (shown.done.as_ref().map(|(_, s)| s.clone()), shown.ready(&whole))
        });
        let from = scene.as_ref().map_or_else(|| self.wallpaper.0.source.size(0).map(|v| v.0 as f32), |s| size(s.key.size.0 as f32, s.key.size.1 as f32));
        Ground { scene, at: covering(from, bounds), current }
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
        let image = ground.scene.as_ref().map_or(&self.wallpaper.0.source, |s| &s.image);
        window.paint_image(bounds, ground.at, Corners::all(self.radius), image.clone(), 0, false).ok();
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
