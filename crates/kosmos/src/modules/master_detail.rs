use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;
use std::rc::Rc;

use crate::data::{Column, Selection};
use crate::labels::Labels;
use crate::panels::MenuEntry;
use crate::{Button, EmptyState, IconName, InputState, Kosmos, ScrollArea, Split, VeilLevel};
use gpui_kit::component::input::InputEvent;

/// Indici delle voci il cui titolo o sottotitolo contiene `query` (senza distinguere le maiuscole);
/// query vuota = tutte, nell'ordine dato.
pub fn filter_items(items: &[ListItem], query: &str) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    let hit = |it: &ListItem| item_hit(it, &q);
    if q.is_empty() {
        return (0..items.len()).collect();
    }
    let mut out: Vec<usize> = Vec::new();
    let mut group: Option<usize> = None;
    for (i, it) in items.iter().enumerate() {
        if it.group {
            group = Some(i);
        } else if hit(it) {
            out.extend(group.take());
            out.push(i);
        }
    }
    out
}

/// Titolo o sottotitolo contengono `q` (già minuscola e senza spazi ai bordi).
pub(crate) fn item_hit(it: &ListItem, q: &str) -> bool {
    it.title.to_lowercase().contains(q) || it.subtitle.as_ref().is_some_and(|s| s.to_lowercase().contains(q))
}

/// Posizione successiva dopo un passo `delta` fra `len` voci mostrate, senza giro: si ferma agli estremi.
/// Senza selezione, il primo passo avanti sceglie la prima voce e quello indietro l'ultima.
pub(crate) fn step_position(current: Option<usize>, delta: isize, len: usize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    Some(match current {
        None if delta >= 0 => 0,
        None => len - 1,
        Some(c) => (c as isize + delta).clamp(0, len as isize - 1) as usize,
    })
}

/// Eventi dell'elenco. `#[non_exhaustive]`: ascoltali con un `match` con braccio `_`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MasterDetailEvent {
    /// Id della voce scelta dall'utente (clic o frecce).
    Selected(SharedString),
    /// Id della voce attivata: doppio clic o Invio sulla riga (mai una cartella o un gruppo: si aprono e si chiudono).
    Activated(SharedString),
}

/// Selezione.
///
/// Emessa a ogni cambio, anche con selezione singola: `ids` nell'ordine dell'elenco, `active` è
/// la voce che mostra il dettaglio.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MasterDetailSelection {
    pub ids: Vec<SharedString>,
    pub active: Option<SharedString>,
}

pub use super::master_detail_item::ListItem;
use super::master_detail_list::{ListStatus, MasterRowState};
use super::master_detail_tree::{DropAt, MasterDetailMove, MasterDetailToggle, TreeRow, has_tree, visible_rows};
type DetailFn = Box<dyn Fn(&ListItem, &mut Window, &mut App) -> AnyElement>;
pub(super) type RowFn = Rc<dyn Fn(&ListItem, MasterRowState, &mut Window, &mut App) -> AnyElement>;
type RatioFn = Rc<dyn Fn(f32, &mut Window, &mut App)>;
pub(super) type MenuFn = Rc<dyn Fn(&ListItem, &[SharedString]) -> Vec<MenuEntry>>;
pub(super) type FooterFn = Rc<dyn Fn(&[SharedString], &mut Window, &mut App) -> Option<AnyElement>>;

