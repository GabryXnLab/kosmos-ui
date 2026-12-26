use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::later::{Later, Pictures};
use super::raster::{self, Buf, Shape, split, stack};
use super::wallpaper::device;
use crate::components::OnClick;
use crate::components::interact::Control;
use crate::inspect::{Inspect, Probe, Role};
use crate::tokens::app_grid::{APP_ICON_CURVE, APP_ICON_INSET, APP_ICON_RIM, app_icon_rim};
use crate::tokens::glass::Drop;
use crate::tokens::AppMetrics;
use crate::components::TypeStyled;
use crate::{Kosmos, WidthClass};

type Open = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Icona di app: il disegno ritagliato nella sagoma, con bordo di luce e ombra, l'etichetta sotto e il distintivo.
/// Misure dalla classe di larghezza della finestra ([`AppMetrics`]).
///
/// `art` è il percorso di un'immagine (PNG, SVG…) già risolto da chi la usa: un quadrato pieno, senza ritaglio né bordo,
/// che mette Kosmos. Lettura, decodifica e composizione stanno in sottofondo; finché non sono pronte, e se il file non si
/// legge, resta un tondo pieno.
#[derive(IntoElement, Clone)]
pub struct AppIcon {
    id: ElementId,
    name: SharedString,
    art: Arc<Path>,
    badge: u32,
    spoken: Option<SharedString>,
    docked: bool,
    on_click: Option<Open>,
}

impl AppIcon {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>, art: impl Into<Arc<Path>>) -> Self {
        Self { id: id.into(), name: name.into(), art: art.into(), badge: 0, spoken: None, docked: false, on_click: None }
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
        let image = picture(self.id.clone(), &self.art, side, drop, window, cx);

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
                .text_color(p.on_accent)
                .type_style(m.badge_text, None)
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
                .when(!docked, |d| d.p(m.cell_pad))
                .child(div().relative().flex_none().size(dim).child(art.absolute().top_0().left_0().size_full()).children(mark))
                .when(!docked, |d| {
                    d.child(div().max_w_full().overflow_hidden().whitespace_nowrap().text_ellipsis().text_color(p.fg).type_style(m.label, None).child(crate::inspect::text(name)))
                })
        })
    }
}

#[cfg(test)]
#[path = "app_icon_tests.rs"]
mod tests;
