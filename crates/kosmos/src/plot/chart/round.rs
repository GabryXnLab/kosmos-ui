//! `Donut`, `RadialBar` e `Gauge`: grafici ad archi su una base comune (`Round<F>`): legenda, scheda al passaggio con
//! le altre voci attenuate, ingresso a dissolvenza (spento col movimento ridotto), stato vuoto. I poligoni degli archi
//! si costruiscono quando cambiano dati o dimensioni; il fotogramma li clona.

use std::time::Instant;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::arcs::{Target, centroid, pick, sector_points};
use super::shared::{Empty, card, empty_view, floating, legend};
use crate::inspect::Inspect;
use crate::modules::Extent;
use crate::{Kosmos, Labels, Motion, Palette, TypeRole, TypeStyled};

/// Un arco da disegnare, in px dal centro.
#[derive(Clone, Copy)]
pub struct Arc {
    /// Voce a cui appartiene (hover, legenda); `None` = decorazione.
    pub slot: Option<usize>,
    pub color: Hsla,
    pub alpha: f32,
    pub r_in: f32,
    pub r_out: f32,
    pub span: (f32, f32),
    pub round: bool,
    /// Binario o indicatore: non si attenua quando un'altra voce è sotto il mouse.
    pub fixed: bool,
}

/// Intestazione e righe `(tinta, nome, valore)` di una scheda.
pub type Tip = (String, Vec<(Hsla, SharedString, String)>);

/// Cosa distingue un grafico ad archi dall'altro: la forma dei dati e come diventano archi.
pub trait Form: 'static {
    fn is_empty(&self) -> bool;
    /// Numero di voci della legenda (e di interruttori).
    fn len(&self) -> usize;
    /// `(nome, tinta)` di ogni voce della legenda; vuoto = senza legenda.
    fn entries(&self, p: &Palette) -> Vec<(SharedString, Hsla)>;
    fn arcs(&self, hidden: &[bool], radius: f32, p: &Palette) -> Vec<Arc>;
    /// Intestazione e righe `(tinta, nome, valore)` della scheda della voce `slot`; `None` = senza scheda.
    fn tip(&self, slot: usize, hidden: &[bool], p: &Palette, l: &Labels) -> Option<Tip>;
    /// Testo grande e piccolo al centro.
    fn centre(&self, l: &Labels) -> Option<(String, String)>;
    /// Seconda riga di ogni voce della legenda a lato; vuoto = nessuna.
    fn details(&self) -> Vec<Option<SharedString>> {
        Vec::new()
    }
    /// Valore allineato a destra di ogni voce della legenda a lato; vuoto = nessuno.
    fn value_texts(&self) -> Vec<Option<SharedString>> {
        Vec::new()
    }
    /// Anche la riga d'etichetta sotto il numero sta nel buco (altrimenti si disegna solo il numero).
    fn centre_small_fits(&self, _radius: f32) -> bool {
        true
    }
    /// Centro in grande: numero `Hero` ed etichetta `Eyebrow` maiuscola.
    fn centre_large(&self) -> bool {
        false
    }
    /// Il testo del centro sta nel buco lasciato dagli archi, dato il raggio disponibile.
    fn centre_fits(&self, _radius: f32) -> bool {
        true
    }
}

struct Cache {
    /// La palette fa parte della chiave: gli archi hanno già il colore dentro.
    key: (Bounds<Pixels>, u64, Palette),
    center: Point<Pixels>,
    arcs: Vec<(Arc, Path)>,
}

/// Vista con stato: `cx.new(|_| Donut::new().slices(..))` in un contenitore di **altezza fissa**.
pub struct Round<F: Form> {
    pub(super) data: F,
    hidden: Vec<bool>,
    version: u64,
    hover: Option<usize>,
    frame: Option<Bounds<Pixels>>,
    cache: Option<Cache>,
    born: Option<Instant>,
    empty: Option<Empty>,
    legend: bool,
    beside: Option<Pixels>,
    /// Lato da token ([`Extent`]), risolto in `render` con la densità del tema; ha la precedenza su `beside`.
    beside_ext: Option<Extent>,
    below: bool,
    /// Larghezza del contenitore con la legenda a lato, misurata all'ultimo disegno (0 = non ancora).
    avail: f32,
}

