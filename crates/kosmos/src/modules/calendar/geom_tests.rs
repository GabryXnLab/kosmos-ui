use super::*;

fn d(y: i32, m: u8, dd: u8) -> CalDate {
    CalDate::new(y, m, dd)
}

#[test]
fn calendario_gregoriano() {
    assert_eq!(d(1970, 1, 1).to_days(), 0);
    assert_eq!(d(2000, 3, 1).to_days() - d(2000, 2, 28).to_days(), 2);
    assert_eq!(d(1900, 3, 1).to_days() - d(1900, 2, 28).to_days(), 1);
    assert_eq!(d(2026, 11, 12).weekday(), 3); // giovedì
    assert_eq!(d(2024, 2, 29).add_days(1), d(2024, 3, 1));
    assert_eq!(d(2024, 12, 31).add_days(1), d(2025, 1, 1));
    assert_eq!(d(2024, 3, 1).add_days(-1), d(2024, 2, 29));
    assert_eq!(d(2026, 11, 12).week_start(), d(2026, 11, 9));
    assert_eq!(d(2026, 11, 8).week_start(), d(2026, 11, 2));
    assert_eq!(d(2024, 1, 31).add_months(1), d(2024, 2, 29));
    assert_eq!(d(2025, 1, 31).add_months(1), d(2025, 2, 28));
    assert_eq!(d(2025, 1, 15).add_months(-2), d(2024, 11, 15));
    assert!(super::super::date::is_leap(2000) && !super::super::date::is_leap(1900) && super::super::date::is_leap(2024));
    for z in [-800_000, -1, 0, 1, 19_000, 2_932_896] {
        assert_eq!(CalDate::from_days(z).to_days(), z);
    }
}

#[test]
fn settimane_iso() {
    assert_eq!(d(2026, 1, 1).iso_week(), 1);
    assert_eq!(d(2021, 1, 3).iso_week(), 53);
    assert_eq!(d(2024, 12, 30).iso_week(), 1);
    assert_eq!(d(2026, 11, 12).iso_week(), 46);
}

#[test]
fn griglia_del_mese_sei_settimane_da_lunedi() {
    let g = month_grid(d(2026, 11, 12));
    assert_eq!(g[0], d(2026, 10, 26));
    assert_eq!(g[41], d(2026, 12, 6));
    assert!(g.iter().step_by(7).all(|x| x.weekday() == 0));
    let feb = month_grid(d(2021, 2, 10)); // 1 feb 2021 è lunedì
    assert_eq!(feb[0], d(2021, 2, 1));
}

#[test]
fn aggancio_ai_minuti() {
    assert_eq!(snap_round(607, 15), 600);
    assert_eq!(snap_round(608, 15), 615);
    assert_eq!(snap_floor(614, 15), 600);
    assert_eq!(snap_ceil(601, 15), 615);
    assert_eq!(snap_ceil(600, 15), 600);
    assert_eq!(y_to_minutes(56., 56., 8), 540.);
    assert_eq!(minutes_to_y(540, 56., 8), 56.);
}

#[test]
fn sovrapposizioni_in_colonne() {
    // A 9-11, B 10-12, C 11-12 (C sta sotto A), D 14-15 da solo.
    let l = layout_overlaps(&[(540, 660), (600, 720), (660, 720), (840, 900)]);
    assert_eq!(l[0], Lane { col: 0, cols: 2 });
    assert_eq!(l[1], Lane { col: 1, cols: 2 });
    assert_eq!(l[2], Lane { col: 0, cols: 2 });
    assert_eq!(l[3], Lane { col: 0, cols: 1 });
    // Tre insieme.
    let l = layout_overlaps(&[(0, 60), (0, 60), (30, 90)]);
    assert!(l.iter().all(|x| x.cols == 3));
    let mut cols: Vec<_> = l.iter().map(|x| x.col).collect();
    cols.sort();
    assert_eq!(cols, [0, 1, 2]);
    assert!(layout_overlaps(&[]).is_empty());
}

#[test]
fn sposta_fra_giorni_con_aggancio_e_limiti() {
    let r = CalRange::on_day(d(2026, 11, 12), 600, 660);
    let m = move_range(r, 2, 90);
    assert_eq!(m, CalRange::on_day(d(2026, 11, 14), 690, 750));
    // Non esce dal giorno: in alto si ferma a 0, in basso la fine a 1440.
    assert_eq!(move_range(r, 0, -9999), CalRange::on_day(d(2026, 11, 12), 0, 60));
    assert_eq!(move_range(r, 0, 9999), CalRange::on_day(d(2026, 11, 12), 1380, 1440));
}

