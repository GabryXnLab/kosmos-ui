//! Macchina a stati del puntatore sulla griglia della settimana: dati puri, il disegno e il mouse stanno in `week`.

use gpui_kit::SharedString;

use super::date::{CalDate, CalRange};
use super::geom::{create_range, move_range, resize_range, snap_round};
use super::types::CalendarEvent;

#[derive(Clone, Debug, PartialEq)]
pub enum Drag {
    /// Gesto sul vuoto di un giorno: `a` dove è partito, `b` dove è ora (minuti grezzi).
    Create { date: CalDate, a: f32, b: f32 },
    /// Evento preso in `(day0, min0)`; `day`/`min` sono la posizione attuale.
    Move { id: SharedString, orig: CalRange, day0: CalDate, min0: f32, day: CalDate, min: f32 },
    Resize { id: SharedString, orig: CalRange, end: f32 },
}

/// Parametri di aggancio, uguali per tutto il gesto.
#[derive(Clone, Copy, Debug)]
pub struct Snap {
    pub step: i32,
    pub default_len: i32,
}

impl Drag {
    /// Il puntatore è arrivato su `(day, minute)`.
    pub fn update(&mut self, to_day: CalDate, to_min: f32) {
        match self {
            Drag::Create { b, .. } => *b = to_min,
            Drag::Move { day, min, .. } => (*day, *min) = (to_day, to_min),
            Drag::Resize { end, .. } => *end = to_min,
        }
    }

    pub fn id(&self) -> Option<&SharedString> {
        match self {
            Drag::Move { id, .. } | Drag::Resize { id, .. } => Some(id),
            Drag::Create { .. } => None,
        }
    }

    /// L'intervallo che il gesto produrrebbe adesso (anteprima mentre si trascina).
    pub fn preview(&self, s: Snap) -> CalRange {
        match self {
            Drag::Create { date, a, b } => create_range(*date, *a as i32, *b as i32, s.step, s.default_len),
            Drag::Move { orig, day0, min0, day, min, .. } => {
                let days = day.to_days() - day0.to_days();
                move_range(*orig, days, i64::from(snap_round((min - min0) as i32, s.step)))
            }
            // Maniglia presa e non mossa: la fine resta com'è, anche fuori passo o oltre mezzanotte.
            Drag::Resize { orig, end, .. } if *end == orig.end.minute as f32 => *orig,
            Drag::Resize { orig, end, .. } => resize_range(*orig, *end as i32, s.step),
        }
    }

    /// Un gesto di creazione che si è mosso almeno di un passo: solo allora ha un'anteprima e produce `Create`.
    pub fn is_real_create(&self, s: Snap) -> bool {
        matches!(self, Drag::Create { a, b, .. } if (b - a).abs() >= s.step as f32)
    }

    /// Rilascio: la notifica per l'app. Un trascinamento che non cambia nulla è un semplice clic (`Select`);
    /// un clic sul vuoto non crea nulla.
    pub fn finish(self, s: Snap) -> Option<CalendarEvent> {
        let range = self.preview(s);
        match self {
            Drag::Create { .. } => self.is_real_create(s).then_some(CalendarEvent::Create(range)),
            Drag::Move { id, orig, .. } => Some(if range == orig { CalendarEvent::Select(id) } else { CalendarEvent::Move { id, range } }),
            Drag::Resize { id, orig, .. } => (range != orig).then_some(CalendarEvent::Resize { id, range }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::date::CalMoment;
    use super::*;

    const S: Snap = Snap { step: 15, default_len: 60 };
    const D: CalDate = CalDate::new(2026, 11, 12);

    #[test]
    fn trascinare_un_evento_su_un_altro_giorno_emette_move_agganciato() {
        let orig = CalRange::on_day(D, 600, 660);
        let mut d = Drag::Move { id: "a".into(), orig, day0: D, min0: 620., day: D, min: 620. };
        d.update(D.add_days(2), 620. + 52.); // 52 min → agganciato a 45
        assert_eq!(d.preview(S), CalRange::on_day(D.add_days(2), 645, 705));
        assert_eq!(d.finish(S), Some(CalendarEvent::Move { id: "a".into(), range: CalRange::on_day(D.add_days(2), 645, 705) }));
    }

    #[test]
    fn un_clic_su_un_evento_seleziona() {
        let orig = CalRange::on_day(D, 600, 660);
        let mut d = Drag::Move { id: "a".into(), orig, day0: D, min0: 620., day: D, min: 620. };
        d.update(D, 626.); // sotto metà passo
        assert_eq!(d.finish(S), Some(CalendarEvent::Select("a".into())));
    }

    #[test]
    fn maniglia_ridimensiona_e_creazione_sul_vuoto() {
        let orig = CalRange::on_day(D, 600, 660);
        let mut r = Drag::Resize { id: "a".into(), orig, end: 660. };
        r.update(D, 733.);
        assert_eq!(r.finish(S), Some(CalendarEvent::Resize { id: "a".into(), range: CalRange::on_day(D, 600, 735) }));
        assert_eq!(Drag::Resize { id: "a".into(), orig, end: 662. }.finish(S), None);
        let mut c = Drag::Create { date: D, a: 541., b: 541. };
        assert_eq!(c.clone().finish(S), None, "un clic sul vuoto non crea");
        c.update(D, 550.);
        assert_eq!(c.clone().finish(S), None, "sotto un passo resta un clic");
        c.update(D, 640.);
        assert_eq!(c.finish(S), Some(CalendarEvent::Create(CalRange::on_day(D, 540, 645))));
    }

    #[test]
    fn un_clic_sulla_maniglia_non_cambia_una_fine_fuori_passo() {
        // Fine alle 10:50 con passo 15: la presa sulla maniglia parte da lì e il puntatore non si muove.
        let orig = CalRange::on_day(D, 600, 650);
        let r = Drag::Resize { id: "a".into(), orig, end: 650. };
        assert_eq!(r.finish(S), None);
        // Un evento oltre la mezzanotte non si accorcia da solo.
        let orig = CalRange::new(CalMoment::new(D, 1380), CalMoment::new(D.add_days(1), 60));
        assert_eq!(Drag::Resize { id: "a".into(), orig, end: 60. }.finish(S), None);
    }
}