impl<F: Form> Round<F> {
    pub(super) fn with(data: F) -> Self {
        let mut r = Self { data, hidden: Vec::new(), version: 0, hover: None, frame: None, cache: None, born: None, empty: None, legend: true, beside: None, beside_ext: None, below: false, avail: 0. };
        r.sync();
        r
    }

    /// Dopo aver cambiato i dati: invalida la cache e riallinea la legenda.
    pub(super) fn sync(&mut self) {
        self.hidden.resize(self.data.len(), false);
        self.version += 1;
        self.hover = None;
    }

    /// Stato vuoto, mostrato quando non ci sono dati: titolo, spiegazione e un'azione.
    pub fn empty_state(mut self, title: impl Into<SharedString>, detail: impl Into<SharedString>, label: impl Into<SharedString>, on_action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.empty = Some(Empty::new(title, detail, label, on_action));
        self
    }

    /// Nasconde la legenda interna (cliccabile): l'anello usa tutta l'altezza e la legenda sta altrove, per esempio in `Pill`.
    pub fn show_legend(mut self, show: bool) -> Self {
        self.legend = show;
        self
    }

    /// Legenda a lato: il disegno è un quadrato di lato fisso `side` e la legenda (nome in grassetto, `Ring::detail` sotto)
    /// gli sta a destra se c'è larghezza, sotto altrimenti; il grafico prende l'altezza che serve e la legenda non si taglia.
    pub fn legend_beside(mut self, side: Pixels) -> Self {
        self.beside = Some(side);
        self
    }

    /// Come `legend_beside`, ma la legenda sta sempre sotto l'anello, a tutta larghezza: per card strette, dove a destra
    /// non c'è posto. I nomi lunghi si troncano con l'ellissi, i valori restano interi.
    pub fn legend_below(mut self, side: Pixels) -> Self {
        self.beside = Some(side);
        self.below = true;
        self
    }

    /// Come `legend_beside`, con il lato da token (`Extent::Units(36)` = 144 px): raggiungibile dal solo prelude, senza `px`.
    pub fn legend_beside_size(mut self, side: Extent) -> Self {
        self.beside_ext = Some(side);
        self
    }

    /// Come `legend_below`, con il lato da token ([`Extent`]).
    pub fn legend_below_size(mut self, side: Extent) -> Self {
        self.beside_ext = Some(side);
        self.below = true;
        self
    }

    /// Accende o spegne una voce (la legenda lo fa con un clic).
    pub fn toggle(&mut self, i: usize, cx: &mut Context<Self>) {
        if let Some(h) = self.hidden.get_mut(i) {
            *h = !*h;
            self.version += 1;
            self.hover = None;
            cx.notify();
        }
    }

    pub fn hidden(&self) -> &[bool] {
        &self.hidden
    }

    fn hover_at(&mut self, pos: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(c) = &self.cache else { return };
        let (dx, dy) = (f32::from(pos.x - c.center.x), f32::from(pos.y - c.center.y));
        let targets: Vec<Target> = c.arcs.iter().filter_map(|(a, _)| Some(Target { slot: a.slot?, r_in: a.r_in, r_out: a.r_out, span: a.span })).collect();
        let hit = pick(&targets, dx, dy);
        if hit != self.hover {
            self.hover = hit;
            cx.notify();
        }
    }

