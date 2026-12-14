use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::{Kosmos, TypeStyled};

/// Iniziali (max due) di un nome: «Mario Rossi» → «MR».
pub fn initials(name: &str) -> String {
    name.split_whitespace().filter_map(|w| w.chars().next()).take(2).flat_map(char::to_uppercase).collect()
}

/// Cerchio con le iniziali su un gradiente dalla serie 3 all'accento.
#[derive(IntoElement)]
pub struct Avatar {
    name: SharedString,
    size: Option<Pixels>,
}

impl Avatar {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self { name: name.into(), size: None }
    }

    pub fn size(mut self, s: Pixels) -> Self {
        self.size = Some(s);
        self
    }
}

impl RenderOnce for Avatar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s) = (*k.palette(), k.theme.shape);
        let size = self.size.unwrap_or(s.control_h_sm);
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(size)
            .rounded_full()
            .bg(linear_gradient(135., linear_color_stop(p.series(2), 0.), linear_color_stop(p.accent, 1.)))
            .text_color(p.on_accent)
            .text_fit(size * 0.38)
            .font_weight(FontWeight::SEMIBOLD)
            .child(initials(&self.name))
    }
}

#[cfg(test)]
mod tests {
    use super::initials;

    #[test]
    fn two_letters_uppercase() {
        assert_eq!(initials("mario rossi bianchi"), "MR");
        assert_eq!(initials("athena"), "A");
        assert_eq!(initials(""), "");
    }
}
