pub use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::IndexPath;
use gpui_kit::component::searchable_list::{SearchableListDelegate, SearchableListItem};
pub use gpui_kit::component::select::{Select, SelectEvent, SelectState};
use gpui_kit::prelude::*;
use gpui_kit::*;

/// Stato di un menu a tendina di sole etichette (valore = etichetta), con la voce `selected` già scelta. Lo possiede la
/// vista; la scelta arriva come `SelectEvent::Confirm(Some(etichetta))` da `cx.subscribe_in`.
pub fn select_state<T: Into<SharedString>>(
    options: impl IntoIterator<Item = T>,
    selected: Option<usize>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<SelectState<SearchableVec<SharedString>>> {
    let items: Vec<SharedString> = options.into_iter().map(Into::into).collect();
    cx.new(|cx| SelectState::new(SearchableVec::new(items), selected.map(|row| IndexPath::default().row(row)), window, cx))
}

/// Menu a tendina con ricerca (tastiera, popover e colori vengono dal tema mappato in `component_colors`). Negato =
/// `enabled(false)`: il motivo lo dice il campo che lo contiene.
pub fn select<D>(state: &Entity<SelectState<D>>, placeholder: impl Into<SharedString>, enabled: bool) -> Select<D>
where
    D: SearchableListDelegate + 'static,
    <D::Item as SearchableListItem>::Value: PartialEq + Clone,
{
    Select::new(state).placeholder(placeholder).disabled(!enabled)
}
