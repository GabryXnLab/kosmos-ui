use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{IconName, IconSource};
use crate::Kosmos;

/// Indicatore di attesa senza fine: un anello che gira di un giro ogni `Motion::spin`. Con il movimento ridotto del
/// sistema resta fermo (fotogramma unico di GPUI). Colore e misura dai token (`fg2` e `Shape::icon`) o scelti con
/// [`Spinner::color`] e [`Spinner::size`]. Dentro un `Button` si usa [`Button::loading`](super::Button::loading).
#[derive(IntoElement)]
pub struct Spinner {
    id: ElementId,
    size: Option<Pixels>,
    color: Option<Hsla>,
}

impl Spinner {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), size: None, color: None }
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.size = Some(size);
        self
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = Kosmos::get(cx);
        svg()
            .path(IconSource::from(IconName::LoaderCircle).path())
            .flex_none()
            .size(self.size.unwrap_or(k.theme.shape.icon))
            .text_color(self.color.unwrap_or(k.palette().fg2))
            .with_animation(self.id, Animation::new(k.theme.motion.spin).repeat(), |s, t| s.with_transformation(Transformation::rotate(percentage(t))))
    }
}
