use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::later::{Later, Pictures};
use super::raster::{self, Buf, Shape, split, stack};
use super::wallpaper::device;
use crate::components::interact::Control;
use crate::components::{IconName, OnClick, TypeStyled, icon};
use crate::inspect::{Inspect, Probe, Role};
use crate::tokens::app_grid::{APP_ICON_CURVE, APP_ICON_GLYPH_RATIO, APP_ICON_INSET, APP_ICON_RIM, app_icon_rim, app_icon_tile_colors};
use crate::tokens::glass::Drop;
use crate::tokens::AppMetrics;
use crate::{Kosmos, WidthClass};

type Open = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(Clone)]
enum AppIconFace {
    Art(Arc<Path>),
    Glyph { icon: IconName, series: usize },
}

/// Icona di app: il disegno ritagliato nella sagoma, oppure una superellisse piena e illuminata con un glifo centrato,
/// con bordo di luce e ombra, l'etichetta sotto e il distintivo. Misure dalla classe di larghezza della finestra
/// ([`AppMetrics`]).
///
/// Con [`AppIcon::new`], `art` è il percorso di un'immagine (PNG, SVG…) già risolto da chi la usa: un quadrato pieno,
/// senza ritaglio né bordo, che mette Kosmos. Lettura, decodifica e composizione stanno in sottofondo; finché non sono
/// pronte, e se il file non si legge, resta un tondo pieno.
///
/// Con [`AppIcon::glyph`], la superellisse si tinge col gradiente di `Palette::series(series)`, senza alcuna scheda
/// esterna: l'etichetta poggia direttamente sullo sfondo, centrata, su due righe fisse così le righe restano uguali.
#[derive(IntoElement, Clone)]
pub struct AppIcon {
    id: ElementId,
    name: SharedString,
    face: AppIconFace,
    badge: u32,
    spoken: Option<SharedString>,
    docked: bool,
    on_click: Option<Open>,
}