    fn rebuild(&mut self, b: Bounds<Pixels>, p: &Palette) {
        let key = (b, self.version, *p);
        if self.cache.as_ref().is_some_and(|c| c.key == key) {
            return;
        }
        let center = b.center();
        let arcs = self
            .data
            .arcs(&self.hidden, (f32::from(b.size.width.min(b.size.height)) * 0.5 - 2.).max(4.), p)
            .into_iter()
            .filter(|a| a.span.1 > a.span.0)
            .filter_map(|a| {
                let pts = sector_points((f32::from(center.x), f32::from(center.y)), a.r_in, a.r_out, a.span, a.round);
                let mut pb = PathBuilder::fill();
                pb.add_polygon(&pts.iter().map(|&(x, y)| point(px(x), px(y))).collect::<Vec<_>>(), true);
                Some((a, pb.build().ok()?))
            })
            .collect();
        self.cache = Some(Cache { key, center, arcs });
    }

    /// Misura la larghezza del contenitore e, se è cambiata, ridisegna con il lato del disegno adattato.
    fn measure(&mut self, w: f32, cx: &mut Context<Self>) {
        if (w - self.avail).abs() > 0.5 {
            self.avail = w;
            cx.notify();
        }
    }

    fn paint(&mut self, b: Bounds<Pixels>, m: Motion, p: &Palette, w: &mut Window, cx: &mut Context<Self>) {
        self.frame = Some(b);
        self.rebuild(b, p);
        let born = *self.born.get_or_insert_with(Instant::now);
        let t = if cx.reduce_motion() { 1. } else { born.elapsed().as_secs_f32() / m.slow.as_secs_f32() };
        let k = if t >= 1. { 1. } else { m.appear.apply(t).clamp(0., 1.) };
        if t < 1. {
            w.request_animation_frame();
        }
        let Some(cache) = &self.cache else { return };
        for (a, path) in &cache.arcs {
            let dim = if self.hover.is_some_and(|h| a.slot != Some(h)) && !a.fixed { 0.45 } else { 1. };
            w.paint_path(path.clone(), a.color.opacity(a.alpha * dim * k));
        }
    }

    fn tooltip(&self, p: &Palette, mono: &'static str, cx: &App) -> Option<AnyElement> {
        let (slot, frame, cache) = (self.hover?, self.frame?, self.cache.as_ref()?);
        let (header, rows) = self.data.tip(slot, &self.hidden, p, Labels::get(cx)).filter(|(_, r)| !r.is_empty())?;
        let (a, _) = cache.arcs.iter().find(|(a, _)| a.slot == Some(slot) && !a.fixed)?;
        let (x, y) = centroid((f32::from(cache.center.x - frame.origin.x), f32::from(cache.center.y - frame.origin.y)), a.r_in, a.r_out, a.span);
        Some(floating(card(header, rows, p, mono), x, 14., (y - 14.).max(0.), frame.size.width, true, cx))
    }
}

