//! Markdown coi token (P-11): il `TextView` di gpui-base (titoli, liste, codice, citazioni, link, tabelle, selezione e
//! copia) con colori, scala tipografica, raggi e font del tema al posto di quelli di gpui-component.

use std::sync::Arc;

use gpui_kit::base::{TextView, TextViewStyle};
use gpui_kit::component::text::{InlineElement, InlineRenderContext, MarkdownNode, MarkdownParseContext, MarkdownPlugin, markdown_ast};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::{Kosmos, TypeStyled};

type OnLink = Arc<dyn Fn(&SharedString, &ClickEvent, &mut Window, &mut App) + Send + Sync>;

/// `Markdown::new("nota", testo)`; i link si aprono nel browser, `.on_link(..)` per le rotte interne.
/// Il testo si seleziona e si copia come i paragrafi di [`crate::Text`].
#[derive(IntoElement)]
pub struct Markdown {
    id: ElementId,
    source: SharedString,
    on_link: Option<OnLink>,
    inline_math: Option<InlineMath>,
    style: StyleRefinement,
}

impl Markdown {
    pub fn new(id: impl Into<ElementId>, source: impl Into<SharedString>) -> Self {
        Self { id: id.into(), source: source.into(), on_link: None, inline_math: None, style: StyleRefinement::default() }
    }

    /// Gestore dei clic sui link (riceve l'indirizzo) al posto dell'apertura nel browser.
    pub fn on_link(mut self, f: impl Fn(&SharedString, &ClickEvent, &mut Window, &mut App) + Send + Sync + 'static) -> Self {
        self.on_link = Some(Arc::new(f));
        self
    }
}

/// Disegno di una formula in linea: riceve il LaTeX senza i `$`, la tipografia ereditata dalla riga e restituisce
/// l'elemento (con la linea di base, `InlineElement::with_baseline`), o `None` per lasciare il testo `$…$` com'è.
pub type InlineMath = Arc<dyn Fn(&str, &InlineRenderContext, &mut Window, &mut App) -> Option<InlineElement> + Send + Sync>;

impl Markdown {
    /// Formule in linea `$x^2$`: il motore di impaginazione lo porta l'app (`draw`), Markdown le riconosce e le mette
    /// nella riga come oggetto atomico. Senza questa chiamata i `$` restano testo. Prosa con due dollari («costa $5 e
    /// $10») non è una formula: il LaTeX non comincia né finisce con uno spazio.
    pub fn inline_math(mut self, draw: impl Fn(&str, &InlineRenderContext, &mut Window, &mut App) -> Option<InlineElement> + Send + Sync + 'static) -> Self {
        self.inline_math = Some(Arc::new(draw));
        self
    }
}

struct InlineMathPlugin(InlineMath);

const MATH_NODE: &str = "inline-math";

impl MarkdownPlugin for InlineMathPlugin {
    fn name(&self) -> &str {
        MATH_NODE
    }

    fn parse(&self, node: &markdown_ast::Node, _: &MarkdownParseContext<'_>) -> Option<MarkdownNode> {
        let markdown_ast::Node::InlineMath(math) = node else { return None };
        let latex = &math.value;
        if latex.is_empty() || latex.starts_with(char::is_whitespace) || latex.ends_with(char::is_whitespace) {
            return None;
        }
        Some(MarkdownNode::new(MATH_NODE, latex.clone()).text(format!("${latex}$")))
    }

    fn render_inline(&self, node: &MarkdownNode, context: &InlineRenderContext, window: &mut Window, cx: &mut App) -> Option<InlineElement> {
        (self.0)(node.data::<String>()?, context, window, cx)
    }
}

impl Styled for Markdown {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Lo stile del `TextView` dai token del tema corrente.
pub fn markdown_style(window: &Window, cx: &App) -> TextViewStyle {
    let k = *Kosmos::get(cx);
    let (p, s, sp, ts, mono) = (*k.palette(), k.theme.shape, k.theme.space, k.theme.type_scale, k.theme.fonts.mono);
    let rem = f32::from(window.rem_size());
    let heading = move |level: u8| {
        let st = match level {
            1 => ts.heading,
            2 => ts.title,
            _ => ts.lead,
        };
        StyleRefinement::default().type_style(st, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg)
    };
    let code_block = StyleRefinement::default().bg(p.raised).border_1().border_color(p.line).rounded(s.r_md).p(sp.s3).font_family(mono).type_style(ts.small, None);
    // Tabella a tutta larghezza; sotto la larghezza dei contenuti scorre in orizzontale invece di spezzare le parole delle celle.
    let mut table = StyleRefinement::default().w_full().border_1().border_color(p.line).rounded(s.r_md);
    table.overflow.x = Some(Overflow::Scroll);
    let cell = StyleRefinement::default().px(sp.s3).py(sp.s2).whitespace_nowrap();
    TextViewStyle::default()
        .with_dark(p.dark)
        .with_foreground(p.fg)
        .with_muted_foreground(p.fg2)
        .with_link(p.accent)
        .with_selection(p.soft(p.accent))
        .with_code_background(p.raised)
        .with_border(p.line)
        .with_paragraph_gap(rems(f32::from(sp.s3) / rem))
        .with_heading(heading)
        .with_code_block(code_block)
        .with_inline_code(HighlightStyle { background_color: Some(p.raised), ..Default::default() })
        .with_inline_code_style(StyleRefinement::default().font_family(mono).rounded(s.r_xs))
        .with_list_style(StyleRefinement::default().text_color(p.fg3))
        .with_blockquote_style(StyleRefinement::default().border_color(p.line_strong).text_color(p.fg2))
        .with_table(table)
        .with_table_head(StyleRefinement::default().bg(p.raised).font_weight(FontWeight::SEMIBOLD).text_color(p.fg))
        .with_table_cell(cell)
        .with_table_row_hover(p.hover)
}

impl RenderOnce for Markdown {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let mut view = TextView::markdown(self.id, self.source).style(markdown_style(window, cx));
        if let Some(draw) = self.inline_math {
            view = view.plugin(InlineMathPlugin(draw));
        }
        if let Some(f) = self.on_link {
            view = view.on_link_click(move |url, e, w, cx| f(url, e, w, cx));
        }
        let mut d = div().w_full().role(crate::TypeRole::Body, cx).text_color(k.palette().fg).child(view); // componente: TypeStyled::role (stile del testo, non accessibilità)
        d.style().refine(&self.style);
        d
    }
}
