use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::interact::Control;
use super::{IconSource, IconTile, OnClick, TileSize, mix, tooltip};
use crate::inspect::Role;
use crate::{IconName, Kosmos, TypeStyled, icon};

type OnCrumb = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Voce di un [`Breadcrumb`]: `id` torna al gestore del clic.
#[derive(Clone)]
pub struct Crumb {
    pub id: SharedString,
    pub label: SharedString,
    pub icon: Option<IconSource>,
}

impl Crumb {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), icon: None }
    }

    /// `IconTile` Xs davanti all'etichetta (la sezione con la sua icona).
    pub fn icon(mut self, i: impl Into<IconSource>) -> Self {
        self.icon = Some(i.into());
        self
    }
}

/// Cosa si disegna di un percorso troppo largo: una voce o il «…» che ne sostituisce alcune.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Item(usize),
    Ellipsis,
}

/// Quali voci mostrare in `avail` pixel, date le larghezze `widths` delle voci, quella di un separatore (`sep`) e
/// quella del «…» (`dots`). Ordine di rinuncia: prima si nascondono le voci in mezzo (la prima e l'ultima restano,
/// poi si riprendono quante più voci finali possibile); se nemmeno prima+«…»+ultima entra, resta «…» + ultima, e
/// l'ultima si accorcia da sola. Pura: testata senza finestra.
pub fn fit(widths: &[f32], sep: f32, dots: f32, avail: f32) -> Vec<Slot> {
    let n = widths.len();
    let all = |r: std::ops::Range<usize>| r.map(Slot::Item);
    let total = |slots: &[Slot]| {
        slots.iter().map(|s| match s { Slot::Item(i) => widths[*i], Slot::Ellipsis => dots }).sum::<f32>() + sep * slots.len().saturating_sub(1) as f32
    };
    let full: Vec<Slot> = all(0..n).collect();
    if n <= 2 || total(&full) <= avail {
        return full;
    }
    // Nasconde h voci a partire dalla seconda: la prima più piccola h che entra.
    for h in 1..=n - 2 {
        let slots: Vec<Slot> = all(0..1).chain([Slot::Ellipsis]).chain(all(1 + h..n)).collect();
        if total(&slots) <= avail {
            return slots;
        }
    }
    vec![Slot::Ellipsis, Slot::Item(n - 1)]
}

/// Percorso «Materie › Analisi 1 › Funzioni»: voci cliccabili, l'ultima è la corrente (non cliccabile, più marcata).
/// Con `.max_width(px)` il percorso che non entra si accorcia in mezzo con «…» (tooltip con le voci nascoste); senza,
/// non si accorcia. `.on_click(|id, w, cx| ..)` riceve l'id della voce.
#[derive(IntoElement)]
pub struct Breadcrumb {
    id: Option<SharedString>,
    crumbs: Vec<Crumb>,
    max_width: Option<Pixels>,
    on_click: Option<OnCrumb>,
}

impl Breadcrumb {
    pub fn new(crumbs: impl IntoIterator<Item = Crumb>) -> Self {
        Self { id: None, crumbs: crumbs.into_iter().collect(), max_width: None, on_click: None }
    }

