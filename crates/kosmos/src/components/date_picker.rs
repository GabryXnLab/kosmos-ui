use std::rc::Rc;

use gpui_kit::base::{Align, Placement};
use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::interact::Control;
use super::{IconButton, IconName, icon, mix};
use crate::inspect::Role;
use crate::{CalDate, Kosmos, Labels, Popover, PopoverClose, month_grid};

type OnChange = Rc<dyn Fn(CalDate, &mut Window, &mut App)>;
type OnToggle = Rc<dyn Fn(&mut Window, &mut App)>;

/// «AAAA-MM-GG»: formato neutro e ordinabile, lo stesso in ogni lingua.
pub(crate) fn iso(d: CalDate) -> String {
    format!("{:04}-{:02}-{:02}", d.y, d.m, d.d)
}

/// Data verso cui porta un tasto dalla data corrente del cursore, `None` per un tasto estraneo.
pub(crate) fn key_target(key: &str, at: CalDate) -> Option<CalDate> {
    match key {
        "left" => Some(at.add_days(-1)),
        "right" => Some(at.add_days(1)),
        "up" => Some(at.add_days(-7)),
        "down" => Some(at.add_days(7)),
        "pageup" => Some(at.add_months(-1)),
        "pagedown" => Some(at.add_months(1)),
        _ => None,
    }
}

/// Scelta di una data: campo che mostra «AAAA-MM-GG» e apre un mese. Invio sul campo apre; nel mese le frecce muovono
/// di giorno (↑/↓ di settimana), PagSu/PagGiù di mese, Invio sceglie e chiude; Esc chiude e il fuoco torna al campo.
/// Lo stato lo possiede la vista: `value` a ogni render, `on_change` una volta per data scelta (mai la già scelta).
#[derive(IntoElement)]
pub struct DatePicker {
    id: SharedString,
    value: Option<CalDate>,
    today: Option<CalDate>,
    placeholder: Option<SharedString>,
    disabled: bool,
    open: bool,
    on_change: Option<OnChange>,
}

impl DatePicker {
    pub fn new(id: impl Into<SharedString>, value: Option<CalDate>) -> Self {
        Self { id: id.into(), value, today: None, placeholder: None, disabled: false, open: false, on_change: None }
    }

    /// Oggi: marcato nel mese e mese mostrato quando non c'è una data scelta (le app passano la data del loro orologio).
    pub fn today(mut self, d: CalDate) -> Self {
        self.today = Some(d);
        self
    }

    /// Come `today` con l'orologio di sistema (`CalDate::today()`, UTC): per le app senza un loro orologio.
    pub fn today_now(self) -> Self {
        self.today(CalDate::today())
    }

    /// Testo senza data (default: «Scegli una data»).
    pub fn placeholder(mut self, p: impl Into<SharedString>) -> Self {
        self.placeholder = Some(p.into());
        self
    }

    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }

    /// Parte con il mese aperto (collaudi e catture).
    pub fn open_initially(mut self, o: bool) -> Self {
        self.open = o;
        self
    }

    pub fn on_change(mut self, f: impl Fn(CalDate, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for DatePicker {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let (value, today, disabled) = (self.value, self.today, self.disabled);
        let pop_id = ElementId::from(self.id.clone());
        let text = value.map(|d| SharedString::from(iso(d)));
        let shown = text.is_some();
        let label = text.unwrap_or_else(|| self.placeholder.unwrap_or_else(|| Labels::get(cx).input.choose_date.clone()));
        let field = ElementId::NamedChild(pop_id.clone().into(), "campo".into());
        let (id, on_change, pid) = (self.id.clone(), self.on_change.clone(), pop_id.clone());
        Popover::new(pop_id)
            .placement(Placement::Bottom)
            .align(Align::Start)
            .open_initially(self.open)
            // Apre e chiude con la funzione del popover: il suo stato, cercato da qui per id, sarebbe un altro.
            .trigger_with(move |_, toggle| Field { id: field, label, shown, disabled, toggle }.into_any_element())
            .content_closable(move |close, w, cx| month_view(&id, &pid, value, today, on_change.clone(), close.clone(), w, cx))
    }
}

/// Il campo con la data, innesco del popover.
#[derive(IntoElement)]
struct Field {
    id: ElementId,
    label: SharedString,
    /// `label` è una data, non il segnaposto.
    shown: bool,
    disabled: bool,
    toggle: OnToggle,
}

impl RenderOnce for Field {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp, c) = (*k.palette(), k.theme.shape, k.theme.space, k.theme.controls);
        let Self { id, label, shown, disabled, toggle } = self;
        Control::new(id, label.clone(), Role::Combobox)
            .disabled(disabled)
            .activate(Some(Box::new(move |e, w, cx| {
                // Il clic lo gestisce il `Popover` sull'innesco: qui solo Invio e Spazio, altrimenti si aprirebbe e chiuderebbe.
                if matches!(e, ClickEvent::Keyboard(_)) {
                    toggle(w, cx);
                }
            })))
            .build(c.field_radius.px(&s), window, cx, move |lv, d| {
                let off = |col: Hsla| if lv.disabled { p.disabled_of(col, p.surface) } else { col };
                d.flex()
                    .items_center()
                    .gap(sp.s2)
                    .w(s.control_h * 5.)
                    .h(s.control_h)
                    .px(sp.s3)
                    .rounded(c.field_radius.px(&s))
                    .bg(off(mix(c.inset_bg.color(&p), p.hover, lv.hover)))
                    .border_1()
                    .border_color(off(if lv.focus { p.accent } else { p.line_strong }))
                    .type_style(k.theme.type_scale.body, None)
                    .text_color(off(if shown { p.fg } else { p.fg3 }))
                    .child(icon(IconName::Calendar).size(s.icon).color(off(p.fg3)))
                    .child(div().flex_1().child(label))
            })
    }
}

