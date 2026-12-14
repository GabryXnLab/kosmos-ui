//! Logica pura della timeline: voce «prossima», giorni visibili, ordine delle voci in un giorno.

use gpui_kit::SharedString;

use super::{TimelineDay, TimelineItem};

/// La voce «prossima»: nel primo giorno marcato `today`, la prima che comincia da `now` (minuto del giorno) in poi;
/// a fine giornata, nessuna. Le voci senza `minute` non partecipano. Restituisce l'`id`.
pub fn next_item(days: &[TimelineDay], now: i32) -> Option<SharedString> {
    let today = days.iter().find(|d| d.today)?;
    today.items.iter().filter_map(|i| i.minute.map(|m| (m, i))).filter(|(m, _)| *m >= now).min_by_key(|(m, _)| *m).map(|(_, i)| i.id.clone())
}

/// Posizione della riga «ora»: indice della prima voce che comincia da `minute` in poi (`items.len()` se non c'è).
/// Le voci senza `minute` non decidono: se tutte quelle con orario sono passate, la riga va prima di loro.
pub fn now_line_index(items: &[TimelineItem], minute: i32) -> usize {
    items.iter().position(|i| i.minute.is_none_or(|m| m >= minute)).unwrap_or(items.len())
}

/// (giorni mostrati, giorni nascosti) dato il tetto `max` e se l'utente ha chiesto «mostra altro».
pub fn visible_days(total: usize, max: Option<usize>, expanded: bool) -> (usize, usize) {
    let shown = match max {
        Some(m) if !expanded => total.min(m),
        _ => total,
    };
    (shown, total - shown)
}

/// Ordina per minuto d'inizio (stabile: a parità resta l'ordine dato); le voci senza minuto restano dove sono, in coda.
pub(super) fn sort_items(items: &mut [TimelineItem]) {
    items.sort_by_key(|i| i.minute.unwrap_or(i32::MAX));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(today: bool, items: &[(&str, Option<i32>)]) -> TimelineDay {
        TimelineDay::new("g", "").today(today).items(items.iter().map(|(id, m)| {
            let i = TimelineItem::new(*id, "t");
            match m {
                Some(m) => i.minute(*m),
                None => i,
            }
        }))
    }

    #[test]
    fn next_item_sceglie_la_prima_da_ora_in_poi_solo_nel_giorno_di_oggi() {
        let days = vec![day(false, &[("x", Some(0))]), day(true, &[("a", Some(600)), ("b", Some(840)), ("c", Some(1260)), ("s", None)])];
        assert_eq!(next_item(&days, 590).as_deref(), Some("a"));
        assert_eq!(next_item(&days, 600).as_deref(), Some("a"), "una voce che comincia ora è la prossima");
        assert_eq!(next_item(&days, 601).as_deref(), Some("b"));
        assert_eq!(next_item(&days, 1300), None, "a fine giornata non c'è una prossima");
        assert_eq!(next_item(&days[..1], 0), None, "senza un giorno «oggi» nessuna voce");
    }

    #[test]
    fn la_riga_ora_sta_prima_della_prima_voce_che_comincia_da_ora_in_poi() {
        let d = day(true, &[("a", Some(525)), ("b", Some(630)), ("c", Some(870)), ("d", Some(960)), ("s", None)]);
        assert_eq!(now_line_index(&d.items, 852), 2);
        assert_eq!(now_line_index(&d.items, 870), 2, "una voce che comincia ora sta dopo la riga");
        assert_eq!(now_line_index(&d.items, 0), 0);
        assert_eq!(now_line_index(&d.items, 1000), 4, "prima delle voci senza orario");
        assert_eq!(now_line_index(&[], 600), 0);
    }

    #[test]
    fn i_giorni_visibili_rispettano_il_tetto_e_mostra_altro() {
        assert_eq!(visible_days(5, Some(3), false), (3, 2));
        assert_eq!(visible_days(5, Some(3), true), (5, 0));
        assert_eq!(visible_days(2, Some(3), false), (2, 0));
        assert_eq!(visible_days(5, None, false), (5, 0));
        assert_eq!(visible_days(0, Some(3), false), (0, 0));
    }

    #[test]
    fn le_voci_di_un_giorno_si_ordinano_per_minuto_e_le_senza_orario_vanno_in_coda() {
        let d = day(false, &[("tardi", Some(900)), ("senza", None), ("presto", Some(480)), ("pari", Some(900))]);
        let ids: Vec<_> = d.items.iter().map(|i| i.id.to_string()).collect();
        assert_eq!(ids, ["presto", "tardi", "pari", "senza"]);
    }
}
