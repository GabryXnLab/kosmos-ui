//! Livelli di dettaglio: cosa si disegna in base allo zoom e a quanti nodi sono in vista.

/// Raggio apparente (px) da cui un nodo ha sempre l'etichetta; sotto, solo i più pesanti e il vicinato del mouse.
pub const LABEL_PX: f32 = 9.;
/// Tetto alle etichette di un fotogramma (la composizione del testo è la parte cara).
pub const MAX_LABELS: usize = 160;
/// Raggio apparente sotto il quale un nodo è un puntino (niente bordo, anello o forma).
pub const DOT_PX: f32 = 2.2;
/// Raggio apparente da cui si disegna l'anello di avanzamento.
pub const RING_PX: f32 = 6.;
/// Oltre questi nodi in vista gli archi si limitano a quelli dei nodi più pesanti.
pub const DENSE_NODES: usize = 3_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lod {
    /// Quante etichette per peso (i primi k nodi per grado).
    pub label_budget: usize,
    /// Solo gli archi dei nodi nel primo 40 % per peso (vista affollata).
    pub hubs_only: bool,
    /// Opacità degli archi a riposo: scende con la densità.
    pub edge_alpha: f32,
}

impl Lod {
    pub fn for_view(zoom: f32, visible: usize) -> Self {
        let label_budget = if zoom < 0.15 { 0 } else { ((zoom * zoom * 40.) as usize + 4).min(MAX_LABELS) };
        let edge_alpha = if visible > 1_500 { 0.25 } else if visible > 400 { 0.4 } else { 0.55 };
        Self { label_budget, hubs_only: visible > DENSE_NODES, edge_alpha }
    }
}
