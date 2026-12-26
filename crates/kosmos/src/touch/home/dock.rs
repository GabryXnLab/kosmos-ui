//! Il dock in vetro della home: preferite, un filo, recenti.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::GlassSurface;
use crate::components::interact::FocusGroup;
use crate::tokens::dock::HomeDockMetrics;
use crate::tokens::glass::Glass;
use crate::{Kosmos, WidthClass};

/// Dock flottante in vetro ([`Glass::Dock`]; il vetro si vede dentro un [`crate::Backdrop`]). Si dispone in una riga
/// larga quanto il contenitore: sul telefono la riempie e distribuisce gli elementi, altrimenti abbraccia il contenuto
/// al centro. La classe di larghezza è quella della finestra. Le recenti, col loro filo, compaiono solo oltre il
/// telefono.
///
/// Gli elementi arrivano già pronti e restano com'erano: bersaglio, fuoco e nome accessibile sono loro (di solito icone
/// di lato [`HomeDockMetrics::icon`]). I controlli di Kosmos che stanno in un gruppo, come le icone di app, qui hanno
/// una sola fermata di Tab e si percorrono con frecce, Home e Fine.
#[derive(IntoElement)]
pub struct HomeDock {
    id: ElementId,
    items: Vec<AnyElement>,
    recents: Vec<AnyElement>,
}

impl HomeDock {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), items: Vec::new(), recents: Vec::new() }
    }

    /// Le preferite, prima del filo.
    pub fn items(mut self, items: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.items.extend(items.into_iter().map(IntoElement::into_any_element));
        self
    }

    /// Le recenti, dopo il filo.
    pub fn recents(mut self, items: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.recents.extend(items.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl RenderOnce for HomeDock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let class = WidthClass::of_window(window);
        let narrow = class == WidthClass::Narrow;
        let m = HomeDockMetrics::of(class);
        let edge = k.theme.shape.hairline;
        let recents = if narrow { Vec::new() } else { self.recents };
        let split = (!self.items.is_empty() && !recents.is_empty()).then_some(self.items.len());
        let mut children: Vec<AnyElement> = self
            .items
            .into_iter()
            .chain(recents)
            .enumerate()
            .map(|(n, item)| div().debug_selector(move || format!("home-dock-item-{n}")).flex().flex_none().child(item).into_any_element())
            .collect();
        if let Some(at) = split {
            let line = div().debug_selector(|| "home-dock-separator".into()).flex_none().w(m.separator.width).h(m.separator.height).bg(k.palette().line_strong);
            children.insert(at, line.into_any_element());
        }
        let group = FocusGroup::new(ElementId::NamedChild(self.id.clone().into(), "items".into())).flex().items_center().gap(m.gap).when(narrow, |g| g.justify_around()).children(children);
        // Il bordo del vetro è dipinto, non occupa posto: il suo filo si somma al margine.
        let surface = GlassSurface::new(ElementId::NamedChild(self.id.into(), "glass".into()))
            .kind(Glass::Dock)
            .px(m.pad_x + edge)
            .py(m.pad_y + edge)
            .child(group);
        div().flex().w_full().justify_center().child(div().debug_selector(|| "home-dock".into()).max_w_full().when(narrow, |d| d.w_full()).child(surface))
    }
}

#[cfg(test)]
#[path = "dock_tests.rs"]
mod tests;