impl<F: Form> Render for Round<F> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, m) = (*k.palette(), k.theme.shape, k.theme.motion);
        let id = cx.entity_id();
        if self.data.is_empty() {
            return empty_view(self.empty.as_ref(), id, cx);
        }
        let (me, leave, measure) = (cx.entity(), cx.entity(), cx.entity());
        let side = self.beside_ext.map(|e| e.pixels(&k.theme.space)).or(self.beside).map(|s| if self.below { s } else { px(super::beside::ring_side(f32::from(s), self.avail)) });
        let entries = self.data.entries(&p);
        let multi = entries.len() > 1 && self.legend && side.is_none();
        let items = entries.into_iter().enumerate().map(|(i, (n, c))| (n, c, self.hidden[i]));
        let legend = legend(items, 0.., id, &p, s.r_sm, window, cx, Self::toggle);
        let radius = self.frame.map(|f| (f32::from(f.size.width.min(f.size.height)) * 0.5 - 2.).max(4.));
        let fits = radius.is_none_or(|r| self.data.centre_fits(r));
        let beside_legend = side.map(|_| super::beside::legend(self.data.entries(&p), self.data.details(), self.data.value_texts(), &self.hidden, id, &p, s.r_sm, k.theme.fonts.mono, window, cx, Self::toggle));
        let beside_legend = beside_legend.map(|l| if self.below { l.w_full().min_w_0().flex_none() } else { l });
        let large = self.data.centre_large();
        let small_fits = radius.is_none_or(|r| self.data.centre_small_fits(r));
        let centre = self.data.centre(Labels::get(cx)).filter(|_| fits).map(|(big, small)| {
            div()
                .absolute()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(if large { 2. } else { 0. }))
                .child(div().role(if large { TypeRole::Hero } else { TypeRole::Heading }, cx).tabular().text_color(p.fg).child(big)) // componente: TypeStyled::role (stile del testo, non accessibilità)
                .when(small_fits, |d| d.child(div().role(if large { TypeRole::Eyebrow } else { TypeRole::Small }, cx).text_color(p.fg3).child(if large { small.to_uppercase() } else { small }))) // componente: TypeStyled::role (stile del testo, non accessibilità)
        });
        let root = match side {
            Some(_) if self.below => div().w_full().flex().flex_col().items_center().gap_3(),
            Some(_) => div()
                .w_full()
                .relative()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(super::beside::GAP))
                .child(canvas(|_, _, _| (), move |b, _, _, cx| measure.update(cx, |c, cx| c.measure(f32::from(b.size.width), cx))).absolute().size_full()),
            None => div().size_full().flex().flex_col().gap_1(),
        };
        root
            .probe(|| {
                let names = self.data.entries(&p);
                super::shared::figure_probe(names.iter().map(|(n, _)| n), cx)
            })
            .when(multi, |d| d.child(legend))
            .child(
                div()
                    .id(("kosmos-round", id))
                    .relative()
                    .when_some(side, |d, side| d.size(side).flex_none())
                    .when(side.is_none(), |d| d.flex_1().min_h(px(60.)))
                    .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| this.hover_at(e.position, cx)))
                    .on_hover(move |inside, _, cx| {
                        if !*inside {
                            leave.update(cx, |c, cx| {
                                if c.hover.take().is_some() {
                                    cx.notify();
                                }
                            });
                        }
                    })
                    .child(canvas(|_, _, _| (), move |b, _, w, cx| me.update(cx, |c, cx| c.paint(b, m, &p, w, cx))).absolute().size_full())
                    .children(centre)
                    .children(self.tooltip(&p, k.theme.fonts.mono, cx)),
            )
            .children(beside_legend)
            .into_any_element()
    }
}

#[cfg(test)]
mod size_tests {
    use gpui_kit::{Bounds, point, px, size};

    use super::super::rounds::{Donut, RadialBar, Slice};
    use super::Extent;
    use crate::presets;

    #[test]
    fn arcs_follow_the_palette_when_the_theme_changes() {
        let t = presets::athena();
        let b = Bounds::new(point(px(0.), px(0.)), size(px(120.), px(120.)));
        let mut d = Donut::new().slices(vec![Slice::new("a", 30.), Slice::new("b", 10.)]);
        let colors = |d: &mut Donut, p| {
            d.rebuild(b, p);
            d.cache.as_ref().map(|c| c.arcs.iter().map(|(a, _)| a.color).collect::<Vec<_>>())
        };
        let dark = colors(&mut d, &t.dark);
        let fresh = colors(&mut Donut::new().slices(vec![Slice::new("a", 30.), Slice::new("b", 10.)]), &t.light);
        assert_ne!(dark, fresh);
        assert_eq!(colors(&mut d, &t.light), fresh);
    }

    #[test]
    fn legend_size_variants_set_the_token_side_and_below() {
        let r = RadialBar::new().legend_beside_size(Extent::Units(36));
        assert!(matches!(r.beside_ext, Some(Extent::Units(36))) && !r.below);
        let r = RadialBar::new().legend_below_size(Extent::Units(36));
        assert!(matches!(r.beside_ext, Some(Extent::Units(36))) && r.below);
    }
}
