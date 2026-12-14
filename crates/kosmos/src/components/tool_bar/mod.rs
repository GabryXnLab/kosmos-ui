//! Barra degli strumenti di un'area di lavoro: uno strumento attivo alla volta, famiglie con tendina, overflow nel
//! menu «altro» a larghezza stretta, scorciatoia nel tooltip. Dati generici: cosa fa uno strumento lo decide l'app.

mod logic;
mod render;

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::IconSource;
pub use logic::{Fit, LabelMode, Measure, Metrics, active_group, fit, representative};

type OnSelect = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Uno strumento: icona, etichetta (nel tooltip e nel menu), scorciatoia e descrizione breve del menu.
#[derive(Clone)]
pub struct ToolButton {
    id: SharedString,
    icon: IconSource,
    label: SharedString,
    shortcut: Option<SharedString>,
    hint: Option<SharedString>,
}

impl ToolButton {
    pub fn new(id: impl Into<SharedString>, icon: impl Into<IconSource>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), icon: icon.into(), label: label.into(), shortcut: None, hint: None }
    }

    /// Tasto mostrato nel tooltip e nel menu (testo, es. «Z» o «Ctrl+Z»).
    pub fn shortcut(mut self, keys: impl Into<SharedString>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }

    /// Riga di spiegazione sotto l'etichetta, nel menu della famiglia.
    pub fn hint(mut self, text: impl Into<SharedString>) -> Self {
        self.hint = Some(text.into());
        self
    }
}

/// Una famiglia: il pulsante mostra l'etichetta del gruppo e l'icona dello strumento che lo rappresenta; con più di
/// uno strumento ha la freccia che apre gli altri.
#[derive(Clone)]
pub struct ToolGroup {
    label: SharedString,
    tools: Vec<ToolButton>,
    remembered: Option<SharedString>,
}

impl ToolGroup {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self { label: label.into(), tools: Vec::new(), remembered: None }
    }

    pub fn tool(mut self, tool: ToolButton) -> Self {
        self.tools.push(tool);
        self
    }

    pub fn tools(mut self, tools: impl IntoIterator<Item = ToolButton>) -> Self {
        self.tools.extend(tools);
        self
    }

    /// Strumento che rappresenta la famiglia quando nessuno dei suoi è attivo (l'ultimo usato, tenuto dall'app).
    pub fn remembered(mut self, id: impl Into<SharedString>) -> Self {
        self.remembered = Some(id.into());
        self
    }

    fn ids(&self) -> Vec<&str> {
        self.tools.iter().map(|t| t.id.as_ref()).collect()
    }
}

#[derive(IntoElement)]
pub struct ToolBar {
    id: SharedString,
    groups: Vec<ToolGroup>,
    active: Option<SharedString>,
    max_width: Option<Pixels>,
    on_select: Option<OnSelect>,
}

impl ToolBar {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self { id: id.into(), groups: Vec::new(), active: None, max_width: None, on_select: None }
    }

    pub fn group(mut self, group: ToolGroup) -> Self {
        self.groups.push(group);
        self
    }

    pub fn groups(mut self, groups: impl IntoIterator<Item = ToolGroup>) -> Self {
        self.groups.extend(groups);
        self
    }

    /// Lo strumento attivo (id di un `ToolButton`): uno solo per barra, lo tiene l'app.
    pub fn active(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.active = id.map(Into::into);
        self
    }

    /// Larghezza che la barra può occupare: oltre, le etichette spariscono e poi i gruppi vanno nel menu «altro».
    /// Senza, la barra mostra tutto.
    pub fn max_width(mut self, w: Pixels) -> Self {
        self.max_width = Some(w);
        self
    }

    /// Scelta di uno strumento (clic sul pulsante, o voce delle tendine e del menu «altro»).
    pub fn on_select(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}
