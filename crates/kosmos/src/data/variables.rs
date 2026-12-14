use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{Cell, Column, DataTable, DataTableEvent, TableSource};
use crate::{Field, InputState, Kosmos, Labels};

/// Una variabile dell'area di lavoro (stile MATLAB «Workspace»).
#[derive(Clone, Debug, PartialEq)]
pub struct Variable {
    pub name: SharedString,
    pub value: Cell,
    pub kind: SharedString,
    pub shape: SharedString,
}

struct VarRows(Vec<Variable>);

impl TableSource for VarRows {
    fn rows(&self) -> usize {
        self.0.len()
    }

    fn cell(&self, row: usize, col: usize) -> Cell {
        let v = &self.0[row];
        match col {
            0 => Cell::Text(v.name.clone()),
            1 => v.value.clone(),
            2 => Cell::Text(v.kind.clone()),
            _ => Cell::Text(v.shape.clone()),
        }
    }
}

/// Elenco nome / valore / tipo / dimensioni con filtro testuale: una [`DataTable`] già configurata.
pub struct VariablesPanel {
    all: Vec<Variable>,
    filter: Entity<InputState>,
    table: Entity<DataTable>,
    /// Indici di `all` nell'ordine della sorgente corrente (la tabella emette indici della sorgente filtrata).
    visible: Vec<usize>,
}

impl EventEmitter<VariableSelected> for VariablesPanel {}

/// Variabile scelta: indice nell'elenco passato a [`VariablesPanel::new`] / [`VariablesPanel::set_variables`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariableSelected(pub usize);

/// Larghezze delle colonne di testo del pannello (la colonna del valore usa quella numerica di default).
const NAME_COL_W: Pixels = px(140.);
const KIND_COL_W: Pixels = px(100.);
const DIM_COL_W: Pixels = px(110.);

impl VariablesPanel {
    pub fn new(variables: Vec<Variable>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let l = Labels::get(cx).variables.clone();
        let cols = vec![Column::text(l.name).width(NAME_COL_W), Column::number(l.value, 4), Column::text(l.kind).width(KIND_COL_W), Column::text(l.dim).width(DIM_COL_W)];
        let filter = cx.new(|cx| InputState::new(window, cx).placeholder(l.filter));
        let table = cx.new(|cx| DataTable::new(cols, VarRows(variables.clone()), window, cx));
        cx.subscribe(&filter, |this, _, ev: &gpui_kit::component::input::InputEvent, cx| {
            if matches!(ev, gpui_kit::component::input::InputEvent::Change) {
                this.apply_filter(cx);
            }
        })
        .detach();
        cx.subscribe(&table, |this, _, ev: &DataTableEvent, cx| {
            let DataTableEvent::Selected(row) = ev;
            if let Some(&i) = this.visible.get(*row) {
                cx.emit(VariableSelected(i));
            }
        })
        .detach();
        let visible = (0..variables.len()).collect();
        Self { all: variables, filter, table, visible }
    }

    pub fn set_variables(&mut self, variables: Vec<Variable>, cx: &mut Context<Self>) {
        self.all = variables;
        self.apply_filter(cx);
    }

    fn apply_filter(&mut self, cx: &mut Context<Self>) {
        let q = self.filter.read(cx).value().trim().to_lowercase();
        self.visible = (0..self.all.len()).filter(|&i| q.is_empty() || self.all[i].name.to_lowercase().contains(&q)).collect();
        let rows = VarRows(self.visible.iter().map(|&i| self.all[i].clone()).collect());
        self.table.update(cx, |t, cx| t.set_source(rows, cx));
    }
}

impl Render for VariablesPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sp = Kosmos::get(cx).theme.space;
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(sp.s2)
            .child(Field::new(&self.filter).label(crate::Labels::get(cx).common.search.clone()))
            .child(div().flex_1().min_h_0().child(self.table.clone()))
    }
}