impl AppIcon {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>, art: impl Into<Arc<Path>>) -> Self {
        Self { id: id.into(), name: name.into(), face: AppIconFace::Art(art.into()), badge: 0, spoken: None, docked: false, on_click: None }
    }

    /// Icona vettoriale piena: superellisse saturata e illuminata da `Palette::series(series)` con glifo ad alto
    /// contrasto centrato, nessuna scheda esterna ed etichetta centrata su slot uniforme di due righe.
    pub fn glyph(id: impl Into<ElementId>, name: impl Into<SharedString>, icon: IconName, series: usize) -> Self {
        Self { id: id.into(), name: name.into(), face: AppIconFace::Glyph { icon, series }, badge: 0, spoken: None, docked: false, on_click: None }
    }

    pub(super) fn uses_two_lines(&self) -> bool {
        matches!(self.face, AppIconFace::Glyph { .. })
    }

    /// Conteggio nel distintivo; 0 = nessun distintivo, oltre 99 si legge «99+».
    pub fn badge(mut self, n: u32) -> Self {
        self.badge = n;
        self
    }

    /// Nome accessibile per intero («Posta, 3 non lette»); senza, nome e conteggio.
    pub fn spoken(mut self, s: impl Into<SharedString>) -> Self {
        self.spoken = Some(s.into());
        self
    }

    /// Come sta in un dock: più piccola e senza etichetta.
    pub fn docked(mut self) -> Self {
        self.docked = true;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

fn badge_text(n: u32) -> Option<String> {
    match n {
        0 => None,
        1..=99 => Some(n.to_string()),
        _ => Some("99+".to_string()),
    }
}

/// L'immagine cotta di un'icona.
struct Picture(Arc<RenderImage>);

impl Pictures for Picture {
    fn pictures(&self) -> Vec<Arc<RenderImage>> {
        vec![self.0.clone()]
    }
}

#[derive(Clone, Copy, PartialEq)]
struct BakeKey {
    art: ImageId,
    side: usize,
    scale: f32,
    drop: Drop,
}

/// Le icone già cotte, per disegno e lato: un cambio di pagina le ritrova senza ricalcolo e senza un fotogramma vuoto.
#[derive(Default)]
struct Baked(HashMap<(ImageId, usize), (Drop, Arc<RenderImage>)>);

impl Global for Baked {}

/// Le icone vettoriali già cotte, per colore, lato, ombra e scala.
#[derive(Default)]
struct BakedGlyphs(HashMap<(u32, usize), (Drop, f32, Arc<RenderImage>)>);

impl Global for BakedGlyphs {}

fn rgb_key(c: Hsla) -> u32 {
    let r = Rgba::from(c);
    let q = |v: f32| (v.clamp(0., 1.) * 255.).round() as u32;
    (q(r.r) << 16) | (q(r.g) << 8) | q(r.b)
}

/// Lato dell'immagine composta (dal filo esterno del bordo) dentro un quadrato di `side` pixel.
fn outer(side: usize) -> usize {
    ((80. - 2. * APP_ICON_INSET + APP_ICON_RIM) * side as f32 / 80.).round() as usize
}

/// Compone l'icona: disegno ritagliato sul percorso, bordo a cavallo, ombra attorno.
fn bake(art: &Buf, side: usize, drop: Drop, scale: f32) -> Buf {
    let n = outer(side);
    let off = (side - n) as f32 / 2.;
    let rim = APP_ICON_RIM * side as f32 / 80.;
    let art = art.cover(side, side);
    let stops = app_icon_rim().map(|(at, c)| (at, split(c)));
    let shape = Shape::new(n as f32, n as f32, n as f32 / 2., APP_ICON_CURVE);
    raster::compose(n, n, shape, drop, scale, |x, y, d| {
        let p = art.sample(x + off, y + off);
        let inner = (0.5 - (d + rim / 2.)).clamp(0., 1.);
        let line = (d + rim + 0.5).clamp(0., 1.);
        let t = ((y + off) / side as f32).clamp(0., 1.);
        let [a, b] = if t < stops[1].0 { [stops[0], stops[1]] } else { [stops[1], stops[2]] };
        let k = (t - a.0) / (b.0 - a.0);
        let c: [f32; 3] = std::array::from_fn(|i| a.1.0[i] + (b.1.0[i] - a.1.0[i]) * k);
        let alpha = a.1.1 + (b.1.1 - a.1.1) * k;
        stack(([p[0], p[1], p[2]], p[3] * inner), (c, alpha * line))
    })
}

/// Compone la superellisse piena e illuminata di [`AppIcon::glyph`]: gradiente verticale ricco, riflesso zenitale,
/// bordo di luce e ombra morbida.
fn bake_glyph(tone: Hsla, side: usize, drop: Drop, scale: f32) -> Buf {
    let n = outer(side);
    let off = (side - n) as f32 / 2.;
    let rim = APP_ICON_RIM * side as f32 / 80.;
    let (top_c, mid_c, bot_c, sheen_c, _) = app_icon_tile_colors(tone);
    let (top, mid, bot, sheen) = (split(top_c).0, split(mid_c).0, split(bot_c).0, split(sheen_c));
    let stops = app_icon_rim().map(|(at, c)| (at, split(c)));
    let shape = Shape::new(n as f32, n as f32, n as f32 / 2., APP_ICON_CURVE);
    let inv = 1. / side.max(1) as f32;
    raster::compose(n, n, shape, drop, scale, |x, y, d| {
        let u = (x + off) * inv;
        let t = ((y + off) * inv).clamp(0., 1.);
        let base: [f32; 3] = if t < 0.46 {
            let k = t / 0.46;
            std::array::from_fn(|i| top[i] + (mid[i] - top[i]) * k)
        } else {
            let k = (t - 0.46) / 0.54;
            std::array::from_fn(|i| mid[i] + (bot[i] - mid[i]) * k)
        };
        let dx = (u - 0.5) * 1.4;
        let dy = (t - 0.14) * 2.2;
        let glow = (-(dx * dx + dy * dy) * 2.6).exp();
        let inner = (0.5 - (d + rim / 2.)).clamp(0., 1.);
        let line = (d + rim + 0.5).clamp(0., 1.);
        let [a, b] = if t < stops[1].0 { [stops[0], stops[1]] } else { [stops[1], stops[2]] };
        let k = (t - a.0) / (b.0 - a.0);
        let rc: [f32; 3] = std::array::from_fn(|i| a.1.0[i] + (b.1.0[i] - a.1.0[i]) * k);
        let ra = a.1.1 + (b.1.1 - a.1.1) * k;
        let filled = stack((base, inner), (sheen.0, sheen.1 * glow * inner));
        stack(filled, (rc, ra * line))
    })
}

fn glyph_picture(tone: Hsla, side: usize, drop: Drop, scale: f32, cx: &mut App) -> Arc<RenderImage> {
    let key = (rgb_key(tone), side);
    if let Some(hit) = cx.try_global::<BakedGlyphs>().and_then(|b| b.0.get(&key)).filter(|(d, s, _)| *d == drop && (*s - scale).abs() < f32::EPSILON).map(|(_, _, i)| i.clone()) {
        return hit;
    }
    let image = bake_glyph(tone, side, drop, scale).to_image();
    cx.default_global::<BakedGlyphs>().0.insert(key, (drop, scale, image.clone()));
    image
}

/// L'immagine pronta per questo lato, chiedendola in sottofondo se manca.
fn picture(id: ElementId, art: &Arc<Path>, side: usize, drop: Drop, window: &mut Window, cx: &mut App) -> Option<Arc<RenderImage>> {
    let later = Later::<BakeKey, Picture>::state(ElementId::NamedChild(id.into(), "art".into()), window, cx);
    let source = window.use_asset::<ImgResourceLoader>(&Resource::Path(art.clone()), cx).and_then(Result::ok)?;
    let scale = window.scale_factor();
    let key = BakeKey { art: source.id, side, scale, drop };
    let hit = cx.try_global::<Baked>().and_then(|b| b.0.get(&(key.art, side))).filter(|(d, _)| *d == drop).map(|(_, i)| i.clone());
    later.update(cx, |l, cx| match &hit {
        Some(image) if !l.ready(&key) => l.put(key, Picture(image.clone()), cx),
        Some(_) => {}
        None => l.ask(
            key,
            move || {
                let art = Buf::from_image(&source).unwrap_or_else(|| Buf::from_fn(1, 1, |_, _| [0.; 4]));
                Picture(bake(&art, side, drop, scale).to_image())
            },
            cx,
        ),
    });
    let done = later.read(cx).done.as_ref().filter(|(k, _)| k.side == side).map(|(k, p)| (*k, p.0.clone()));
    if let Some((k, image)) = &done
        && hit.is_none()
        && *k == key
    {
        cx.default_global::<Baked>().0.insert((key.art, side), (drop, image.clone()));
    }
    done.map(|(_, image)| image)
}

impl RenderOnce for AppIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        let m = AppMetrics::of(WidthClass::of_window(window)).scaled(k.text_scale);
        let (dim, cell) = if self.docked { (m.dock_icon, m.dock_cell) } else { (m.icon, crate::touch::MIN_TARGET) };
        let scale = window.scale_factor();
        let side = device(dim, scale);
        let drop = p.app_icon_drop();
        let two_lines = matches!(self.face, AppIconFace::Glyph { .. });
        let (image, glyph_overlay) = match self.face {
            AppIconFace::Art(art) => (picture(self.id.clone(), &art, side, drop, window, cx), None),
            AppIconFace::Glyph { icon: glyph_name, series } => {
                let tone = p.series(series);
                let (_, _, _, _, ink) = app_icon_tile_colors(tone);
                let img = glyph_picture(tone, side, drop, scale, cx);
                let overlay = div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon(glyph_name).size(dim * APP_ICON_GLYPH_RATIO).color(ink));
                (Some(img), Some(overlay))
            }
        };

        let art = canvas(
            |_, _, _| {},
            move |bounds, _, window, _| match image {
                Some(image) => {
                    let margin = raster::margin(drop, scale) as i32;
                    let from = ((side - outer(side)) / 2) as i32 - margin;
                    let full = outer(side) as i32 + 2 * margin;
                    let logical = |v: i32| Pixels::from(v as f32 / scale);
                    let at = Bounds::new(bounds.origin + point(logical(from), logical(from)), size(logical(full), logical(full)));
                    window.paint_image(at, at, Corners::default(), image, 0, false).ok();
                }
                None => window.paint_quad(fill(bounds, p.raised).corner_radii(bounds.size.width / 2.)),
            },
        );
        let badge = badge_text(self.badge);
        let spoken = self.spoken.unwrap_or_else(|| match &badge {
            Some(n) => format!("{}, {n}", self.name).into(),
            None => self.name.clone(),
        });
        let mark = badge.map(|text| {
            div()
                .absolute()
                .top(-m.badge_out)
                .right(-m.badge_out)
                .min_w(m.badge)
                .h(m.badge)
                .px(m.badge_pad)
                .flex()
                .items_center()
                .justify_center()
                .rounded(m.badge / 2.)
                .bg(p.accent)
                .border_1()
                .border_color(p.bg)
                .text_color(p.on_accent)
                .type_style(m.badge_text, None)
                .font_weight(FontWeight::BOLD)
                .tabular()
                .probe({
                    let text = text.clone();
                    move || Probe::new(Role::Pill).text(text)
                })
                .child(text)
        });
        let docked = self.docked;
        let name = self.name;
        let on_click = self.on_click.map(|f| -> OnClick { Box::new(move |e, w, cx| f(e, w, cx)) });
        Control::new(self.id, spoken, Role::Button).roving().activate(on_click).build(m.cell_radius, window, cx, |_, d| {
            d.flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(m.label_gap)
                .min_w(cell)
                .min_h(cell)
                .when(!docked, |d| d.w_full().min_w_0().p(m.cell_pad))
                .child(
                    div()
                        .relative()
                        .flex_none()
                        .size(dim)
                        .child(art.absolute().top_0().left_0().size_full())
                        .children(glyph_overlay)
                        .children(mark),
                )
                .when(!docked, |d| {
                    d.child(
                        div()
                            .max_w_full()
                            .when(two_lines, |l| l.w_full().h(m.label.line_height * 2.).text_center().line_clamp(2))
                            .when(!two_lines, |l| l.whitespace_nowrap())
                            .overflow_hidden()
                            .text_ellipsis()
                            .text_color(p.fg)
                            .type_style(m.label, None)
                            .child(crate::inspect::text(name)),
                    )
                })
        })
    }
}

#[cfg(test)]
#[path = "app_icon_tests.rs"]
mod tests;
