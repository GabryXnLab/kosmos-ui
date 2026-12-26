use gpui_kit::{FocusHandle, Window};

/// A cosa serve un campo di testo: la tastiera a schermo (o un altro metodo di scrittura) sceglie i tasti, e su un segreto
/// non mostra l'anteprima né impara. Su Wayland arriva al compositore con la feature `text-content` (`patches/README.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextPurpose {
    #[default]
    Text,
    /// Numero, anche con segno e decimali.
    Number,
    Email,
    Url,
    /// Password. Un campo mascherato lo è già da sé.
    Password,
    /// Segreto di sole cifre.
    Pin,
}

/// Ciò che si dice di un campo al metodo di scrittura.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct TextContent {
    purpose: TextPurpose,
    sensitive: bool,
}

impl TextContent {
    /// `secret`: il campo è mascherato, o lo tornerà (`Field::revealable` mostra il testo solo per un momento).
    pub(super) fn new(purpose: TextPurpose, sensitive: bool, secret: bool) -> Self {
        let purpose = match purpose {
            TextPurpose::Number if secret => TextPurpose::Pin,
            TextPurpose::Text | TextPurpose::Email | TextPurpose::Url if secret => TextPurpose::Password,
            other => other,
        };
        let content = Self { purpose, sensitive };
        Self { sensitive: sensitive || content.is_secret(), ..content }
    }

    /// Password o PIN: il valore non esce dal campo, nemmeno verso l'ispettore e nemmeno se mostrato.
    pub(super) fn is_secret(self) -> bool {
        matches!(self.purpose, TextPurpose::Password | TextPurpose::Pin)
    }

    /// Da chiamare a ogni render del campo col fuoco. Senza la feature `text-content` non fa nulla.
    #[cfg(all(target_os = "linux", feature = "text-content"))]
    pub(super) fn declare(self, field: &FocusHandle, window: &Window) {
        use gpui_platform_linux::text_content as platform;
        let purpose = match self.purpose {
            TextPurpose::Text => platform::TextPurpose::Normal,
            TextPurpose::Number => platform::TextPurpose::Number,
            TextPurpose::Email => platform::TextPurpose::Email,
            TextPurpose::Url => platform::TextPurpose::Url,
            TextPurpose::Password => platform::TextPurpose::Password,
            TextPurpose::Pin => platform::TextPurpose::Pin,
        };
        platform::declare(window.window_handle().window_id(), field, platform::TextContent { purpose, sensitive: self.sensitive });
    }

    #[cfg(not(all(target_os = "linux", feature = "text-content")))]
    pub(super) fn declare(self, _: &FocusHandle, _: &Window) {
        let _ = (self.purpose, self.sensitive);
    }
}

#[cfg(test)]
mod tests {
    use super::{TextContent, TextPurpose::*};

    #[test]
    fn a_masked_field_is_a_secret_whatever_the_app_says() {
        for (asked, told) in [(Text, Password), (Email, Password), (Url, Password), (Password, Password), (Number, Pin), (Pin, Pin)] {
            assert_eq!(TextContent::new(asked, false, true), TextContent { purpose: told, sensitive: true }, "{asked:?}");
        }
    }

    #[test]
    fn a_plain_field_keeps_its_purpose_and_only_secrets_are_sensitive() {
        for (asked, sensitive) in [(Text, false), (Number, false), (Email, false), (Url, false), (Password, true), (Pin, true)] {
            assert_eq!(TextContent::new(asked, false, false), TextContent { purpose: asked, sensitive }, "{asked:?}");
        }
        assert_eq!(TextContent::new(Text, true, false), TextContent { purpose: Text, sensitive: true });
    }
}
