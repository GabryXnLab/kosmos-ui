use std::borrow::Cow;

use gpui_kit::App;

const FONTS: [&[u8]; 6] = [
    include_bytes!("../assets/fonts/Geist-Regular.ttf"),
    include_bytes!("../assets/fonts/Geist-Medium.ttf"),
    include_bytes!("../assets/fonts/Geist-SemiBold.ttf"),
    include_bytes!("../assets/fonts/GeistMono-Regular.ttf"),
    include_bytes!("../assets/fonts/GeistMono-Medium.ttf"),
    include_bytes!("../assets/fonts/STIXTwoText-Italic.ttf"),
];

/// Famiglia del corsivo delle variabili nel campo formula (STIX Two Text, SIL OFL 1.1: `assets/fonts/STIX-OFL.txt`).
pub(crate) const MATH_ITALIC: &str = "STIX Two Text";

/// Registra Geist, Geist Mono e il corsivo STIX Two presso GPUI; da chiamare una volta all'avvio, prima di [`crate::install`].
/// Un errore non blocca l'app (si ripiega sul font di sistema): lo scrive su stderr.
pub fn register_fonts(cx: &mut App) {
    if let Err(e) = cx.text_system().add_fonts(FONTS.iter().map(|f| Cow::Borrowed(*f)).collect()) {
        eprintln!("[font] font non caricati: {e}");
    }
}
