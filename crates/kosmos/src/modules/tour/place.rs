//! Posizionamento puro del coachmark e dei rettangoli del velo (coordinate di finestra).

use gpui_kit::base::Placement;
use gpui_kit::*;

/// Dove va la scheda: angolo alto-sinistro, lato effettivo (dopo l'eventuale ribaltamento) e posizione della punta
/// della freccia lungo il bordo della scheda, dal suo angolo alto/sinistro.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coach {
    pub origin: Point<Pixels>,
    pub side: Placement,
    pub arrow: Pixels,
}

/// Distanza minima della freccia dagli angoli della scheda.
const ARROW_INSET: f32 = 20.;

fn opposite(p: Placement) -> Placement {
    match p {
        Placement::Top => Placement::Bottom,
        Placement::Bottom => Placement::Top,
        Placement::Left => Placement::Right,
        Placement::Right => Placement::Left,
    }
}

/// Mette una scheda di dimensione `card` sul lato `want` di `target`. Se non c'è spazio passa al lato opposto; se non
/// ce n'è da nessuna parte, sceglie quello con più spazio. Poi la tiene dentro la finestra con `margin` dai bordi.
/// `window` è l'area utile (la finestra meno gli ingombri del guscio, es. il dock in basso).
pub fn place_coach(target: Bounds<Pixels>, card: Size<Pixels>, want: Placement, window: Size<Pixels>, gap: Pixels, margin: Pixels) -> Coach {
    let (tl, tt, tr, tb) = (f32::from(target.left()), f32::from(target.top()), f32::from(target.right()), f32::from(target.bottom()));
    let (cw, ch, ww, wh) = (f32::from(card.width), f32::from(card.height), f32::from(window.width), f32::from(window.height));
    let (gap, margin) = (f32::from(gap), f32::from(margin));
    let space = |p: Placement| match p {
        Placement::Bottom => wh - tb - margin,
        Placement::Top => tt - margin,
        Placement::Right => ww - tr - margin,
        Placement::Left => tl - margin,
    };
    let need = |p: Placement| gap + if matches!(p, Placement::Top | Placement::Bottom) { ch } else { cw };
    let fits = |p: Placement| space(p) >= need(p);
    let alt = opposite(want);
    let side = if fits(want) || (!fits(alt) && space(want) >= space(alt)) { want } else { alt };
    let (cx, cy) = ((tl + tr) / 2., (tt + tb) / 2.);
    let (x, y) = match side {
        Placement::Bottom => (cx - cw / 2., tb + gap),
        Placement::Top => (cx - cw / 2., tt - gap - ch),
        Placement::Right => (tr + gap, cy - ch / 2.),
        Placement::Left => (tl - gap - cw, cy - ch / 2.),
    };
    let clamp = |v: f32, size: f32, win: f32| v.min(win - size - margin).max(margin);
    let (x, y) = (clamp(x, cw, ww), clamp(y, ch, wh));
    let arrow = if matches!(side, Placement::Top | Placement::Bottom) { cx - x } else { cy - y };
    let along = if matches!(side, Placement::Top | Placement::Bottom) { cw } else { ch };
    Coach { origin: point(px(x), px(y)), side, arrow: px(arrow.max(ARROW_INSET).min(along - ARROW_INSET)) }
}

/// Dove si mette la scheda quando il bersaglio non c'è: al centro della finestra.
pub fn center_coach(card: Size<Pixels>, window: Size<Pixels>) -> Point<Pixels> {
    point(((window.width - card.width) / 2.).max(Pixels::ZERO), ((window.height - card.height) / 2.).max(Pixels::ZERO))
}

/// I quattro rettangoli del velo attorno a `hole` (alto, basso, sinistra, destra), contenuti nella finestra: il
/// bersaglio resta scoperto, senza sfocatura.
pub fn scrim_rects(hole: Bounds<Pixels>, window: Size<Pixels>) -> [Bounds<Pixels>; 4] {
    let (w, h) = (window.width, window.height);
    let l = hole.left().clamp(Pixels::ZERO, w);
    let r = hole.right().clamp(l, w);
    let t = hole.top().clamp(Pixels::ZERO, h);
    let b = hole.bottom().clamp(t, h);
    let rect = |x: Pixels, y: Pixels, x2: Pixels, y2: Pixels| Bounds::from_corners(point(x, y), point(x2, y2));
    [rect(Pixels::ZERO, Pixels::ZERO, w, t), rect(Pixels::ZERO, b, w, h), rect(Pixels::ZERO, t, l, b), rect(r, t, w, b)]
}

