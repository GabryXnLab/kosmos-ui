use std::sync::{Arc, Mutex, PoisonError};

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::raster;
use super::later::{Later, Pictures};
use super::wallpaper::{Ground, Scene, Wanted, current, device};
use crate::Kosmos;
use crate::tokens::glass::{ARC, Glass, GlassStyle};

/// Vetro su un `Backdrop`. Sfondo sfocato, tinta, filo di luce, angoli continui e ombra.
///
/// Da ferma è una sola immagine, calcolata in sottofondo quando cambiano posto, misura o tema. Mentre si muove, o finché
/// quell'immagine non è pronta, sono due: il ritaglio della copia sfocata e la cornice (tinta, luce, bordo, ombra), che non
/// dipende dal posto. Il disegno non aspetta mai un calcolo. Fuori da un `Backdrop` è una superficie piena.
/// Si dispone come un `div` (accetta gli stili di disposizione); il fondo lo disegna lei.
#[derive(IntoElement)]
pub struct GlassSurface {
    id: ElementId,
    kind: Glass,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl GlassSurface {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), kind: Glass::default(), style: StyleRefinement::default(), children: Vec::new() }
    }

    pub fn kind(mut self, kind: Glass) -> Self {
        self.kind = kind;
        self
    }
}

impl Styled for GlassSurface {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for GlassSurface {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GlassSurface {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = Kosmos::get(cx);
        let (style, solid) = (k.palette().glass(self.kind), k.palette().surface);
        let baked = Bake::state(self.id.clone(), window, cx);
        let seen = window.use_keyed_state(ElementId::NamedChild(self.id.into(), "seen".into()), cx, |_, _| None::<Place>);
        let ground = canvas(
            move |bounds, window, cx| {
                let Some(ground) = current() else { return Face::Flat(solid) };
                if !ground.wanted.has_size() {
                    return Face::Flat(style.tint);
                }
                let scale = window.scale_factor();
                let place = Place::new(bounds, ground.origin, scale);
                let before = seen.update(cx, |s, _| s.replace(place));
                if place.size.0 == 0 || place.size.1 == 0 {
                    return Face::Flat(style.tint);
                }
                // Si è spostata dall'ultimo fotogramma: nessun calcolo finché non si ferma, e un fotogramma ancora per vederlo.
                let moving = before.is_some_and(|b| b != place);
                baked.update(cx, |b, cx| prepare(b, place, moving, ground, bounds, scale, style, window, cx))
            },
            move |bounds, face, window, _| face.paint(bounds, &style, window),
        );
        let mut root = div().relative().child(ground.absolute().top_0().left_0().size_full()).children(self.children);
        root.style().refine(&self.style);
        root
    }
}

type Bake = Later<Key, Arc<Faces>>;

/// Tetto dei pixel tenuti da una scena per le superfici che ora nessuno mostra.
const KEPT_BYTES: usize = 8 << 20;

/// Le superfici calcolate su una scena, dalla meno recente. Il disegno prova il lucchetto e non aspetta mai.
#[derive(Default)]
pub(super) struct Glasses(Mutex<Vec<Kept>>);

/// Aspetto, posto, scala e le immagini che ne vengono.
type Kept = (GlassStyle, Place, f32, Arc<Faces>);

impl Glasses {
    fn get(&self, key: &Key) -> Option<Arc<Faces>> {
        let mut kept = self.0.try_lock().ok()?;
        let i = kept.iter().position(|(style, place, scale, _)| *style == key.style && *place == key.place && *scale == key.scale)?;
        let hit = kept.remove(i);
        let faces = hit.3.clone();
        kept.push(hit);
        Some(faces)
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.0.lock().unwrap().len()
    }

    fn keep(&self, style: GlassStyle, place: Place, scale: f32, faces: Arc<Faces>) {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        kept.push((style, place, scale, faces));
        let mut bytes: usize = kept.iter().map(|k| k.3.bytes()).sum();
        while bytes > KEPT_BYTES && kept.len() > 1 {
            bytes -= kept.remove(0).3.bytes();
        }
    }
}

/// Le due immagini di una superficie: intera, col suo sfondo dentro, e la sola cornice.
struct Faces {
    still: Arc<RenderImage>,
    frame: Arc<RenderImage>,
}

impl Faces {
    fn bytes(&self) -> usize {
        [&self.still, &self.frame].iter().filter_map(|i| i.as_bytes(0)).map(<[u8]>::len).sum()
    }
}

impl Pictures for Arc<Faces> {
    fn pictures(&self) -> Vec<Arc<RenderImage>> {
        vec![self.still.clone(), self.frame.clone()]
    }

