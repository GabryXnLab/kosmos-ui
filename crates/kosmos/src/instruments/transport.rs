//! Barra di riproduzione stile MATLAB: riproduci/pausa, passo, azzera, cursore di posizione, tempo e velocità.
//! Senza stato proprio: chi la usa tiene tempo e `playing` e li ridà a ogni render.

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use crate::{ControlledSlider, IconButton, IconName, Kosmos, Labels, Segmented};

/// Velocità offerte dai segmenti.
pub const SPEEDS: [f32; 4] = [0.25, 0.5, 1., 2.];
const SEEK_STEPS: f32 = 1000.;
/// Larghezza minima della barra di scorrimento del trasporto.
const SEEK_MIN_W: Pixels = px(80.);

/// «t = 1,25 s»: due decimali nel separatore di `Labels.decimal` e il simbolo di `TransportLabels::time_symbol`;
/// tempo non finito = «—»; l'unità è omessa se vuota.
pub fn format_time(t: f64, unit: &str, l: &Labels) -> String {
    let sym = &l.transport.time_symbol;
    if !t.is_finite() {
        return format!("{sym} = —");
    }
    let mut s = l.decimal(format!("{t:.2}"));
    if s.starts_with('-') && !s.bytes().any(|b| matches!(b, b'1'..=b'9')) {
        s.remove(0);
    }
    if unit.is_empty() { format!("{sym} = {s}") } else { format!("{sym} = {s} {unit}") }
}

/// Posizione del cursore (0..=1) per un tempo; durata nulla o non finita = 0.
pub fn time_fraction(t: f64, duration: f64) -> f32 {
    if !(duration.is_finite() && duration > 0.) || !t.is_finite() {
        return 0.;
    }
    (t / duration).clamp(0., 1.) as f32
}

/// Tempo per una posizione del cursore, con clamp a `0..=duration`.
pub fn fraction_time(fraction: f32, duration: f64) -> f64 {
    if !(duration.is_finite() && duration > 0.) {
        return 0.;
    }
    f64::from(fraction).clamp(0., 1.) * duration
}

/// Indice del segmento attivo fra le velocità offerte: la più vicina (in scala logaritmica) a quella data; velocità
/// non valida = la prima ≥ 1 (o l'ultima).
pub fn speed_index(speed: f32, speeds: &[f32]) -> usize {
    if !(speed.is_finite() && speed > 0.) {
        return speeds.iter().position(|&s| s >= 1.).unwrap_or(speeds.len().saturating_sub(1));
    }
    let l = speed.ln();
    (0..speeds.len()).min_by(|&a, &b| (speeds[a].ln() - l).abs().total_cmp(&(speeds[b].ln() - l).abs())).unwrap_or(0)
}

/// «0,25×», «1×»: la velocità col separatore decimale corrente.
pub fn speed_label(speed: f32, l: &Labels) -> String {
    format!("{}×", l.decimal(speed.to_string()))
}

