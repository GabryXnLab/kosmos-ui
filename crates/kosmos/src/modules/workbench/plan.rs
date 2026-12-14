//! Disposizione del banco in base alla larghezza del contenitore: pura, senza GPUI (testabile).

use gpui_kit::Pixels;

use crate::{Shape, Span};

/// Come si mostrano i pannelli dei risultati.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelMode {
    /// Griglia a 12 colonne.
    Grid,
    /// Una scheda per pannello (sotto `Shape::compact_below`).
    Tabs,
}

/// Dove sta la guida «Come si usa».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuideMode {
    Hidden,
    /// Colonna accanto ai risultati.
    Side,
    /// Pannello a scomparsa a tutta altezza sopra la pagina, ancorato a destra, con velo che chiude al clic.
    Overlay,
}

/// Dove stanno i campi dello strumento.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InspectorPlacement {
    /// Colonna a sinistra dei risultati (predefinito).
    #[default]
    Side,
    /// Card larga quanto la pagina sopra i risultati: i campi in griglia, i risultati a tutta larghezza.
    Top,
}

/// Colonne (su 12) di ogni campo nella card in alto: una colonna sotto `bp_md`, due da lì (anche con la guida aperta a lato, che stringe la card), tre da `bp_xl` con sei o più campi.
pub fn field_span(count: usize) -> Span {
    let wide = if count >= 6 { 4 } else { 6 };
    Span::new(12).md(6).xl(wide)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkbenchPlan {
    pub panels: PanelMode,
    pub guide: GuideMode,
}

/// La guida sta accanto solo se ai risultati restano almeno `bp_lg` di larghezza (due colonne di pannelli), dopo
/// l'ispettore (se aperto) e la guida stessa; altrimenti è una scheda sopra.
pub fn workbench_plan(width: Pixels, s: &Shape, guide_open: bool, inspector_open: bool) -> WorkbenchPlan {
    workbench_plan_for(InspectorPlacement::Side, width, s, guide_open, inspector_open)
}

/// Come [`workbench_plan`] con la posizione dei campi: `Top` non toglie larghezza ai risultati.
pub fn workbench_plan_for(placement: InspectorPlacement, width: Pixels, s: &Shape, guide_open: bool, inspector_open: bool) -> WorkbenchPlan {
    let panels = if width < s.compact_below { PanelMode::Tabs } else { PanelMode::Grid };
    let beside = if inspector_open && placement == InspectorPlacement::Side { s.inspector_w + s.gutter } else { Pixels::ZERO };
    let left = width - beside - s.inspector_w - s.gutter;
    let guide = match (guide_open, left >= s.bp_lg) {
        (false, _) => GuideMode::Hidden,
        (true, true) => GuideMode::Side,
        (true, false) => GuideMode::Overlay,
    };
    WorkbenchPlan { panels, guide }
}

/// Cosa mostra la barra superiore alla larghezza data: sotto `bp_lg` resta il necessario («Esegui» intero, titolo).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BarPlan {
    /// Scorciatoia sul pulsante principale.
    pub shortcut: bool,
    /// Descrizione sotto il titolo.
    pub description: bool,
    /// Pillola della categoria.
    pub category: bool,
    /// Breadcrumb ridotto all'ultima voce.
    pub last_crumb_only: bool,
}

pub fn bar_plan(width: Pixels, s: &Shape) -> BarPlan {
    let wide = width >= s.bp_lg;
    BarPlan { shortcut: wide, description: wide, category: wide, last_crumb_only: !wide }
}

/// L'ispettore è aperto se l'utente l'ha deciso; altrimenti lo è dove c'è posto per lui e per i risultati (da `compact_below`).
pub fn inspector_shown(user: Option<bool>, width: Pixels, s: &Shape) -> bool {
    user.unwrap_or(width >= s.compact_below)
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::{GuideMode, InspectorPlacement, PanelMode, bar_plan, field_span, inspector_shown, workbench_plan as plan, workbench_plan_for};
    use crate::Breakpoint;

    fn shapes() -> [crate::Shape; 2] {
        [crate::presets::athena().shape, crate::presets::riftgate_mono().shape]
    }

    #[test]
    fn narrow_bar_drops_everything_but_the_essentials() {
        for s in shapes() {
            let n = bar_plan(s.bp_lg - px(1.), &s);
            assert!(!n.shortcut && !n.description && !n.category && n.last_crumb_only);
            let w = bar_plan(s.bp_lg, &s);
            assert!(w.shortcut && w.description && w.category && !w.last_crumb_only);
        }
    }

    #[test]
    fn panels_become_tabs_below_compact() {
        for s in shapes() {
            assert_eq!(plan(s.compact_below - px(1.), &s, false, true).panels, PanelMode::Tabs);
            assert_eq!(plan(s.compact_below, &s, false, true).panels, PanelMode::Grid);
        }
    }

    #[test]
    fn closed_guide_is_hidden_at_any_width() {
        for s in shapes() {
            for w in [300., 900., 3000.] {
                assert_eq!(plan(px(w), &s, false, true).guide, GuideMode::Hidden);
            }
        }
    }

    #[test]
    fn guide_goes_beside_only_when_results_keep_two_columns() {
        for s in shapes() {
            let need = s.inspector_w * 2. + s.gutter * 2. + s.bp_lg;
            assert_eq!(plan(need, &s, true, true).guide, GuideMode::Side);
            assert_eq!(plan(need - px(1.), &s, true, true).guide, GuideMode::Overlay);
        }
    }

    #[test]
    fn collapsing_the_inspector_makes_room_for_the_guide() {
        for s in shapes() {
            let w = s.inspector_w + s.gutter + s.bp_lg + s.gutter + s.inspector_w - px(1.);
            assert_eq!(plan(w, &s, true, true).guide, GuideMode::Overlay);
            assert_eq!(plan(w, &s, true, false).guide, GuideMode::Side);
        }
    }

    #[test]
    fn inspector_starts_collapsed_when_narrow_unless_the_user_decides() {
        for s in shapes() {
            assert!(!inspector_shown(None, s.compact_below - px(1.), &s));
            assert!(inspector_shown(None, s.compact_below, &s));
            assert!(inspector_shown(Some(true), px(300.), &s));
            assert!(!inspector_shown(Some(false), px(3000.), &s));
        }
    }

    #[test]
    fn top_fields_leave_the_whole_width_to_results_and_guide() {
        for s in shapes() {
            let need = s.inspector_w + s.gutter + s.bp_lg;
            let top = |w| workbench_plan_for(InspectorPlacement::Top, w, &s, true, true).guide;
            assert_eq!(top(need), GuideMode::Side);
            assert_eq!(top(need - px(1.)), GuideMode::Overlay);
            // Con la colonna a sinistra la stessa larghezza non basta.
            assert_eq!(plan(need, &s, true, true).guide, GuideMode::Overlay);
            assert_eq!(workbench_plan_for(InspectorPlacement::Side, need, &s, true, true), plan(need, &s, true, true));
        }
    }

    #[test]
    fn top_fields_are_one_column_below_md_then_two_or_three() {
        let few = field_span(4);
        assert_eq!([Breakpoint::Base, Breakpoint::Md, Breakpoint::Lg, Breakpoint::Xl].map(|b| few.at(b)), [12, 6, 6, 6]);
        assert_eq!(field_span(6).at(Breakpoint::Xl), 4);
    }
}
