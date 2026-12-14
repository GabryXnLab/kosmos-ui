use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::interact::{Control, ForcedState, forced};
use super::{Kbd, Spinner, mix};
use crate::TypeStyled;
use crate::inspect::{Inspect, Probe, Role};
use crate::labels::Labels;
use crate::{IconName, Kosmos, Shape, icon};

/// Immagine da un percorso, un indirizzo o dati in memoria, con il segnaposto mentre arriva (un `Spinner` su fondo
/// neutro) e lo stato d'errore se non si carica (icona ed etichetta di `Labels::media`). `alt` è obbligatorio: è il
/// testo accessibile e il nodo dell'ispettore. Di default riempie la larghezza, alta 3,5 righe di lista, ritagliata (`cover`).
#[derive(IntoElement)]
pub struct Picture {
    id: ElementId,
    source: ImageSource,
    alt: SharedString,
    w: Option<Pixels>,
    h: Option<Pixels>,
    contain: bool,
    ratio: Option<f32>,
    fill: bool,
    overlay: Vec<AnyElement>,
    fallback: Option<Fallback>,
}

type Fallback = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Porta la `Window` e l'`App` al fallback dell'app: `with_fallback` di GPUI non le passa.
#[derive(IntoElement)]
struct FallbackHost(Fallback);

impl RenderOnce for FallbackHost {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        div().size_full().child((self.0)(window, cx))
    }
}

impl Picture {
    pub fn new(id: impl Into<ElementId>, source: impl Into<ImageSource>, alt: impl Into<SharedString>) -> Self {
        Self { id: id.into(), source: source.into(), alt: alt.into(), w: None, h: None, contain: false, ratio: None, fill: false, overlay: Vec::new(), fallback: None }
    }

    /// Larghezza naturale: un massimo, che si restringe se il contenitore è più stretto (con `aspect_ratio` l'altezza segue).
    pub fn w(mut self, w: Pixels) -> Self {
        self.w = Some(w);
        self
    }

    pub fn h(mut self, h: Pixels) -> Self {
        self.h = Some(h);
        self
    }

    /// Mostra l'immagine intera (con margini) invece di ritagliarla.
    pub fn contain(mut self) -> Self {
        self.contain = true;
        self
    }

    /// Riquadro col rapporto larghezza / altezza dell'immagine: larghezza piena del contenitore (o `.w`), altezza
    /// derivata. Con un'immagine dello stesso rapporto non c'è né taglio né margine, e un `overlay` in coordinate
    /// relative combacia. Prevale sull'altezza di default; un `.h` esplicito prevale su `aspect_ratio`.
    pub fn aspect_ratio(mut self, ratio: f32) -> Self {
        self.ratio = Some(ratio);
        self
    }

    /// Riempie il contenitore (larghezza e altezza piene, `cover`; `.contain()` resta valido). Il contenitore deve avere un'altezza.
    pub fn fill(mut self) -> Self {
        self.fill = true;
        self
    }

    /// Figlio posizionato in assoluto sopra il riquadro dell'immagine (stesso riquadro, coordinate relative, a
    /// piena misura): l'app vi disegna evidenziazioni ed etichette. Si disegna sempre, anche con l'immagine in attesa o mancante.
    pub fn overlay(mut self, child: impl IntoElement) -> Self {
        self.overlay.push(child.into_any_element());
        self
    }

    /// Sostituisce icona ed etichetta dello stato d'errore; il riquadro e il nodo accessibile (`alt`) restano.
    pub fn fallback(mut self, f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.fallback = Some(Rc::new(f));
        self
    }
}

/// Misura dello `Spinner` del segnaposto: il doppio dell'icona, perché a 18 px il tratto da 1,5 px su un fondo scuro si perde.
pub(crate) fn placeholder_spinner_size(s: &Shape) -> Pixels {
    s.icon * 2.
}

impl RenderOnce for Picture {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp) = (*k.palette(), k.theme.shape, k.theme.space);
        let custom = self.fallback;
        let failed = Labels::get(cx).media.image_failed.clone();
        let spinner_size = placeholder_spinner_size(&s);
        let spin_id = ElementId::NamedChild(self.id.clone().into(), "attesa".into());
        let loading = move || {
            div().size_full().flex().items_center().justify_center().child(Spinner::new(spin_id.clone()).size(spinner_size).color(p.fg2)).into_any_element()
        };
        let fallback = move || {
            if let Some(f) = custom.clone() {
                return FallbackHost(f).into_any_element();
            }
            div()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(sp.s1_5)
                .probe(|| Probe::new(Role::Alert).text(failed.clone()))
                .type_style(k.theme.type_scale.small, None)
                .text_color(p.fg3)
                .child(icon(IconName::ImageOff).size(s.icon * 1.25).color(p.fg3))
                .child(failed.clone())
                .into_any_element()
        };
        let (alt, img_id) = (self.alt, ElementId::NamedChild(self.id.clone().into(), "img".into()));
        div()
            .id(self.id)
            .flex_none()
            .relative()
            .overflow_hidden()
            .when_some(self.w, |d, w| d.w(w).max_w_full())
            .when(self.w.is_none(), |d| d.w_full())
            .when_some(self.h, |d, h| d.h(h))
            .when(self.h.is_none(), |d| match (self.ratio, self.fill) {
                (Some(r), _) => d.aspect_ratio(r),
                (None, true) => d.h_full(),
                (None, false) => d.h(s.row_h * 3.5),
            })
            .rounded(s.r_md)
            .bg(p.raised)
            .border_1()
            .border_color(p.line)
            .probe(|| Probe::new(Role::Image).text(alt))
            .child(
                img(self.source)
                    .id(img_id)
                    .size_full()
                    .rounded(Shape::inner(s.r_md, sp.s0_5))
                    .object_fit(if self.contain { ObjectFit::Contain } else { ObjectFit::Cover })
                    .with_loading(loading)
                    .with_fallback(fallback),
            )
            .when(!self.overlay.is_empty(), |d| d.child(div().absolute().top_0().left_0().size_full().children(self.overlay)))
    }
}