type OnClick = Rc<dyn Fn(&mut Window, &mut App)>;
type OnStep = Rc<dyn Fn(i8, &mut Window, &mut App)>;
type OnSeek = Rc<dyn Fn(f64, &mut Window, &mut App)>;
type OnSpeed = Rc<dyn Fn(f32, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Transport {
    id: ElementId,
    playing: bool,
    time: f64,
    duration: Option<f64>,
    unit: SharedString,
    speed: Option<f32>,
    speeds: Vec<f32>,
    on_toggle: Option<OnClick>,
    on_step: Option<OnStep>,
    on_reset: Option<OnClick>,
    on_seek: Option<OnSeek>,
    on_speed: Option<OnSpeed>,
}

impl Transport {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            playing: false,
            time: 0.,
            duration: None,
            unit: SharedString::default(),
            speed: None,
            speeds: SPEEDS.to_vec(),
            on_toggle: None,
            on_step: None,
            on_reset: None,
            on_seek: None,
            on_speed: None,
        }
    }

    /// In riproduzione: il pulsante mostra «Pausa», altrimenti «Riproduci».
    pub fn playing(mut self, playing: bool) -> Self {
        self.playing = playing;
        self
    }

    pub fn time(mut self, t: f64) -> Self {
        self.time = t;
        self
    }

    /// Con una durata compare il cursore di posizione trascinabile; senza, solo il tempo.
    pub fn duration(mut self, d: Option<f64>) -> Self {
        self.duration = d;
        self
    }

    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = unit.into();
        self
    }

    /// Con `Some` compaiono i segmenti di velocità (di default 0,25× 0,5× 1× 2×) con quello più vicino attivo.
    pub fn speed(mut self, speed: Option<f32>) -> Self {
        self.speed = speed;
        self
    }

    /// Velocità offerte dai segmenti (default [`SPEEDS`]); positive, in ordine crescente.
    pub fn speeds(mut self, speeds: &[f32]) -> Self {
        self.speeds = speeds.to_vec();
        self
    }

    pub fn on_toggle(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(f));
        self
    }

    /// Passo indietro (−1) o avanti (+1); i due pulsanti compaiono solo se impostato.
    pub fn on_step(mut self, f: impl Fn(i8, &mut Window, &mut App) + 'static) -> Self {
        self.on_step = Some(Rc::new(f));
        self
    }

    pub fn on_reset(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_reset = Some(Rc::new(f));
        self
    }

    /// Trascinamento del cursore, con il tempo già limitato a `0..=durata`.
    pub fn on_seek(mut self, f: impl Fn(f64, &mut Window, &mut App) + 'static) -> Self {
        self.on_seek = Some(Rc::new(f));
        self
    }

    pub fn on_speed(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_speed = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Transport {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let labels = Labels::get(cx).clone();
        let tl = &labels.transport;
        let p = *k.palette();
        let id = self.id;
        let child_id = |name: &'static str| ElementId::from((id.clone(), name));

        let (play_icon, play_tip) = if self.playing { (IconName::Pause, tl.pause.clone()) } else { (IconName::Play, tl.play.clone()) };
        let button = |name: &'static str, icon: IconName, tip: SharedString, f: Option<OnClick>| {
            IconButton::new(child_id(name), icon, tip).on_click(move |_, w, cx| { // componente: IconButton
                if let Some(f) = &f {
                    f(w, cx);
                }
            })
        };
        let step = |dir: i8, name: &'static str, icon: IconName, tip: SharedString| {
            let f = self.on_step.clone();
            IconButton::new(child_id(name), icon, tip).on_click(move |_, w, cx| { // componente: IconButton
                if let Some(f) = &f {
                    f(dir, w, cx);
                }
            })
        };

        let seek = self.duration.filter(|d| d.is_finite() && *d > 0.).map(|d| {
            let on_seek = self.on_seek.clone();
            ControlledSlider::new(child_id("seek"), time_fraction(self.time, d))
                .range(0., 1.)
                .step(1. / SEEK_STEPS)
                .on_change(move |v, w, cx| {
                    if let Some(f) = &on_seek {
                        f(fraction_time(v, d), w, cx);
                    }
                })
        });

        let speed = self.speed.map(|v| {
            let on_speed = self.on_speed.clone();
            let speeds = self.speeds.clone();
            let names: Vec<String> = speeds.iter().map(|&s| speed_label(s, &labels)).collect();
            Segmented::new(format!("{}-speed", id), names, speed_index(v, &speeds)).on_select(move |ix, w, cx| {
                if let (Some(f), Some(v)) = (&on_speed, speeds.get(ix)) {
                    f(*v, w, cx);
                }
            })
        });

        div()
            .flex()
            .items_center()
            .gap(sp.s2)
            .w_full()
            .when(self.on_reset.is_some(), |d| d.child(button("reset", IconName::RotateCcw, tl.reset.clone(), self.on_reset.clone())))
            .when(self.on_step.is_some(), |d| d.child(step(-1, "back", IconName::StepBack, tl.step_back.clone())))
            .child(button("toggle", play_icon, play_tip, self.on_toggle.clone()))
            .when(self.on_step.is_some(), |d| d.child(step(1, "forward", IconName::StepForward, tl.step_forward.clone())))
            .when_some(seek, |d, slider| d.child(div().flex_1().min_w(SEEK_MIN_W).child(slider)))
            .child(
                div()
                    .flex_none()
                    .when(self.duration.is_none(), |d| d.flex_1())
                    .font_family(k.theme.fonts.mono)
                    .type_style(k.theme.type_scale.small, None)
                    .text_color(p.fg2)
                    .child(format_time(self.time, &self.unit, &labels)),
            )
            .when_some(speed, |d, seg| d.child(seg))
    }
}

#[cfg(test)]
mod tests {
    use super::{SPEEDS, fraction_time, format_time, speed_index, speed_label, time_fraction};
    use crate::Labels;

    #[test]
    fn time_uses_comma_two_decimals_and_unit() {
        let it = Labels::italian();
        assert_eq!(format_time(1.25, "s", &it), "t = 1,25 s");
        assert_eq!(format_time(0., "s", &it), "t = 0,00 s");
        assert_eq!(format_time(3., "", &it), "t = 3,00");
        assert_eq!(format_time(-0.001, "s", &it), "t = 0,00 s");
        assert_eq!(format_time(-1.5, "s", &it), "t = -1,50 s");
        assert_eq!(format_time(f64::NAN, "s", &it), "t = —");
    }

    #[test]
    fn time_and_speeds_follow_the_decimal_separator() {
        let en = Labels::english();
        assert_eq!(format_time(1.25, "s", &en), "t = 1.25 s");
        assert_eq!(SPEEDS.map(|s| speed_label(s, &Labels::italian())), ["0,25×", "0,5×", "1×", "2×"]);
        assert_eq!(SPEEDS.map(|s| speed_label(s, &en)), ["0.25×", "0.5×", "1×", "2×"]);
    }

    #[test]
    fn fraction_and_time_clamp() {
        assert_eq!(time_fraction(5., 10.), 0.5);
        assert_eq!(time_fraction(-1., 10.), 0.);
        assert_eq!(time_fraction(11., 10.), 1.);
        assert_eq!(time_fraction(1., 0.), 0.);
        assert_eq!(time_fraction(1., f64::NAN), 0.);
        assert_eq!(fraction_time(0.5, 10.), 5.);
        assert_eq!(fraction_time(1.5, 10.), 10.);
        assert_eq!(fraction_time(-0.5, 10.), 0.);
        assert_eq!(fraction_time(0.5, -3.), 0.);
    }

    #[test]
    fn speed_picks_nearest_offered() {
        assert_eq!(speed_index(0.25, &SPEEDS), 0);
        assert_eq!(speed_index(0.5, &SPEEDS), 1);
        assert_eq!(speed_index(1., &SPEEDS), 2);
        assert_eq!(speed_index(2., &SPEEDS), 3);
        assert_eq!(speed_index(4., &SPEEDS), 3);
        assert_eq!(speed_index(0.1, &SPEEDS), 0);
        assert_eq!(speed_index(0., &SPEEDS), 2);
        assert_eq!(speed_index(f32::NAN, &SPEEDS), 2);
    }

    #[test]
    fn custom_speeds_pick_the_nearest() {
        let s = [1., 10., 100.];
        assert_eq!((speed_index(8., &s), speed_index(70., &s), speed_index(f32::NAN, &s)), (1, 2, 0));
    }
}