    /// Id del percorso, base degli id delle voci (hover, focus, ispettore). Senza, deriva dagli id delle voci: serve
    /// solo quando due percorsi con le stesse voci stanno nella stessa finestra.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn max_width(mut self, w: Pixels) -> Self {
        self.max_width = Some(w);
        self
    }

    pub fn on_click(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

fn fill<E: Styled + ParentElement>(d: E, gap: Pixels, pad: Pixels, radius: Pixels, tile: Option<IconTile>, label: SharedString) -> E {
    d.flex().items_center().gap(gap).min_w_0().px(pad).rounded(radius).children(tile).child(div().truncate().child(crate::inspect::text(label)))
}

impl RenderOnce for Breadcrumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let body = k.theme.type_scale.body;
        // Stima della larghezza del testo: il corpo medio di un carattere è circa 0,56 volte la dimensione.
        let ch = f32::from(body.size) * 0.56;
        let gap = sp.s1_5;
        let widths: Vec<f32> = self.crumbs.iter().map(|c| {
            let tile = if c.icon.is_some() { f32::from(TileSize::Xs.side() + gap) } else { 0. };
            tile + ch * c.label.chars().count() as f32 + 12.
        }).collect();
        let sep = f32::from(s.icon) * 0.8 + 2. * f32::from(gap);
        let slots = match self.max_width {
            Some(w) => fit(&widths, sep, ch * 1.5 + 12., f32::from(w)),
            None => (0..self.crumbs.len()).map(Slot::Item).collect(),
        };
        let last = self.crumbs.len().saturating_sub(1);
        let group = self.id.clone().unwrap_or_else(|| format!("kosmos-crumb-{}", self.crumbs.iter().map(|c| c.id.as_ref()).collect::<Vec<_>>().join("/")).into());
        let crumb_id = |i: usize| ElementId::NamedInteger(group.clone(), i as u64);
        // L'anello di focus esce dalla voce di `stroke + focus_ring_w`: la riga ritaglia (overflow_hidden) e lo
        // mozzava sul bordo sinistro; il margine negativo pari al padding lascia il layout dov'era.
        let out = k.theme.shape.stroke + k.theme.controls.focus_ring_w;
        let mut row = div().flex().items_center().gap(gap).min_w_0().overflow_hidden().p(out).m(-out).type_style(body, None);
        for (n, slot) in slots.iter().enumerate() {
            if n > 0 {
                row = row.child(icon(IconName::ChevronRight).size(s.icon * 0.8).color(p.fg3));
            }
            row = match *slot {
                Slot::Ellipsis => {
                    let hidden = |kept: &[Slot]| -> String {
                        (0..self.crumbs.len()).filter(|i| !kept.contains(&Slot::Item(*i))).map(|i| self.crumbs[i].label.to_string()).collect::<Vec<_>>().join(" › ")
                    };
                    row.child(div().id(ElementId::NamedInteger(group.clone(), u64::MAX)).flex_none().px(sp.s1).text_color(p.fg3).tooltip_show_delay(k.theme.motion.hover_open).tooltip(tooltip(hidden(&slots), None)).child("…"))
                }
                Slot::Item(i) => {
                    let c = &self.crumbs[i];
                    let current = i == last;
                    let tile = c.icon.clone().map(|ic| IconTile::new(ic).size(TileSize::Xs));
                    let (r, label) = (s.control_radius(), c.label.clone());
                    if current {
                        row.child(fill(div().id(crumb_id(i)), gap, sp.s1, r, tile, label).text_color(p.fg).font_weight(FontWeight::SEMIBOLD))
                    } else {
                        let (f, id) = (self.on_click.clone(), c.id.clone());
                        let go: Option<OnClick> = f.map(|f| -> OnClick { Box::new(move |_, w, cx| f(&id, w, cx)) });
                        row.child(
                            Control::new(crumb_id(i), c.label.clone(), Role::Button)
                                .activate(go)
                                .build(s.control_radius(), window, cx, |lv, d| {
                                    fill(d, gap, sp.s1, r, tile, label).flex_none().text_color(mix(p.fg2, p.fg, lv.hover)).bg(mix(transparent_black(), p.hover, lv.hover))
                                }),
                        )
                    }
                }
            };
        }
        row
    }
}

#[cfg(test)]
mod tests {
    use super::{Slot::*, fit};

    const W: [f32; 4] = [60., 80., 70., 90.];

    #[test]
    fn fits_when_there_is_room() {
        assert_eq!(fit(&W, 20., 20., 1000.), [Item(0), Item(1), Item(2), Item(3)]);
    }

    #[test]
    fn hides_middle_items_first_keeping_first_and_last() {
        // Intero: 300 + 60 = 360. Con una voce nascosta: 60+20+20+20+70+20+90 → 300 > 290; con due: 60,…,90 = 60+20+20+20+90 = 210.
        assert_eq!(fit(&W, 20., 20., 290.), [Item(0), Ellipsis, Item(3)]);
        assert_eq!(fit(&W, 20., 20., 330.), [Item(0), Ellipsis, Item(2), Item(3)]);
    }

    #[test]
    fn drops_the_first_when_even_first_dots_last_does_not_fit() {
        assert_eq!(fit(&W, 20., 20., 150.), [Ellipsis, Item(3)]);
    }

    #[test]
    fn short_paths_are_never_collapsed() {
        assert_eq!(fit(&[60., 80.], 20., 20., 10.), [Item(0), Item(1)]);
        assert_eq!(fit(&[60.], 20., 20., 10.), [Item(0)]);
        assert!(fit(&[], 20., 20., 10.).is_empty());
    }
}
