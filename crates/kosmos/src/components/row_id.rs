use gpui_kit::*;

/// Id della riga `i` di una lista: `Button::new(row_id("voce", i), ..)` al posto di `(id, i as u64)` o `(id, 0usize)`,
/// dove il tipo dell'indice va scritto a mano (un letterale `0` è `i32` e non compila).
pub fn row_id(base: impl Into<SharedString>, i: usize) -> ElementId {
    ElementId::NamedInteger(base.into(), i as u64)
}
