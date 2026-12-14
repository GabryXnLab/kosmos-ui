use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{Avatar, Button, IconButton, Pill};
use crate::{Easing, Elevation, Kosmos};

/// Chi parla in un [`ChatMessage`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChatRole {
    /// L'utente: fumetto in accento, allineato a destra, senza avatar.
    User,
    /// L'assistente: fumetto su `surface` con ombra, avatar a sinistra.
    Assistant,
}

/// Messaggio di una chat: il contenuto è fatto di figli arbitrari (testo, formule, blocchi come `FigureCard`, `Pill`
/// di fonte), messi in colonna nel fumetto; `Pill`, `Button` e `IconButton` restano di larghezza naturale. Sotto il fumetto possono stare le azioni (copia, voto, rigenera).
#[derive(IntoElement)]
pub struct ChatMessage {
    id: ElementId,
    role: ChatRole,
    avatar: Option<SharedString>,
    typing: bool,
    max_w: Option<Pixels>,
    actions: Vec<AnyElement>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl ChatMessage {
    pub fn new(id: impl Into<ElementId>, role: ChatRole) -> Self {
        let avatar = (role == ChatRole::Assistant).then(|| "AI".into());
        Self { id: id.into(), role, avatar, typing: false, max_w: None, actions: Vec::new(), style: StyleRefinement::default(), children: Vec::new() }
    }

    pub fn user(id: impl Into<ElementId>) -> Self {
        Self::new(id, ChatRole::User)
    }

    pub fn assistant(id: impl Into<ElementId>) -> Self {
        Self::new(id, ChatRole::Assistant)
    }

    /// Nome o sigla da cui ricavare le iniziali dell'avatar (default «AI» per l'assistente, nessuno per l'utente).
    pub fn avatar(mut self, name: impl Into<SharedString>) -> Self {
        self.avatar = Some(name.into());
        self
    }

    /// Mostra i tre puntini «sta scrivendo» in coda al contenuto (fermi con il movimento ridotto).
    pub fn typing(mut self, typing: bool) -> Self {
        self.typing = typing;
        self
    }

    /// Larghezza massima del messaggio (avatar compreso); default 760 px.
    pub fn max_width(mut self, w: Pixels) -> Self {
        self.max_w = Some(w);
        self
    }

    /// Azione sotto il fumetto (di solito un `IconButton`); ripetibile.
    pub fn action(mut self, a: impl IntoElement) -> Self {
        self.actions.push(a.into_any_element());
        self
    }
}

impl Styled for ChatMessage {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Pill, Button e IconButton hanno larghezza naturale anche dentro la bolla, che è una colonna con align stretch: li
/// avvolge una riga flex. Il tipo si riconosce da `type_name` (`child` non conosce il tipo: `items_start` sulla colonna
/// restringerebbe anche formule e `FigureCard`, che devono riempire la riga).
fn compact<E>() -> bool {
    use std::any::type_name;
    let name = type_name::<E>();
    name == type_name::<Pill>() || name == type_name::<Button>() || name == type_name::<IconButton>()
}

fn slot<E: IntoElement>(child: E) -> AnyElement {
    if compact::<E>() { div().flex().child(child).into_any_element() } else { child.into_any_element() }
}

impl ParentElement for ChatMessage {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }

    fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(slot(child));
        self
    }

    fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children.extend(children.into_iter().map(slot));
        self
    }
}

fn dots(id: &ElementId, cx: &App) -> Div {
    let k = *Kosmos::get(cx);
    let sp = k.theme.space;
    let (p, m) = (*k.palette(), k.theme.motion);
    div().flex().items_center().gap(sp.s1).py(sp.s1).children((0..3).map(|i| {
        div().size(sp.s1_5).rounded_full().bg(p.fg3).with_animation(
            ElementId::NamedInteger(format!("{id}-dot").into(), i),
            m.animation(m.slow * 4, Easing::EaseInOut).repeat(),
            move |d, t| d.opacity(0.25 + 0.75 * (std::f32::consts::TAU * (t - i as f32 / 4.)).sin().max(0.)),
        )
    }))
}

impl RenderOnce for ChatMessage {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let me = self.role == ChatRole::User;
        let bubble = div().flex().flex_col().gap(sp.s2).px(sp.s4).py(sp.s3).rounded(s.r_xl).min_w_0().map(|b| {
            if me {
                b.bg(p.accent).text_color(p.on_accent).rounded_br(s.r_sm)
            } else {
                b.bg(p.surface).text_color(p.fg).rounded_tl(s.r_sm).shadow(p.shadow(Elevation::Card, s.card_shadow))
            }
        });
        let typing = self.typing.then(|| dots(&self.id, cx));
        let bubble = bubble.children(self.children).children(typing);
        let column = div()
            .flex()
            .flex_col()
            .gap(sp.s1)
            .min_w_0()
            .map(|d| if me { d.items_end() } else { d.flex_1() })
            .child(bubble)
            .when(!self.actions.is_empty(), |d| d.child(div().flex().items_center().gap(sp.s0_5).children(self.actions)));
        let mut el = div()
            .id(self.id)
            .flex()
            .gap(sp.s2_5)
            .min_w_0()
            .max_w(self.max_w.unwrap_or(s.bp_lg))
            .when(me, |d| d.ml_auto())
            .children(self.avatar.map(|a| div().flex_none().child(Avatar::new(a).size(s.control_h_sm))))
            .child(column);
        el.style().refine(&self.style);
        el
    }
}