#[cfg(test)]
mod tests {
    use gpui_kit::base::Placement;
    use gpui_kit::{Bounds, Pixels, Size, point, px, size};

    use super::{Coach, place_coach, scrim_rects};

    const WIN: Size<Pixels> = Size { width: px(1000.), height: px(700.) };
    const CARD: Size<Pixels> = Size { width: px(340.), height: px(200.) };

    fn target(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(w), px(h)))
    }

    fn put(t: Bounds<Pixels>, want: Placement) -> Coach {
        place_coach(t, CARD, want, WIN, px(16.), px(12.))
    }

    #[test]
    fn con_spazio_resta_sul_lato_chiesto_e_centrata_sul_bersaglio() {
        let c = put(target(400., 100., 200., 40.), Placement::Bottom);
        assert_eq!(c.side, Placement::Bottom);
        assert_eq!(c.origin, point(px(330.), px(156.)));
        assert_eq!(c.arrow, px(170.), "la punta guarda il centro del bersaglio");
        let c = put(target(300., 300., 100., 100.), Placement::Right);
        assert_eq!((c.side, c.origin), (Placement::Right, point(px(416.), px(250.))));
    }

    #[test]
    fn senza_spazio_si_ribalta_sul_lato_opposto() {
        let c = put(target(400., 600., 200., 60.), Placement::Bottom);
        assert_eq!(c.side, Placement::Top);
        assert_eq!(c.origin.y, px(600. - 16. - 200.));
        let c = put(target(900., 300., 80., 40.), Placement::Right);
        assert_eq!(c.side, Placement::Left);
        assert_eq!(c.origin.x, px(900. - 16. - 340.));
        let c = put(target(10., 300., 80., 40.), Placement::Left);
        assert_eq!(c.side, Placement::Right);
    }

    #[test]
    fn se_non_entra_da_nessuna_parte_vince_il_lato_con_piu_spazio_e_resta_nella_finestra() {
        let alto = Size { width: px(1000.), height: px(240.) };
        let c = place_coach(target(400., 150., 200., 40.), CARD, Placement::Bottom, alto, px(16.), px(12.));
        assert_eq!(c.side, Placement::Top, "sopra 138 px, sotto 38: si ribalta");
        assert_eq!(c.origin.y, px(12.), "poi si ferma al margine");
    }

    #[test]
    fn l_area_utile_senza_dock_tiene_la_scheda_sopra_il_dock() {
        let utile = Size { width: px(1000.), height: px(700. - 88.) };
        let c = place_coach(target(400., 500., 200., 40.), CARD, Placement::Bottom, utile, px(16.), px(12.));
        assert_eq!(c.side, Placement::Top, "sotto restano 60 px: si ribalta");
        let c = place_coach(target(400., 540., 200., 40.), CARD, Placement::Bottom, utile, px(16.), px(12.));
        assert!(c.origin.y + CARD.height <= utile.height - px(12.), "la scheda non scende nell'area del dock");
    }

    #[test]
    fn la_scheda_non_esce_dai_bordi_e_la_freccia_segue_il_bersaglio() {
        let c = put(target(0., 100., 40., 40.), Placement::Bottom);
        assert_eq!(c.origin.x, px(12.), "a sinistra si ferma al margine");
        assert_eq!(c.arrow, px(20.), "la punta non scende sotto l'inset");
        let c = put(target(960., 100., 40., 40.), Placement::Bottom);
        assert_eq!(c.origin.x, px(1000. - 340. - 12.));
        assert_eq!(c.arrow, px(340. - 20.), "né supera l'altro angolo");
    }

    #[test]
    fn il_velo_lascia_scoperto_il_bersaglio_e_copre_il_resto() {
        let hole = target(100., 50., 200., 80.);
        let [t, b, l, r] = scrim_rects(hole, WIN);
        assert_eq!(t, target(0., 0., 1000., 50.));
        assert_eq!(b, target(0., 130., 1000., 570.));
        assert_eq!(l, target(0., 50., 100., 80.));
        assert_eq!(r, target(300., 50., 700., 80.));
        let area: f32 = [t, b, l, r].iter().map(|x| f32::from(x.size.width) * f32::from(x.size.height)).sum();
        assert_eq!(area, 1000. * 700. - 200. * 80.);
    }

    #[test]
    fn un_bersaglio_che_esce_dalla_finestra_non_produce_rettangoli_fuori() {
        let [t, b, l, r] = scrim_rects(target(-50., 650., 200., 200.), WIN);
        for x in [t, b, l, r] {
            assert!(x.left() >= px(0.) && x.top() >= px(0.) && x.right() <= WIN.width && x.bottom() <= WIN.height, "{x:?}");
        }
    }
}
