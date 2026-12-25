//! Sheet laterale: livello di `OverlayRoot` sopra il primitivo `Sheet` di gpui-base (focus, Esc, scrim), con ingresso e
//! uscita da `presence` (durate di `Motion`, immediata con il movimento ridotto) e intestazione fissa dai token.
use std::rc::Rc;

use gpui_kit::base::Sheet as BaseSheet;
use gpui_kit::component::{Side, scroll::ScrollableElement as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::host::{OverlayRoot, with_host};
use super::presence;
use crate::inspect::{Inspect, Probe, Role};
use crate::{Elevation, IconButton, IconName, Kosmos, Labels, TypeStyled, safe_insets};

type Build = Rc<dyn Fn(&mut Window, &mut App) -> Sheet>;

/// Contenuto di uno sheet laterale: titolo fisso e corpo scorrevole.
pub struct Sheet {
    title: SharedString,
    body: Option<AnyElement>,
    width: Option<Pixels>,
}

impl Sheet {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { title: title.into(), body: None, width: None }
    }

    pub fn body(mut self, el: impl IntoElement) -> Self {
        self.body = Some(el.into_any_element());
        self
    }

    /// Larghezza; senza, 14 volte l'altezza dei controlli. Mai oltre 3/4 della finestra.
    pub fn width(mut self, w: Pixels) -> Self {
        self.width = Some(w);
        self
    }
}

pub(super) struct SheetState {
    side: Side,
    build: Build,
    focus: FocusHandle,
    restore_focus: Option<WeakFocusHandle>,
    /// Numero progressivo dell'apertura: distingue le animazioni e fa ignorare i timer di uscita superati.
    seq: u64,
    closing: bool,
}

/// Larghezza dello sheet: quella chiesta (o 14 controlli) limitata a 3/4 della finestra.
pub(crate) fn sheet_width(requested: Option<Pixels>, control_h: Pixels, viewport_w: Pixels) -> Pixels {
    requested.unwrap_or(control_h * 14.).min(viewport_w * 0.75)
}

/// Apre lo sheet da un lato (serve `overlays::root`); Esc, clic sullo scrim o la X lo chiudono. `build` si richiama a
/// ogni disegno. Uno solo alla volta: se ce n'è già uno aperto la chiamata è ignorata.
pub fn open_sheet(window: &mut Window, cx: &mut App, side: Side, build: impl Fn(&mut Window, &mut App) -> Sheet + 'static) {
    with_host(window, cx, |host, window, cx| {
        if host.sheet.as_ref().is_some_and(|s| !s.closing) {
            return;
        }
        host.sheet_seq += 1;
        let focus = cx.focus_handle();
        let restore_focus = window.focused(cx).map(|h| h.downgrade());
        window.focus(&focus, cx);
        host.sheet = Some(SheetState { side, build: Rc::new(build), focus, restore_focus, seq: host.sheet_seq, closing: false });
        cx.notify();
    });
}

pub fn close_sheet(window: &mut Window, cx: &mut App) {
    with_host(window, cx, |host, window, cx| host.close_sheet(window, cx));
}

impl OverlayRoot {
    fn close_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let reduce = cx.reduce_motion();
        let Some(s) = self.sheet.as_mut().filter(|s| !s.closing) else { return };
        match s.restore_focus.take().and_then(|h| h.upgrade()) {
            Some(h) => window.focus(&h, cx),
            None => window.focus(&self.focus, cx),
        }
        if reduce {
            self.sheet = None;
        } else {
            s.closing = true;
            let (seq, exit) = (s.seq, presence::exit_duration(cx));
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(exit).await;
                this.update(cx, |this, cx| {
                    if this.sheet.as_ref().is_some_and(|s| s.seq == seq) {
                        this.sheet = None;
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        }
        cx.notify();
    }

    pub(super) fn sheet_layer(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let st = self.sheet.as_ref()?;
        let t = presence::sample(format!("kosmos-sheet-{}", st.seq), !st.closing, window, cx)?;
        let k = *Kosmos::get(cx);
        let (p, s, sp) = (*k.palette(), k.theme.shape, k.theme.space);
        let d = (st.build)(window, cx);
        let safe = safe_insets(window, cx);
        let width = sheet_width(d.width, s.control_h, window.viewport_size().width - safe.left - safe.right);
        let left = st.side.is_left();
        // Il fondo dello sheet arriva al bordo: il margine di quel lato si aggiunge alla larghezza utile.
        let panel_w = width + if left { safe.left } else { safe.right };
        let off = -(panel_w * (1. - t));
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(sp.s2)
            .px(sp.s4)
            .py(sp.s3)
            .border_b_1()
            .border_color(p.line)
            .child({ let t = d.title.clone(); div().min_w_0().type_style(k.theme.type_scale.title, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).probe(|| Probe::new(Role::Heading).text(t).level(2)).child(d.title) })
            .child(IconButton::new("sheet-close", IconName::X, Labels::get(cx).common.close.clone()).on_click(|_, w, cx| close_sheet(w, cx))); // componente: IconButton
        let body = div()
            .id("sheet-body")
            .flex_1()
            .min_h_0()
            .overflow_y_scrollbar()
            .px(sp.s4)
            .pt(sp.s3)
            .pb(sp.s4)
            .text_color(p.fg)
            .type_style(k.theme.type_scale.body, None)
            .children(d.body);
        let panel = div()
            .id("sheet-panel")
            .absolute()
            .top_0()
            .bottom_0()
            .w(panel_w)
            .pt(safe.top)
            .pb(safe.bottom)
            .flex()
            .flex_col()
            .occlude()
            .bg(p.surface)
            .border_color(p.line_strong)
            .shadow(p.shadow(Elevation::Modal, s.card_shadow))
            .map(|d| if left { d.left(off).pl(safe.left).border_r_1() } else { d.right(off).pr(safe.right).border_l_1() })
            .child(header)
            .child(crate::inspect::scroll_area(body, "sheet-body", crate::inspect::ScrollAxis::Y, crate::inspect::Extent::Unknown));
        let scrim = div().absolute().inset_0().bg(p.scrim).opacity(t);
        let sheet = BaseSheet::new(cx)
            .focus_handle(st.focus.clone())
            .overlay(scrim)
            .overlay_closable(!st.closing)
            .request_close(close_sheet)
            .surface(panel);
        Some(sheet.into_any_element())
    }
}
