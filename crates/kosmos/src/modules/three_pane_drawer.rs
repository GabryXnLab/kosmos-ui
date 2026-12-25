//! Cassetti di `ThreePane` sotto `compact_below`: il pannello laterale diventa un foglio che scorre dal suo lato, con
//! scrim, Esc e clic fuori che lo chiudono, focus dentro finché è aperto e restituito a chi l'ha aperto. Ingresso e uscita
//! da `presence` (durate di `Motion`, immediata con il movimento ridotto). Sta dentro il contenitore del `ThreePane` (un
//! host assoluto), non nella finestra: un overlay di finestra verrebbe ritagliato da una pagina che scorre.

use gpui_kit::base::FocusTrapElement as _;
use gpui_kit::base::actions::Cancel;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::three_pane::PaneEdge;
use crate::overlays::presence;
use crate::{IconButton, IconName, Kosmos, Labels, TypeStyled};

pub(super) struct DrawerState {
    open: Option<PaneEdge>,
    /// Falso dalla chiusura: il cassetto resta montato finché dura l'uscita.
    present: bool,
    /// Distingue le aperture: un'uscita vecchia non anima la nuova.
    seq: u64,
    focus: FocusHandle,
    restore: Option<WeakFocusHandle>,
    /// L'apertura iniziale (`ThreePane::drawer_initially`) è già stata applicata.
    seeded: bool,
}

/// Ciò che il cassetto mostra: titolo, azioni e corpo del pannello laterale, e la sua larghezza da aperto.
pub(super) struct Content {
    pub edge: PaneEdge,
    pub title: SharedString,
    pub header: Vec<AnyElement>,
    pub body: AnyElement,
    pub width: Pixels,
}

/// Il contesto dei tasti a cui gpui-base lega Esc ad `Cancel`.
const KEY_CONTEXT: &str = "Sheet";

pub(super) type Drawer = Entity<DrawerState>;

pub(super) fn state(key: &ElementId, window: &mut Window, cx: &mut App) -> Drawer {
    window.use_keyed_state(ElementId::NamedChild(key.clone().into(), "drawer".into()), cx, |_, cx| DrawerState { open: None, present: false, seq: 0, focus: cx.focus_handle(), restore: None, seeded: false })
}

/// Fuori dal modo compatto, o tolto il suo pannello, un cassetto rimasto aperto si toglie: non riappare da solo. Se il
/// fuoco era dentro, a disegno finito torna a chi l'aveva aperto, se c'è ancora, o al primo controllo della finestra.
pub(super) fn reset(state: &Drawer, window: &mut Window, cx: &mut App) {
    if state.read(cx).open.is_none() {
        return;
    }
    let (focus, restore) = state.update(cx, |s, _| {
        (s.open, s.present) = (None, false);
        (s.focus.clone(), s.restore.take())
    });
    if !focus.contains_focused(window, cx) {
        return;
    }
    window.defer(cx, move |window, cx| match restore.and_then(|h| h.upgrade()).filter(|h| h.is_rendered(window)) {
        Some(h) => window.focus(&h, cx),
        None => {
            window.blur(cx);
            window.focus_next(cx);
        }
    });
}

/// Applica una sola volta l'apertura iniziale, senza spostare il focus.
pub(super) fn seed(state: &Drawer, edge: Option<PaneEdge>, cx: &mut App) {
    let Some(edge) = edge.filter(|_| !state.read(cx).seeded) else { return };
    state.update(cx, |s, _| (s.seeded, s.open, s.present, s.seq) = (true, Some(edge), true, s.seq + 1));
}

pub(super) fn open(state: &Drawer, edge: PaneEdge, window: &mut Window, cx: &mut App) {
    let focus = state.read(cx).focus.clone();
    let from = window.focused(cx).map(|h| h.downgrade());
    state.update(cx, |s, _| {
        s.open = Some(edge);
        s.present = true;
        s.seq += 1;
        s.restore = from;
    });
    window.focus(&focus, cx);
    window.refresh();
}

pub(super) fn close(state: &Drawer, window: &mut Window, cx: &mut App) {
    let restore = state.update(cx, |s, _| {
        if !s.present {
            return None;
        }
        s.present = false;
        s.restore.take()
    });
    if let Some(h) = restore.and_then(|h| h.upgrade()) {
        window.focus(&h, cx);
    }
    window.refresh();
}

/// Il cassetto aperto (o in uscita) per il lato dato; `None` se un altro lato è aperto o l'uscita è finita.
pub(super) fn layer(state: &Drawer, content: Content, container: Pixels, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let Content { edge, title, header, body, width } = content;
    let (open, present, seq, focus) = {
        let s = state.read(cx);
        (s.open, s.present, s.seq, s.focus.clone())
    };
    if open != Some(edge) {
        return None;
    }
    let Some(t) = presence::sample(format!("kosmos-drawer-{seq}"), present, window, cx) else {
        state.update(cx, |s, _| s.open = None);
        return None;
    };
    let k = *Kosmos::get(cx);
    let (p, s, sp) = (*k.palette(), k.theme.shape, k.theme.space);
    let width = width.min(container * 0.75);
    let left = edge == PaneEdge::Left;
    let off = -(width * (1. - t));
    let closer = state.clone();
    let on_close = std::rc::Rc::new(move |w: &mut Window, cx: &mut App| close(&closer, w, cx));
    let x = on_close.clone();
    let head = div()
        .flex()
        .items_center()
        .gap(sp.s2)
        .px(sp.s4)
        .py(sp.s3)
        .border_b_1()
        .border_color(p.line)
        .child(div().flex_1().min_w_0().type_style(k.theme.type_scale.title, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(title))
        .children(header)
        .child(IconButton::new("drawer-close", IconName::X, Labels::get(cx).common.close.clone()).on_click(move |_, w, cx| x(w, cx))); // componente: IconButton
    let content = div()
        .id("drawer-body")
        .flex_1()
        .min_h_0()
        .overflow_y_scrollbar()
        .px(sp.s3)
        .pt(sp.s3)
        .pb(sp.s4)
        .text_color(p.fg)
        .type_style(k.theme.type_scale.body, None)
        .child(crate::inspect::scroll_area(body, "drawer-body", crate::inspect::ScrollAxis::Y, crate::inspect::Extent::Unknown));
    let panel = div()
        .id("drawer-panel")
        .absolute()
        .top_0()
        .bottom_0()
        .w(width)
        .flex()
        .flex_col()
        .occlude()
        .bg(p.raised)
        .overflow_hidden()
        .border_color(p.line_strong)
        .shadow(p.shadow_side(left))
        .map(|d| if left { d.left(off).border_r_1().rounded_r(s.r_xl) } else { d.right(off).border_l_1().rounded_l(s.r_xl) })
        .child(head)
        .child(content);
    let scrim = div().absolute().inset_0().bg(p.scrim).opacity(t);
    let (on_scrim, on_esc) = (on_close.clone(), on_close);
    let host = div()
        .id("drawer-host")
        .absolute()
        .inset_0()
        .key_context(KEY_CONTEXT)
        .track_focus(&focus)
        .focus_trap("kosmos-drawer-trap", &focus)
        .on_action(move |_: &Cancel, w, cx| on_esc(w, cx))
        .child(scrim)
        .child(div().absolute().inset_0().on_any_mouse_down(move |e, w, cx| {
            cx.stop_propagation();
            if present && e.button == MouseButton::Left {
                on_scrim(w, cx);
            }
        }))
        .child(panel);
    Some(host.into_any_element())
}
