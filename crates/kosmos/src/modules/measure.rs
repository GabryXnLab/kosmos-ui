use gpui_kit::prelude::*;
use gpui_kit::*;

/// Larghezza reale del contenitore, misurata al frame precedente (`fallback` al primo), e la sonda da mettere come
/// figlio `relative` del contenitore. Il contenitore è l'elemento che riceve la sonda, non la finestra: dentro un
/// pannello stretto o accanto a una rail i conteggi seguono lo spazio vero. `id` distingue più contenitori nella stessa vista. Un solo nuovo frame, e solo quando la
/// larghezza cambia di più di mezzo pixel.
pub(super) fn container_width(id: &ElementId, window: &mut Window, cx: &mut App, fallback: Pixels) -> (Pixels, impl IntoElement + use<>) {
    let misura = window.use_keyed_state(id.clone(), cx, |_, _| 0f32);
    let misurata = *misura.read(cx);
    let width = if misurata > 0. { px(misurata) } else { fallback };
    let sonda = canvas(
        move |b, _, cx| {
            let w = f32::from(b.size.width);
            if (*misura.read(cx) - w).abs() > 0.5 {
                misura.update(cx, |m, cx| {
                    *m = w;
                    cx.notify();
                });
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .size_full();
    (width, sonda)
}