/// Elenco a sinistra e dettaglio a destra (separati da uno [`Split`]). Sotto `Shape::compact_below` mostra una colonna
/// alla volta, con «Elenco» per tornare indietro. Stati vuoti integrati; frecce su/giù con l'elenco a fuoco.
pub struct MasterDetail {
    pub(super) id: &'static str,
    pub(super) items: Vec<ListItem>,
    /// Righe a schermo (voci, profondità, cartelle aperte), dopo filtro e cartelle chiuse.
    pub(super) rows: Vec<TreeRow>,
    /// Ci sono cartelle o figli: le righe senza chevron riservano la sua colonna.
    pub(super) tree: bool,
    pub(super) collapsed: std::collections::HashSet<SharedString>,
    /// Voce su cui sta il cursore quando è una cartella (la selezione non la contiene).
    pub(super) cursor: Option<usize>,
    pub(super) reorder: bool,
    pub(super) drop: Option<DropAt>,
    pub(super) hover_open: Option<gpui_kit::Task<()>>,
    /// Striscia di rilascio in radice (solo durante un trascinamento): le righe sotto di essa non contano.
    pub(super) strip: Option<Bounds<Pixels>>,
    /// Per indice in `items`; la voce attiva (`primary`) è quella del dettaglio.
    pub(super) sel: Selection,
    multi: bool,
    detail_open: bool,
    detail_hidden: bool,
    pub(super) search: Option<Entity<InputState>>,
    detail: DetailFn,
    pub(super) row: Option<RowFn>,
    pub(super) menu: Option<MenuFn>,
    pub(super) footer: Option<FooterFn>,
    pub(super) status: Option<ListStatus>,
    pub(super) focus: FocusHandle,
    /// Riga che prende il focus al prossimo disegno (dopo le frecce): il focus reale segue il cursore.
    pub(super) focus_row: std::cell::Cell<Option<usize>>,
    pub(super) scroll: ScrollHandle,
    pub(super) veil: VeilLevel,
    pub(super) columns: Vec<Column>,
    pub(super) actions: Option<RowFn>,
    /// Ingombro dello slot delle azioni di riga, misurato al disegno e letto dall'intestazione.
    pub(super) actions_w: super::master_detail_columns::ActionsWidth,
    /// Larghezza fissata dall'app per lo slot delle azioni (`None` = la più larga fra le righe).
    pub(super) actions_fixed: Option<crate::Extent>,
    ratio: f32,
    /// Scorrimento del dettaglio e voce a cui appartiene: sopravvive al passaggio fra una e due colonne.
    pub(super) detail_scroll: ScrollHandle,
    detail_for: Option<SharedString>,
    /// Elenco a schermo nel fotogramma scorso e riga che aveva il focus quando il dettaglio l'ha sostituito.
    pub(super) list_was_shown: bool,
    pub(super) lost_focus: Option<FocusHandle>,
    min: (f32, f32),
    on_ratio: Option<RatioFn>,
    _sub: Option<Subscription>,
}

impl EventEmitter<MasterDetailEvent> for MasterDetail {}
impl EventEmitter<MasterDetailSelection> for MasterDetail {}
impl EventEmitter<MasterDetailMove> for MasterDetail {}
impl EventEmitter<MasterDetailToggle> for MasterDetail {}

impl MasterDetail {
    /// `search` = segnaposto del campo di ricerca (`None` = nessuna ricerca); `detail` disegna il dettaglio di una voce.
    pub fn new(
        id: &'static str,
        items: Vec<ListItem>,
        search: Option<&str>,
        detail: impl Fn(&ListItem, &mut Window, &mut App) -> AnyElement + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = search.map(|ph| cx.new(|cx| InputState::new(window, cx).placeholder(ph.to_string())));
        let sub = input.as_ref().map(|i| {
            cx.subscribe_in(i, window, |this, input, ev: &InputEvent, _, cx| {
                if matches!(ev, InputEvent::Change) {
                    let q = input.read(cx).value();
                    this.refilter(&q);
                    cx.notify();
                }
            })
        });
        let collapsed = Default::default();
        let rows = visible_rows(&items, &collapsed, "");
        Self {
            id,
            tree: has_tree(&items),
            items,
            rows,
            collapsed,
            cursor: None,
            reorder: false,
            drop: None,
            hover_open: None,
            strip: None,
            sel: Selection::default(),
            multi: false,
            detail_open: false,
            detail_hidden: false,
            search: input,
            detail: Box::new(detail),
            row: None,
            menu: None,
            footer: None,
            status: None,
            focus: cx.focus_handle(),
            focus_row: std::cell::Cell::new(None),
            scroll: ScrollHandle::new(),
            veil: VeilLevel::Bg,
            columns: Vec::new(),
            actions: None,
            actions_w: Default::default(),
            actions_fixed: None,
            ratio: 0.34,
            detail_scroll: ScrollHandle::new(),
            detail_for: None,
            list_was_shown: false,
            lost_focus: None,
            min: (220., 320.),
            on_ratio: None,
            _sub: sub,
        }
    }

