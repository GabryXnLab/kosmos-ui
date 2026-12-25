use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::{DragGhost, detach_to_window};
use crate::{Elevation, IconButton, IconName, Kosmos, Labels};

/// Tiene il pannello dentro la finestra (angolo in alto a sinistra, coordinate di finestra). Se il pannello è più
/// grande della finestra vince il bordo sinistro/alto: la barra del titolo resta raggiungibile.
pub fn clamp_position(pos: Point<Pixels>, panel_size: Size<Pixels>, window_size: Size<Pixels>) -> Point<Pixels> {
    let max_x = (window_size.width - panel_size.width).max(Pixels::ZERO);
    let max_y = (window_size.height - panel_size.height).max(Pixels::ZERO);
    point(pos.x.max(Pixels::ZERO).min(max_x), pos.y.max(Pixels::ZERO).min(max_y))
}

/// Posizione del pannello durante il trascinamento: parte da `start` (dov'era alla pressione) e segue lo
/// spostamento del mouse da `press`. Calcolata dalla pressione, non dall'avvio del drag: GPUI lo avvia solo dopo
/// 2 px di movimento e un mouse veloce ne ha già percorsi molti.
pub fn drag_position(start: Point<Pixels>, press: Point<Pixels>, mouse: Point<Pixels>) -> Point<Pixels> {
    start + (mouse - press)
}

type OnClose = Rc<dyn Fn(&mut Window, &mut App)>;

/// Chi sta trascinando: distingue i pannelli fra loro e dal trascinamento degli split.
#[derive(Clone, Copy, PartialEq)]
struct PanelDrag(EntityId);

/// Pannello flottante: titolo, trascinabile dalla barra, «stacca» in finestra propria, chiudi.
/// Si disegna sopra a tutto in coordinate di finestra; il chiamante lo tiene in un campo della sua vista
/// e lo rende con `.child(entity.clone())`.
pub struct FloatingPanel {
    title: SharedString,
    pos: Point<Pixels>,
    size: Size<Pixels>,
    press: Point<Pixels>,
    press_pos: Point<Pixels>,
    content: AnyView,
    open: bool,
    detached: bool,
    on_close: Option<OnClose>,
}

impl FloatingPanel {
    pub fn new(title: impl Into<SharedString>, content: impl Into<AnyView>, pos: Point<Pixels>, size: Size<Pixels>) -> Self {
        Self { title: title.into(), pos, size, press: point(Pixels::ZERO, Pixels::ZERO), press_pos: point(Pixels::ZERO, Pixels::ZERO), content: content.into(), open: true, detached: false, on_close: None }
    }

    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        self.open = open;
        cx.notify();
    }

    pub fn position(&self) -> Point<Pixels> {
        self.pos
    }

    fn detach(&mut self, cx: &mut Context<Self>) {
        let weak = cx.weak_entity();
        let back = move |cx: &mut App| {
            weak.update(cx, |p, cx| {
                p.detached = false;
                cx.notify();
            })
            .ok();
        };
        // Subito, non a finestra aperta: il contenuto non si disegna in due finestre insieme.
        self.detached = true;
        let opened = detach_to_window(self.content.clone(), self.title.clone(), self.size, back, cx);
        cx.spawn(async move |this, cx| {
            if let Err(e) = opened.await {
                eprintln!("[kosmos] pannello non staccato: {e}");
                this.update(cx, |p, cx| {
                    p.detached = false;
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
        cx.notify();
    }
}

impl Render for FloatingPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.open || self.detached {
            return div().into_any_element();
        }
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let pos = clamp_position(self.pos, self.size, window.viewport_size());
        self.pos = pos;
        let me = cx.entity_id();
        let title_h = s.control_h + sp.s1;
        let bar = div()
            .id("kfp-bar")
            .flex()
            .flex_none()
            .items_center()
            .h(title_h)
            .pl(sp.s3)
            .pr(sp.s1)
            .gap(sp.s1)
            .border_b_1()
            .border_color(p.line)
            .cursor_grab()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &MouseDownEvent, _, _| {
                    this.press = e.position;
                    this.press_pos = this.pos;
                }),
            )
            .on_drag(PanelDrag(me), |_, _, _, cx| cx.new(|_| DragGhost))
            .on_drag_move(cx.listener(move |this, e: &DragMoveEvent<PanelDrag>, window, cx| {
                if *e.drag(cx) != PanelDrag(me) {
                    return;
                }
                this.pos = clamp_position(drag_position(this.press_pos, this.press, e.event.position), this.size, window.viewport_size());
                cx.notify();
            }))
            .child(div().flex_1().min_w_0().truncate().type_style(k.theme.type_scale.small, None).font_weight(FontWeight::MEDIUM).child(crate::inspect::text(self.title.clone())))
            .child(IconButton::new("kfp-detach", IconName::ExternalLink, Labels::get(cx).panel.detach.clone()).on_click(cx.listener(|this, _, _, cx| this.detach(cx)))) // componente: IconButton
            .child(IconButton::new("kfp-close", IconName::X, Labels::get(cx).common.close.clone()).on_click(cx.listener(|this, _, window, cx| { // componente: IconButton
                this.open = false;
                if let Some(f) = this.on_close.clone() {
                    f(window, cx);
                }
                cx.notify();
            })));
        let panel = div()
            .id("kfp")
            .occlude()
            .flex()
            .flex_col()
            .w(self.size.width)
            .h(self.size.height)
            .overflow_hidden()
            .bg(p.float)
            .border_1()
            .border_color(p.line_strong)
            .rounded(s.r_win)
            .shadow(p.shadow(Elevation::Float, true))
            .text_color(p.fg)
            .child(bar)
            .child(div().flex_1().min_h_0().child(self.content.clone()))
            .with_animation("kfp-in", k.theme.motion.appear(), |d, t| d.opacity(t));
        deferred(anchored().position(pos).anchor(Anchor::TopLeft).child(panel)).with_priority(2).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{Pixels, Size, point, px, size};

    use super::{clamp_position, drag_position};

    const WIN: Size<Pixels> = size(px(800.), px(600.));
    const PANEL: Size<Pixels> = size(px(300.), px(200.));

    #[test]
    fn drag_follows_mouse_from_the_press_not_from_drag_start() {
        let (start, press) = (point(px(100.), px(50.)), point(px(120.), px(60.)));
        assert_eq!(drag_position(start, press, point(px(200.), px(60.))), point(px(180.), px(50.)));
        assert_eq!(drag_position(start, press, press), start);
    }

    #[test]
    fn inside_is_untouched() {
        assert_eq!(clamp_position(point(px(100.), px(50.)), PANEL, WIN), point(px(100.), px(50.)));
    }

    #[test]
    fn negative_goes_to_origin() {
        assert_eq!(clamp_position(point(px(-40.), px(-5.)), PANEL, WIN), point(px(0.), px(0.)));
    }

    #[test]
    fn overflow_right_bottom_sticks_to_edges() {
        assert_eq!(clamp_position(point(px(700.), px(590.)), PANEL, WIN), point(px(500.), px(400.)));
    }

    #[test]
    fn exact_fit_allowed() {
        assert_eq!(clamp_position(point(px(500.), px(400.)), PANEL, WIN), point(px(500.), px(400.)));
    }

    #[test]
    fn bigger_than_window_keeps_title_reachable() {
        assert_eq!(clamp_position(point(px(30.), px(30.)), size(px(900.), px(700.)), WIN), point(px(0.), px(0.)));
    }
}
