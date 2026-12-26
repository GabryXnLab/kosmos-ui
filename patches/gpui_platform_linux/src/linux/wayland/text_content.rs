//! What the focused text field holds, for `zwp_text_input_v3.set_content_type`.
//!
//! Not part of the published crate: added by Kosmos, under the same Apache-2.0 license (see
//! `patches/README.md` in its repository).
//!
//! [`gpui::TextInputConfiguration`] doesn't say it, and the published crate calls every field
//! normal text: an on-screen keyboard then previews and may learn passwords. Whoever draws a field
//! declares it here. Everything here belongs to the thread that runs the GPUI application.

use std::cell::RefCell;

use gpui::{ElementId, FocusHandle, FocusId, WindowId};
use wayland_protocols::wp::text_input::zv3::client::zwp_text_input_v3::{
    ContentHint, ContentPurpose,
};

/// What a field is for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextPurpose {
    /// Any text.
    #[default]
    Normal,
    /// A number, with sign and decimal separator.
    Number,
    /// An email address.
    Email,
    /// A URL.
    Url,
    /// A password.
    Password,
    /// A password made of digits.
    Pin,
}

/// What an input method is told about a field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextContent {
    /// What the field is for.
    pub purpose: TextPurpose,
    /// The text must not be stored or learned. Always so for passwords and PINs.
    pub sensitive: bool,
}

impl TextContent {
    pub(super) fn to_wayland(self) -> (ContentHint, ContentPurpose) {
        let purpose = match self.purpose {
            TextPurpose::Normal => ContentPurpose::Normal,
            TextPurpose::Number => ContentPurpose::Number,
            TextPurpose::Email => ContentPurpose::Email,
            TextPurpose::Url => ContentPurpose::Url,
            TextPurpose::Password => ContentPurpose::Password,
            TextPurpose::Pin => ContentPurpose::Pin,
        };
        let hint = match self.purpose {
            TextPurpose::Password | TextPurpose::Pin => {
                ContentHint::HiddenText | ContentHint::SensitiveData
            }
            _ if self.sensitive => ContentHint::SensitiveData,
            _ => ContentHint::None,
        };
        (hint, purpose)
    }
}

struct Declared {
    window: WindowId,
    field: ElementId,
    content: TextContent,
}

thread_local! {
    static DECLARED: RefCell<Vec<Declared>> = const { RefCell::new(Vec::new()) };
}

/// Says what `field`, the focused text field of `window`, holds. Call it while rendering the field.
///
/// A window remembers its last declaration, which counts only while that field has the focus: a
/// field that declares nothing is normal text.
pub fn declare(window: WindowId, field: &FocusHandle, content: TextContent) {
    // The only public way from a handle to its `FocusId`.
    let field = ElementId::from(field);
    DECLARED.with_borrow_mut(|declared| {
        declared.retain(|on| on.window != window);
        declared.push(Declared {
            window,
            field,
            content,
        });
    });
}

/// What `field` of `window` holds.
pub(super) fn of(window: WindowId, field: Option<FocusId>) -> TextContent {
    let Some(field) = field.map(ElementId::FocusHandle) else {
        return TextContent::default();
    };
    DECLARED.with_borrow(|declared| {
        declared
            .iter()
            .find(|on| on.window == window && on.field == field)
            .map(|on| on.content)
            .unwrap_or_default()
    })
}

pub(super) fn window_closed(window: WindowId) {
    DECLARED.with_borrow_mut(|declared| declared.retain(|on| on.window != window));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_are_hidden_and_sensitive_without_asking() {
        let secret = ContentHint::HiddenText | ContentHint::SensitiveData;
        for (purpose, sensitive, expected) in [
            (
                TextPurpose::Password,
                false,
                (secret, ContentPurpose::Password),
            ),
            (TextPurpose::Pin, false, (secret, ContentPurpose::Pin)),
            (
                TextPurpose::Normal,
                false,
                (ContentHint::None, ContentPurpose::Normal),
            ),
            (
                TextPurpose::Normal,
                true,
                (ContentHint::SensitiveData, ContentPurpose::Normal),
            ),
            (
                TextPurpose::Number,
                false,
                (ContentHint::None, ContentPurpose::Number),
            ),
            (
                TextPurpose::Email,
                false,
                (ContentHint::None, ContentPurpose::Email),
            ),
            (
                TextPurpose::Url,
                true,
                (ContentHint::SensitiveData, ContentPurpose::Url),
            ),
        ] {
            let content = TextContent { purpose, sensitive };
            assert_eq!(content.to_wayland(), expected, "{content:?}");
        }
    }
}