    /// Riga disegnata dall'app al posto di quella standard: Kosmos tiene id stabile, selezione, sfondo, fuoco, menu e
    /// frecce; l'app il contenuto (colonne, pulsanti, rientro). Il trascinamento sta nel contenuto dell'app: Kosmos non
    /// intercetta il tasto premuto (il clic parte al rilascio). Le righe di gruppo passano da qui con `selected: false`.
    pub fn row(mut self, f: impl Fn(&ListItem, MasterRowState, &mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.row = Some(Rc::new(f));
        self
    }

    /// Elenco a colonne con intestazione; celle da `ListItem::cells`.
    ///
    /// La prima colonna porta rientro, chevron e icona. Le larghezze le decide un piano unico per intestazione e righe: `width` fissa, `grow` prende il
    /// resto fino a `min`, e quando non ci stanno si nascondono le colonne di `priority` più bassa. Non vale per le
    /// righe disegnate con `.row(..)`. Senza colonne l'elenco è quello di prima.
    pub fn columns(mut self, columns: Vec<Column>) -> Self {
        self.columns = columns;
        self
    }

    /// Proporzione iniziale dell'elenco (default 0,34).
    ///
    /// Poi la decide l'utente trascinando il divisore.
    pub fn ratio(mut self, ratio: f32) -> Self {
        self.ratio = ratio;
        self
    }

    /// Minimi in px di elenco e dettaglio (220 e 320).
    pub fn min(mut self, master: f32, detail: f32) -> Self {
        self.min = (master, detail);
        self
    }

    /// Al rilascio del divisore, con la proporzione da salvare.
    ///
    /// L'app la ripassa con `.ratio(..)` alla prossima apertura.
    pub fn on_ratio_change(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_ratio = Some(Rc::new(f));
        self
    }

    /// Azioni di riga a destra.
    ///
    /// Visibili al passaggio, sulla riga selezionata e su quella col fuoco, senza sfondo
    /// proprio (ereditano quello della riga); il clic su un'azione non seleziona né apre la riga. Solo nell'elenco a
    /// colonne, l'intestazione lascia loro lo spazio.
    pub fn row_actions(mut self, f: impl Fn(&ListItem, MasterRowState, &mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.actions = Some(Rc::new(f));
        self
    }

    /// Fissa la larghezza dello slot delle azioni di riga, uguale per tutte le righe. Senza, Kosmos riserva quella della
    /// riga con più azioni; serve se le azioni compaiono solo al passaggio e si vuole lo spazio subito.
    pub fn row_actions_width(mut self, width: impl Into<crate::Extent>) -> Self {
        self.actions_fixed = Some(width.into());
        self
    }

    /// Livello su cui poggia il componente (default `Bg`): il velo delle liste che scorrono sfuma verso questo colore;
    /// dentro una `Card` va `VeilLevel::Surface`.
    pub fn over(mut self, level: VeilLevel) -> Self {
        self.veil = level;
        self
    }

    /// Selezione multipla: clic, Ctrl+clic (aggiunge o toglie), Maiusc+clic (intervallo). Il dettaglio mostra la voce
    /// attiva; l'app ascolta [`MasterDetailSelection`].
    pub fn multi_select(mut self) -> Self {
        self.multi = true;
        self
    }

    /// Menu del tasto destro: le voci si calcolano all'apertura con la voce cliccata e gli id selezionati (se la voce
    /// non era selezionata, il clic destro l'ha resa l'unica). Vale anche per le righe di gruppo.
    pub fn menu(mut self, f: impl Fn(&ListItem, &[SharedString]) -> Vec<MenuEntry> + 'static) -> Self {
        self.menu = Some(Rc::new(f));
        self
    }

    /// Barra sotto l'elenco (azioni di gruppo): l'app riceve gli id selezionati e restituisce `None` per nasconderla.
    pub fn footer(mut self, f: impl Fn(&[SharedString], &mut Window, &mut App) -> Option<AnyElement> + 'static) -> Self {
        self.footer = Some(Rc::new(f));
        self
    }

    /// Stato dell'elenco fornito dall'app (caricamento, ignoto, errore) al posto delle righe; `None` torna all'elenco.
    pub fn set_status(&mut self, status: Option<ListStatus>, cx: &mut Context<Self>) {
        self.status = status;
        cx.notify();
    }

    /// Nasconde o mostra il dettaglio anche sopra `Shape::compact_below` (scorciatoia dell'app); sotto la soglia vale
    /// la scelta «una colonna alla volta».
    pub fn set_detail_hidden(&mut self, hidden: bool, cx: &mut Context<Self>) {
        self.detail_hidden = hidden;
        cx.notify();
    }

    pub fn detail_hidden(&self) -> bool {
        self.detail_hidden
    }

    pub(super) fn refilter(&mut self, query: &str) {
        self.rows = visible_rows(&self.items, &self.collapsed, query);
    }

    /// Sostituisce le voci; selezione e voce attiva restano sugli stessi id.
    pub fn set_items(&mut self, items: Vec<ListItem>, cx: &mut Context<Self>) {
        let ids = self.selected_ids();
        let active = self.selected().map(|it| it.id.clone());
        let cursor = self.cursor.map(|c| self.items[c].id.clone());
        let anchor = self.sel.anchor().and_then(|a| self.items.get(a)).map(|it| it.id.clone());
        // Il bersaglio del trascinamento indica le voci per indice: resta solo se albero e righe sono quelli di prima
        // (dati ricaricati a puntatore fermo), altrimenti lo rimette il prossimo movimento.
        let shape = |it: &ListItem| (it.id.clone(), it.parent.clone(), it.folder, it.group);
        let same = self.drop.is_some() && self.items.iter().map(shape).eq(items.iter().map(shape));
        let rows = std::mem::take(&mut self.rows);
        self.tree = has_tree(&items);
        self.items = items;
        self.cursor = cursor.and_then(|id| self.items.iter().position(|it| it.id == id));
        let pos = |id: &SharedString| self.items.iter().position(|it| it.id == *id && !it.group && !it.folder);
        let keys: Vec<usize> = ids.iter().filter_map(pos).collect();
        self.sel = Selection::of(keys, active.as_ref().and_then(pos)).anchored_at(anchor.as_ref().and_then(pos));
        self.close_empty_detail();
        let q = self.search.as_ref().map(|s| s.read(cx).value()).unwrap_or_default();
        self.refilter(&q);
        if !same || rows != self.rows {
            (self.drop, self.hover_open, self.strip) = (None, None, None);
        }
        cx.notify();
    }

    /// La voce attiva (quella del dettaglio).
    pub fn selected(&self) -> Option<&ListItem> {
        self.sel.primary().and_then(|i| self.items.get(i))
    }

    /// Id selezionati, nell'ordine dell'elenco.
    pub fn selected_ids(&self) -> Vec<SharedString> {
        self.sel.keys().filter_map(|i| self.items.get(i)).map(|it| it.id.clone()).collect()
    }

    /// Seleziona per id (senza emettere l'evento: è l'app a chiederlo). Sotto `compact_below` non apre il dettaglio:
    /// l'elenco resta visibile finché l'utente non sceglie una voce (o l'app chiama [`MasterDetail::open_detail`]).
    pub fn select(&mut self, id: &str, cx: &mut Context<Self>) {
        self.sel = match self.items.iter().position(|it| it.id == id && !it.group && !it.folder) {
            Some(i) => Selection::only(i),
            None => Selection::default(),
        };
        // La scelta dell'app porta con sé il cursore: le frecce ripartono da lì, non da una cartella di prima.
        self.cursor = None;
        self.close_empty_detail();
        cx.notify();
    }

    /// Sotto `compact_below` mostra il dettaglio della voce attiva al posto dell'elenco (per un gesto dell'app, come un
    /// collegamento diretto); sopra la soglia non cambia nulla.
    pub fn open_detail(&mut self, cx: &mut Context<Self>) {
        self.detail_open = self.selected().is_some();
        cx.notify();
    }

    /// Senza voce attiva non resta un dettaglio «aperto» che il prossimo `select` farebbe ricomparire.
    fn close_empty_detail(&mut self) {
        self.detail_open &= self.sel.primary().is_some();
    }

    /// Indici mostrati e selezionabili (senza gruppi), nell'ordine a schermo.
    fn order(&self) -> Vec<usize> {
        self.rows.iter().map(|r| r.item).filter(|&i| !self.items[i].group && !self.items[i].folder).collect()
    }

    pub(super) fn pick(&mut self, item_ix: usize, ctrl: bool, shift: bool, cx: &mut Context<Self>) {
        if self.items[item_ix].group || self.items[item_ix].folder {
            return;
        }
        self.cursor = None;
        let (ctrl, shift) = (ctrl && self.multi, shift && self.multi);
        let before = self.sel.clone();
        self.sel.click(item_ix, &self.order(), ctrl, shift);
        if !ctrl && !shift {
            self.detail_open = true;
        }
        self.close_empty_detail();
        if let Some(it) = self.selected() {
            cx.emit(MasterDetailEvent::Selected(it.id.clone()));
        }
        if self.sel != before {
            cx.emit(MasterDetailSelection { ids: self.selected_ids(), active: self.selected().map(|it| it.id.clone()) });
        }
        cx.notify();
    }

    /// Attiva la voce `ix` (doppio clic, Invio): evento `Activated`, mai per cartelle e gruppi.
    pub(super) fn activate(&mut self, ix: usize, cx: &mut Context<Self>) {
        if let Some(it) = self.items.get(ix).filter(|it| !it.group && !it.folder) {
            cx.emit(MasterDetailEvent::Activated(it.id.clone()));
        }
    }

    /// Un passo delle frecce su/giù fra le righe visibili (cartelle comprese, gruppi esclusi): su una cartella si sposta
    /// solo il cursore, su una voce si seleziona.
    pub(super) fn step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let stops: Vec<usize> = self.rows.iter().map(|r| r.item).filter(|&i| !self.items[i].group).collect();
        let cur = self.cursor.or(self.sel.primary()).and_then(|s| stops.iter().position(|&i| i == s));
        let Some(&ix) = step_position(cur, delta, stops.len()).and_then(|p| stops.get(p)) else { return };
        if self.items[ix].folder {
            self.cursor = Some(ix);
            cx.notify();
        } else {
            self.pick(ix, false, false, cx);
        }
    }

    fn detail_view(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // In una colonna, una voce diversa da quella lasciata riparte dall'inizio.
        let shown = self.selected().map(|it| it.id.clone());
        if back && self.detail_for != shown {
            self.detail_scroll.set_offset(Point::default());
        }
        self.detail_for = shown;
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        // «Elenco» allineato al margine del contenuto: il suo riempimento orizzontale è del pulsante, non del testo.
        let back_pad = k.theme.shape.control_h * k.theme.controls.button_pad_x;
        let body = match self.selected() {
            Some(it) => (self.detail)(it, window, cx),
            None => EmptyState::new(Labels::get(cx).master_detail.select.clone()).icon(IconName::Inbox).into_any_element(),
        };
        ScrollArea::new(SharedString::from(format!("{}-detail", self.id)))
            .handle(&self.detail_scroll)
            .over(self.veil)
            .p(sp.s4)
            .gap(sp.s3)
            .when(back, |d| {
                d.child(
                    div().flex().ml(-back_pad).child(
                        Button::new("md-back", Labels::get(cx).master_detail.list.clone()).ghost().icon(IconName::ChevronLeft).on_click(cx.listener(|t, _, _, cx| { // componente: Button
                            t.detail_open = false;
                            cx.notify();
                        })),
                    ),
                )
            })
            .child(div().type_style(Kosmos::get(cx).theme.type_scale.body, None).child(body))
    }
}

/// Una colonna alla volta quando il contenitore (non la finestra) è più stretto della soglia.
fn is_compact(container: Pixels, below: Pixels) -> bool {
    container < below
}

impl MasterDetail {
    /// Disposizione scelta dalla larghezza del contenitore, nota dal layout (container query): nessun fotogramma di ritardo.
    fn arranged(&mut self, container: Pixels, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let compact = is_compact(container, Kosmos::get(cx).theme.shape.compact_below);
        self.keep_focus(!(compact && self.detail_open && self.selected().is_some()), window, cx);
        if !compact {
            if self.detail_hidden {
                return self.list(window, cx).into_any_element();
            }
            let mut split = Split::horizontal((self.id, 5000usize)).ratio(self.ratio).min(self.min.0, self.min.1);
            // Il rapporto trascinato resta qui: in una colonna lo `Split` non c'è e il suo stato si perde.
            let (this, f) = (cx.entity().downgrade(), self.on_ratio.clone());
            split = split.on_ratio_end(move |r, w, cx| {
                this.update(cx, |t, _| t.ratio = r).ok();
                if let Some(f) = &f {
                    f(r, w, cx);
                }
            });
            return split.first(self.list(window, cx)).second(self.detail_view(false, window, cx)).into_any_element();
        }
        if self.detail_open && self.selected().is_some() {
            self.detail_view(true, window, cx).into_any_element()
        } else {
            self.list(window, cx).into_any_element()
        }
    }
}

impl Render for MasterDetail {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        div().relative().size_full().min_h_0().child(container_query(move |size, window, cx| {
            this.update(cx, |t, cx| t.arranged(size.width, window, cx))
        }))
    }
}

#[cfg(test)]
#[path = "master_detail_tests.rs"]
mod tests;