/// Mese mostrato e giorno col cursore (quello che ha il fuoco), per un popover aperto.
#[derive(Clone, Copy)]
struct View {
    month: CalDate,
    cursor: CalDate,
    /// Il cursore chiede il fuoco al prossimo disegno (apertura e movimenti da tastiera).
    focus: bool,
    /// Il popover era aperto all'ultimo disegno: riaperto durante l'uscita, il mese riparte dalla data scelta.
    open: bool,
}

impl View {
    fn at(d: CalDate) -> Self {
        Self { month: d.month_start(), cursor: d, focus: true, open: true }
    }
}

#[allow(clippy::too_many_arguments)]
fn month_view(id: &SharedString, pid: &ElementId, value: Option<CalDate>, today: Option<CalDate>, on_change: Option<OnChange>, close: PopoverClose, window: &mut Window, cx: &mut App) -> AnyElement {
    let k = *Kosmos::get(cx);
    let (p, s, sp) = (*k.palette(), k.theme.shape, k.theme.space);
    let (labels, l) = (Labels::get(cx).calendar.clone(), Labels::get(cx).input.clone());
    let start = value.or(today).unwrap_or(CalDate::new(1970, 1, 1));
    let view = window.use_keyed_state(ElementId::NamedChild(pid.clone().into(), "mese".into()), cx, move |_, _| View::at(start));
    let open = close.is_open(cx);
    let v = view.update(cx, |x, _| {
        if open && !x.open {
            *x = View::at(start);
        }
        x.open = open;
        let v = *x;
        x.focus = false;
        v
    });
    let side = s.control_h_sm;
    let nav = |slot: &'static str, name: IconName, label: SharedString, by: i32| {
        let view = view.clone();
        IconButton::new(ElementId::NamedChild(ElementId::from(id.clone()).into(), slot.into()), name, label).side(Some(side)).on_click(move |_, w, cx| { // componente: IconButton
            view.update(cx, |x, _| {
                x.month = x.month.add_months(by);
                x.cursor = x.month;
            });
            w.refresh();
        })
    };
    let cells = month_grid(v.month).into_iter().map(|day| {
        let (inside, on, now) = (day.m == v.month.m, Some(day) == value, Some(day) == today);
        let go: Option<super::OnClick> = on_change.clone().map(|f| -> super::OnClick {
            let close = close.clone();
            Box::new(move |_, w, cx| {
                if !on {
                    f(day, w, cx);
                }
                close.close(w, cx);
            })
        });
        Control::new(ElementId::NamedInteger(id.clone(), day.to_days() as u64), SharedString::from(format!("{} {} {}", day.d, labels.months[day.m as usize - 1], day.y)), Role::Button)
            .selected(on)
            .take_focus(v.focus && day == v.cursor)
            .activate(go)
            .build(s.r_xs, window, cx, move |lv, d| {
                let bg = if on { p.primary } else { mix(gpui_kit::transparent_black(), p.hover, lv.hover) };
                let fg = if on { p.on_primary } else if now { p.accent } else if inside { p.fg } else { p.fg3 };
                d.flex()
                    .items_center()
                    .justify_center()
                    .size(side)
                    .rounded(s.r_xs)
                    .bg(bg)
                    .type_style(k.theme.type_scale.small, None)
                    .text_color(fg)
                    .when(on || now, |d| d.font_weight(FontWeight::SEMIBOLD))
                    .child(day.d.to_string())
            })
            .into_any_element()
    });
    let mut cells = cells.collect::<Vec<_>>().into_iter();
    let rows = (0..6).map(|_| div().flex().gap(sp.s0_5).children(cells.by_ref().take(7)).into_any_element()).collect::<Vec<_>>();
    let keys = {
        let view = view.clone();
        move |e: &KeyDownEvent, w: &mut Window, cx: &mut App| {
            let cur = view.read(cx).cursor;
            if let Some(to) = key_target(e.keystroke.key.as_str(), cur) {
                view.update(cx, |x, _| {
                    x.cursor = to;
                    x.month = to.month_start();
                    x.focus = true;
                });
                w.refresh();
                cx.stop_propagation();
            }
        }
    };
    div()
        .flex()
        .flex_col()
        .gap(sp.s2)
        .p(sp.s2)
        .on_key_down(keys)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(nav("mese-prima", IconName::ChevronLeft, l.previous_month.clone(), -1))
                .child(div().type_style(k.theme.type_scale.body, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(format!("{} {}", labels.months[v.month.m as usize - 1], v.month.y)))
                .child(nav("mese-dopo", IconName::ChevronRight, l.next_month.clone(), 1)),
        )
        .child(div().flex().gap(sp.s0_5).children(labels.weekday_initials.iter().map(|w| div().flex().justify_center().w(side).type_style(k.theme.type_scale.small, None).text_color(p.fg3).child(w.clone()))))
        .child(div().flex().flex_col().gap(sp.s0_5).children(rows))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{iso, key_target};
    use crate::CalDate;

    #[test]
    fn iso_pads_and_keys_move_by_day_week_and_month() {
        let d = CalDate::new(2026, 11, 24);
        assert_eq!(iso(CalDate::new(2026, 3, 5)), "2026-03-05");
        assert_eq!(key_target("right", d), Some(CalDate::new(2026, 11, 25)));
        assert_eq!(key_target("up", d), Some(CalDate::new(2026, 11, 17)));
        assert_eq!(key_target("down", d), Some(CalDate::new(2026, 12, 1)));
        assert_eq!(key_target("pagedown", d), Some(CalDate::new(2026, 12, 24)));
        assert_eq!(key_target("x", d), None);
    }
}