    /// Oltre a chi le lascia le tiene [`Glasses`].
    fn shared(&self) -> bool {
        Arc::strong_count(self) > 2
    }
}

struct Key {
    on: Wanted,
    style: GlassStyle,
    place: Place,
    scale: f32,
}

impl PartialEq for Key {
    fn eq(&self, o: &Self) -> bool {
        self.on == o.on && self.style == o.style && self.place == o.place && self.scale == o.scale
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Place {
    size: (usize, usize),
    /// Origine rispetto allo sfondo, in pixel dello schermo.
    at: (i32, i32),
}

impl Place {
    fn new(bounds: Bounds<Pixels>, origin: Point<Pixels>, scale: f32) -> Self {
        let at = bounds.origin - origin;
        Self { size: (device(bounds.size.width, scale), device(bounds.size.height, scale)), at: (snap(at.x, scale), snap(at.y, scale)) }
    }
}

fn snap(v: Pixels, scale: f32) -> i32 {
    (f32::from(v) * scale).round() as i32
}

/// Ciò che si dipinge sotto i figli in questo fotogramma.
enum Face {
    Still(Arc<RenderImage>, Bounds<Pixels>),
    /// Ritaglio dello sfondo sfocato (con il posto dello sfondo intero) e, se c'è già, la cornice da stendervi sopra.
    Clip { scene: Arc<Scene>, whole: Bounds<Pixels>, frame: Option<(Arc<RenderImage>, Bounds<Pixels>)> },
    Flat(Hsla),
}

#[allow(clippy::too_many_arguments, reason = "i dati di un fotogramma, usati qui e basta")]
fn prepare(baked: &mut Bake, place: Place, moving: bool, ground: Ground, bounds: Bounds<Pixels>, scale: f32, style: GlassStyle, window: &mut Window, cx: &mut Context<Bake>) -> Face {
    if moving {
        window.request_animation_frame();
    }
    let key = Key { on: ground.wanted.clone(), style, place, scale };
    if !moving && !baked.ready(&key) {
        let known = ground.wanted.made().and_then(|s| s.glasses.get(&key));
        let wanted = ground.wanted;
        // La scena che manca si calcola qui insieme alla superficie: arrivano nello stesso ridisegno.
        let compute = move || {
            let scene = wanted.make();
            let (w, h) = place.size;
            let (x0, y0) = (place.at.0 as f32, place.at.1 as f32);
            let still = raster::glass(w, h, &style, scale, Some(&|x, y| scene.under(x0 + x, y0 + y))).to_image();
            let faces = Arc::new(Faces { still, frame: raster::glass(w, h, &style, scale, None).to_image() });
            scene.glasses.keep(style, place, scale, faces.clone());
            faces
        };
        if let Some(faces) = known {
            baked.put(key, faces, cx);
        } else if std::env::var_os("KOSMOS_DUMP_TREE").is_some() {
            baked.put(key, compute(), cx);
        } else {
            baked.ask(key, compute, cx);
        }
    }
    let around = || {
        let m = raster::margin(style.drop, scale) as i32;
        let logical = |v: i32| Pixels::from(v as f32 / scale);
        let from = point(logical(snap(bounds.origin.x, scale) - m), logical(snap(bounds.origin.y, scale) - m));
        Bounds::new(from, size(logical(place.size.0 as i32 + 2 * m), logical(place.size.1 as i32 + 2 * m)))
    };
    let clip = |frame| match ground.scene {
        Some(scene) => Face::Clip { scene, whole: ground.at, frame },
        None => Face::Flat(style.tint),
    };
    match baked.done.as_ref().filter(|(k, _)| k.place.size == place.size && k.scale == scale) {
        // Stesso posto con sfondo o tema appena cambiati: resta l'ultima immagine finché non arriva la nuova.
        Some((k, f)) if k.place == place => Face::Still(f.still.clone(), around()),
        Some((k, f)) if k.style == style => clip(Some((f.frame.clone(), around()))),
        _ => clip(None),
    }
}

impl Face {
    fn paint(self, bounds: Bounds<Pixels>, st: &GlassStyle, window: &mut Window) {
        let radius = Pixels::from(st.radius / if st.curve > 2. { ARC } else { 1. }).min(bounds.size.height / 2.).min(bounds.size.width / 2.);
        let tint = match self {
            Face::Still(image, at) => {
                window.paint_image(at, at, Corners::default(), image, 0, false).ok();
                return;
            }
            Face::Clip { scene, whole, frame } => {
                let from = scene.blurred_image.size(0).map(|v| v.0 as f32);
                let at = super::wallpaper::inset_for_clip(whole, from);
                window.paint_image(bounds, at, Corners::all(radius), scene.blurred_image.clone(), 0, false).ok();
                if let Some((image, at)) = frame {
                    window.paint_image(at, at, Corners::default(), image, 0, false).ok();
                    return;
                }
                st.tint
            }
            Face::Flat(c) => c,
        };
        window.paint_quad(quad(bounds, radius, tint, Pixels::from(1.), st.border, BorderStyle::Solid));
    }
}
