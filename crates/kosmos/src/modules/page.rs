use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{PageHeader, layout::insets};
use crate::{Card, EmptyState, ErrorState, Kosmos, PageHeaderStyle, ScrollArea, Skeleton};

/// Cosa mostra il corpo della pagina.
pub enum PageState {
    Ready,
    Loading,
    Empty { title: SharedString, detail: Option<SharedString>, action: Option<AnyElement> },
    Error { title: SharedString, detail: Option<SharedString>, retry: Option<AnyElement> },
}

impl PageState {
    pub fn empty(title: impl Into<SharedString>) -> Self {
        Self::Empty { title: title.into(), detail: None, action: None }
    }

    pub fn error(title: impl Into<SharedString>) -> Self {
        Self::Error { title: title.into(), detail: None, retry: None }
    }

    /// Spiegazione sotto il titolo (vale per vuoto ed errore).
    pub fn detail(mut self, d: impl Into<SharedString>) -> Self {
        if let Self::Empty { detail, .. } | Self::Error { detail, .. } = &mut self {
            *detail = Some(d.into());
        }
        self
    }

    /// Azione offerta (vale per vuoto ed errore): di solito un `Button`.
    pub fn action(mut self, a: impl IntoElement) -> Self {
        if let Self::Empty { action, .. } | Self::Error { retry: action, .. } = &mut self {
            *action = Some(a.into_any_element());
        }
        self
    }
}

/// Pagina: intestazione (eyebrow, titolo, sottotitolo, azioni) e corpo scorrevole di larghezza leggibile.
/// Gli stati vuoto, caricamento ed errore si disegnano al posto dei figli.
#[derive(IntoElement)]
pub struct Page {
    title: SharedString,
    eyebrow: Option<SharedString>,
    subtitle: Option<SharedString>,
    actions: Vec<AnyElement>,
    state: PageState,
    fill: bool,
    headless: bool,
    children: Vec<AnyElement>,
}

impl Page {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { title: title.into(), eyebrow: None, subtitle: None, actions: Vec::new(), state: PageState::Ready, fill: false, headless: false, children: Vec::new() }
    }

    pub fn eyebrow(mut self, e: impl Into<SharedString>) -> Self {
        self.eyebrow = Some(e.into());
        self
    }

    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
        self.subtitle = Some(s.into());
        self
    }

    pub fn action(mut self, a: impl IntoElement) -> Self {
        self.actions.push(a.into_any_element());
        self
    }

    pub fn state(mut self, s: PageState) -> Self {
        self.state = s;
        self
    }

    /// Pagina senza intestazione: parte direttamente dal contenuto (dashboard già titolata dalle sue card). Titolo, eyebrow,
    /// sottotitolo e azioni sono ignorati; stati, larghezza, margini e ingresso restano quelli di `Page`.
    pub fn headless(mut self) -> Self {
        self.headless = true;
        self
    }

    /// Pagina a tutta altezza: l'intestazione resta ferma e il corpo riempie il resto della finestra senza scorrere. Serve
    /// a colonne con scorrimento proprio (visualizzatore di fonti, mappa dei concetti): il figlio usa `flex_1().min_h_0()`
    /// e scorre al suo interno. Il corpo è una colonna; per due colonne un solo figlio `div().flex().flex_1().min_h_0()`.
    pub fn fill(mut self) -> Self {
        self.fill = true;
        self
    }
}

impl ParentElement for Page {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Page {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let s = k.theme.shape;
        let wrapping = k.theme.controls.page_header == PageHeaderStyle::Wrapping;
        let bottom = insets(cx).bottom;
        let mut header = PageHeader::new(self.title).embedded();
        if let Some(e) = self.eyebrow {
            header = header.eyebrow(e);
        }
        if let Some(s) = self.subtitle {
            header = header.subtitle(s);
        }
        let header = self.actions.into_iter().fold(header, PageHeader::action);
        let body = match self.state {
            PageState::Ready => div().flex().flex_col().gap(sp.s4).children(self.children),
            PageState::Loading => div().flex().flex_col().gap(sp.s4).child(loading(k.theme.type_scale.body.size, sp.s3)),
            PageState::Empty { title, detail, action } => {
                let e = EmptyState::new(title);
                let e = if let Some(d) = detail { e.detail(d) } else { e };
                div().flex().flex_col().child(if let Some(a) = action { e.action(a) } else { e })
            }
            PageState::Error { title, detail, retry } => {
                let e = ErrorState::new(title);
                let e = if let Some(d) = detail { e.detail(d) } else { e };
                div().flex().flex_col().child(if let Some(a) = retry { e.action(a) } else { e })
            }
        };
        let fill = self.fill;
        let column = div()
            .flex()
            .flex_col()
            .when(!wrapping, |d| d.gap(sp.s4))
            .w_full()
            .max_w(s.content_max_w)
            .mx_auto()
            .p(s.page_pad)
            .when(wrapping, |d| d.pt(sp.s5))
            .pb(s.page_pad + bottom)
            .when(fill, |d| d.h_full().min_h_0())
            .when(!self.headless, |d| d.child(header))
            .child(body.when(fill, |d| d.flex_1().min_h_0()));
        if fill {
            div().id("kosmos-page").size_full().min_h_0().child(column).into_any_element()
        } else {
            ScrollArea::new("kosmos-page").child(column).into_any_element()
        }
    }
}

fn loading(line_h: Pixels, gap: Pixels) -> impl IntoElement {
    Card::new().child(div().flex().flex_col().gap(gap).children((0..4usize).map(move |i| Skeleton::new(("kosmos-page-sk", i)).h(line_h))))
}