/// Nome del gruppo che lega il testo allo stato di trascinamento della zona (una sola zona per sotto-albero).
const GROUP: &str = "kosmos-dropzone";

type OnDrop = Rc<dyn Fn(&[PathBuf], &mut Window, &mut App)>;
type OnBrowse = Rc<dyn Fn(&mut Window, &mut App)>;

/// Zona dove si rilasciano file dal sistema: bordo tratteggiato, e con file trascinati sopra bordo e fondo
/// dell'accento. `on_drop` riceve i percorsi una volta sola per rilascio. Per chi non può trascinare (tastiera),
/// `on_browse` la rende un bottone focalizzabile (Invio o clic) con cui l'app apre la propria scelta file.
#[derive(IntoElement)]
pub struct DropZone {
    id: ElementId,
    on_drop: Option<OnDrop>,
    on_browse: Option<OnBrowse>,
}

impl DropZone {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), on_drop: None, on_browse: None }
    }

    pub fn on_drop(mut self, f: impl Fn(&[PathBuf], &mut Window, &mut App) + 'static) -> Self {
        self.on_drop = Some(Rc::new(f));
        self
    }

    pub fn on_browse(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_browse = Some(Rc::new(f));
        self
    }
}

/// Aspetto e testi della zona, letti una volta prima di costruire l'elemento.
struct Look {
    k: Kosmos,
    hint: SharedString,
    release: SharedString,
    or: SharedString,
    browse: SharedString,
    key: SharedString,
    over: bool,
}

fn frame<E: Styled + InteractiveElement + ParentElement + FluentBuilder>(d: E, look: &Look, hover: f32, browse: bool, on_drop: Option<OnDrop>) -> E {
    let Look { k, hint, release, or, browse: browse_label, key, over } = look;
    let (p, s, sp) = (*k.palette(), k.theme.shape, k.theme.space);
    let (edge, fill) = if *over { (p.accent, p.soft(p.accent)) } else { (p.line_strong, mix(gpui_kit::transparent_black(), p.hover, hover)) };
    d.group(GROUP)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(sp.s1_5)
        .w_full()
        .h(s.row_h * 3.)
        .px(sp.s4)
        .rounded(s.r_lg)
        .border_2()
        .border_dashed()
        .border_color(edge)
        .bg(fill)
        .drag_over::<ExternalPaths>(move |st, _, _, _| st.border_color(p.accent).bg(p.soft(p.accent)))
        .when_some(on_drop, |d, f| d.on_drop(move |paths: &ExternalPaths, w, cx| f(paths.paths(), w, cx)))
        .child(icon(IconName::FileUp).size(s.icon * 1.5).color(if *over { p.accent } else { p.fg3 }))
        .child(
            div()
                .type_style(k.theme.type_scale.body, None)
                .text_color(p.fg)
                .child(div().id("indica").when(*over, |d| d.hidden()).group_drag_over::<ExternalPaths>(GROUP, |s| s.hidden()).child(hint.clone()))
                .child(div().id("rilascia").when(!*over, |d| d.hidden()).group_drag_over::<ExternalPaths>(GROUP, |s| s.block()).child(release.clone())),
        )
        .when(browse, |d| {
            d.child(
                div()
                    .flex()
                    .items_center()
                    .gap(sp.s1_5)
                    .type_style(k.theme.type_scale.small, None)
                    .text_color(p.fg3)
                    .child(or.clone())
                    .child(div().text_color(p.accent).underline().child(browse_label.clone()))
                    .child(Kbd::new(key.clone())),
            )
        })
}

impl RenderOnce for DropZone {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let l = &Labels::get(cx).media;
        let look = Look {
            k,
            hint: l.drop_hint.clone(),
            release: l.drop_release.clone(),
            or: l.drop_or.clone(),
            browse: l.drop_browse.clone(),
            key: l.drop_key.clone(),
            over: forced(&self.id) == Some(ForcedState::Drop),
        };
        match self.on_browse {
            Some(browse) => {
                let (hint, on_drop) = (look.hint.clone(), self.on_drop);
                Control::new(self.id, hint, Role::Button)
                    .activate(Some(Box::new(move |_, w, cx| browse(w, cx))))
                    .build(k.theme.shape.r_lg, window, cx, move |lv, d| frame(d, &look, lv.hover, true, on_drop))
                    .into_any_element()
            }
            None => {
                let hint = look.hint.clone();
                frame(div().id(self.id), &look, 0., false, self.on_drop).probe(|| Probe::new(Role::DropZone).text(hint)).into_any_element()
            }
        }
    }
}