#[test]
fn ridimensiona_con_durata_minima() {
    let r = CalRange::on_day(d(2026, 11, 12), 600, 660);
    assert_eq!(resize_range(r, 725, 15).end.minute, 720);
    assert_eq!(resize_range(r, 400, 15).end.minute, 615);
    assert_eq!(resize_range(r, 5000, 15).end.minute, 1440);
    assert_eq!(resize_range(r, 725, 15).start, r.start);
}

#[test]
fn crea_con_clic_o_trascinamento() {
    let day = d(2026, 11, 12);
    assert_eq!(create_range(day, 607, 609, 15, 60), CalRange::on_day(day, 600, 660));
    assert_eq!(create_range(day, 1430, 1430, 15, 60), CalRange::on_day(day, 1380, 1440));
    assert_eq!(create_range(day, 640, 601, 15, 60), CalRange::on_day(day, 600, 645));
    assert_eq!(create_range(day, 600, 600 + 20, 15, 60), CalRange::on_day(day, 600, 630));
}

#[test]
fn intervalli_e_giorni_toccati() {
    let r = CalRange::new(CalMoment::new(d(2026, 11, 12), 1320), CalMoment::new(d(2026, 11, 13), 0));
    assert!(r.touches_day(d(2026, 11, 12), false) && !r.touches_day(d(2026, 11, 13), false));
    let ad = CalRange::new(CalMoment::new(d(2026, 11, 12), 0), CalMoment::new(d(2026, 11, 14), 0));
    assert!(ad.touches_day(d(2026, 11, 14), true));
    assert_eq!(CalMoment::from_total(CalMoment::new(d(2026, 11, 12), 30).total() - 60), CalMoment::new(d(2026, 11, 11), 1410));
}

#[test]
fn eventi_affiancati_perdono_l_icona_e_margine() {
    assert!(card_fit(1, 60.).icon);
    assert!(!card_fit(2, 60.).icon && !card_fit(3, 60.).icon);
    assert!(card_fit(2, 60.).compact && !card_fit(1, 60.).compact);
}

#[test]
fn mezza_colonna_stretta_titolo_su_una_riga_con_ellissi() {
    // Alta o bassa, con 2 o 3 colonne: mai il titolo su più righe (il clamp taglierebbe «studio» a metà lettera).
    for cols in [2, 3] {
        for h in [20., 38., 90., 300.] {
            assert_eq!(card_fit(cols, h).title_lines, 1, "cols {cols} h {h}");
        }
    }
    assert_eq!(card_fit(1, 38.).title_lines, 2);
}

#[test]
fn soglie_della_scheda_coerenti_con_l_ora_minima() {
    // Un evento di 60 min all'altezza minima dell'ora (40 px, meno 2 di margine) ha titolo su due righe, senza ora.
    let h = 40. - 2.;
    let f = card_fit(1, h);
    assert_eq!((f.title_lines, f.time, f.subtitle), (2, false, false));
    assert_eq!(card_fit(1, 18.).title_lines, 1);
    // Tre righe (titolo a due + ora) solo se ci stanno; il sottotitolo più in alto ancora.
    assert!(card_fit(1, 58.).time && !card_fit(1, 58.).subtitle && card_fit(1, 80.).subtitle);
}

#[test]
fn affiancati_solo_ora_d_inizio_niente_sottotitolo() {
    let f = card_fit(2, 200.);
    assert!(f.time && f.start_only && !f.subtitle && f.compact);
    assert!(!card_fit(1, 200.).start_only && card_fit(1, 200.).subtitle);
}

#[test]
fn range_text_in_italiano() {
    use crate::modules::calendar::CalLabels;
    let l = CalLabels::italian();
    let day = d(2026, 11, 13);
    assert_eq!(l.range_text(CalRange::on_day(day, 600, 660)), "ven 13 nov, 10:00 – 11:00");
    let r = CalRange::new(CalMoment::new(day, 1380), CalMoment::new(day.add_days(1), 60));
    assert_eq!(l.range_text(r), "ven 13 nov, 23:00 – sab 14 nov, 01:00");
}

#[test]
fn a_still_pointer_gives_back_the_same_range() {
    // Fine a mezzanotte scritta come (giorno dopo, 0): stesso istante di (giorno, 1440), ma va restituita com'era.
    let r = CalRange::new(CalMoment::new(d(2026, 11, 12), 1380), CalMoment::new(d(2026, 11, 13), 0));
    assert_eq!(move_range(r, 0, 0), r);
}
