//! Tutti i colori di gpui-component dai token di Kosmos (mappa nata in Riftgate desktop-native, `theme.rs`).
//! Ogni campo è assegnato qui: da gpui-component 0.9 `ThemeColor` è `#[non_exhaustive]` e il letterale completo non
//! compila più, quindi la completezza la controlla il test in fondo (un campo nuovo di un aggiornamento lo fa fallire
//! invece di lasciar passare un colore suo).

use gpui_kit::component::theme::ThemeColor;
use gpui_kit::{Hsla, transparent_black};

use crate::tokens::Palette;

/// I 140 campi di `ThemeColor` di gpui-component assegnati dai token: per le app che impostano da sé il tema (`install_tokens`).
pub fn colors(p: &Palette) -> ThemeColor {
    let soft = |c: Hsla| p.soft(c);
    let accent_soft = p.soft(p.accent);
    let mut c = ThemeColor::default();
    c.accent = p.hover;
    c.accent_foreground = p.fg;
    c.accordion = p.surface;
    c.background = p.bg;
    c.border = p.line_strong;
    c.button = p.raised;
    c.button_active = p.press;
    c.button_foreground = p.fg;
    c.button_hover = p.hover;
    c.button_danger = p.err;
    c.button_danger_active = p.err.opacity(0.8);
    c.button_danger_foreground = p.on_primary;
    c.button_danger_hover = p.err.opacity(0.9);
    c.button_info = p.info;
    c.button_info_active = p.info.opacity(0.8);
    c.button_info_foreground = p.on_primary;
    c.button_info_hover = p.info.opacity(0.9);
    c.button_primary = p.primary;
    c.button_primary_active = p.primary.opacity(0.8);
    c.button_primary_foreground = p.on_primary;
    c.button_primary_hover = p.primary.opacity(0.88);
    c.button_secondary = p.raised;
    c.button_secondary_active = p.press;
    c.button_secondary_foreground = p.fg;
    c.button_secondary_hover = p.hover;
    c.button_success = p.ok;
    c.button_success_active = p.ok.opacity(0.8);
    c.button_success_foreground = p.on_primary;
    c.button_success_hover = p.ok.opacity(0.9);
    c.button_warning = p.warn;
    c.button_warning_active = p.warn.opacity(0.8);
    c.button_warning_foreground = p.on_primary;
    c.button_warning_hover = p.warn.opacity(0.9);
    c.group_box = p.surface;
    c.group_box_foreground = p.fg;
    c.caret = p.fg;
    c.chart_1 = p.accent;
    c.chart_2 = p.info;
    c.chart_3 = p.ok;
    c.chart_4 = p.warn;
    c.chart_5 = p.err;
    c.chart_bullish = p.ok;
    c.chart_bearish = p.err;
    c.chart_grid = p.line;
    c.danger = p.err;
    c.danger_active = p.err.opacity(0.8);
    c.danger_foreground = p.on_primary;
    c.danger_hover = p.err.opacity(0.9);
    c.description_list_label = p.surface;
    c.description_list_label_foreground = p.fg3;
    c.drag_border = p.accent;
    c.drop_target = accent_soft;
    c.foreground = p.fg;
    c.info = p.info;
    c.info_active = p.info.opacity(0.8);
    c.info_foreground = p.on_primary;
    c.info_hover = p.info.opacity(0.9);
    c.input = p.line_strong;
    c.link = p.fg;
    c.link_active = p.fg2;
    c.link_hover = p.fg2;
    c.list = p.bg;
    c.list_active = p.raised;
    c.list_active_border = p.accent;
    c.list_even = p.bg;
    c.list_head = p.bg;
    c.list_hover = p.surface;
    c.list_highlight_foreground = p.accent;
    c.muted = p.raised;
    c.muted_foreground = p.fg3;
    c.popover = p.float;
    c.popover_foreground = p.fg;
    c.primary = p.primary;
    c.primary_active = p.primary.opacity(0.8);
    c.primary_foreground = p.on_primary;
    c.primary_hover = p.primary.opacity(0.88);
    c.progress_bar = p.fg;
    c.ring = p.accent;
    c.scrollbar = transparent_black();
    c.scrollbar_thumb = p.line_strong;
    c.scrollbar_thumb_hover = p.fg3;
    c.secondary = p.raised;
    c.secondary_active = p.press;
    c.secondary_foreground = p.fg;
    c.secondary_hover = p.hover;
    c.selection = accent_soft;
    c.sidebar = p.bg;
    c.sidebar_accent = p.raised;
    c.sidebar_accent_foreground = p.fg;
    c.sidebar_border = p.line;
    c.sidebar_foreground = p.fg2;
    c.sidebar_primary = p.primary;
    c.sidebar_primary_foreground = p.on_primary;
    c.skeleton = p.raised;
    c.slider_bar = p.press;
    c.slider_thumb = p.fg;
    c.success = p.ok;
    c.success_foreground = p.on_primary;
    c.success_hover = p.ok.opacity(0.9);
    c.success_active = p.ok.opacity(0.8);
    c.switch = p.press;
    c.switch_thumb = p.fg;
    c.tab = transparent_black();
    c.tab_active = p.desk;
    c.tab_active_foreground = p.fg;
    c.tab_bar = p.bg;
    c.tab_bar_segmented = p.surface;
    c.tab_foreground = p.fg2;
    c.table = p.bg;
    c.table_active = p.raised;
    c.table_active_border = p.accent;
    c.table_even = p.surface;
    c.table_head = p.bg;
    c.table_head_foreground = p.fg3;
    c.table_foot = p.bg;
    c.table_foot_foreground = p.fg3;
    c.table_hover = p.surface;
    c.table_row_border = p.line;
    c.title_bar = p.bg;
    c.title_bar_border = p.line;
    c.status_bar = p.bg;
    c.status_bar_border = p.line;
    c.warning = p.warn;
    c.warning_active = p.warn.opacity(0.8);
    c.warning_hover = p.warn.opacity(0.9);
    c.warning_foreground = p.on_primary;
    c.overlay = p.scrim;
    c.window_border = p.line_strong;
    // I colori «nominati» servono a tag ed evidenziazioni: finiscono sugli stati.
    c.red = p.err;
    c.red_light = soft(p.err);
    c.green = p.ok;
    c.green_light = soft(p.ok);
    c.blue = p.info;
    c.blue_light = soft(p.info);
    c.yellow = p.warn;
    c.yellow_light = soft(p.warn);
    c.magenta = p.fg2;
    c.magenta_light = soft(p.fg2);
    c.cyan = p.accent;
    c.cyan_light = accent_soft;
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ogni campo di `ThemeColor` (le chiavi della sua forma serializzata) ha un'assegnazione `c.<campo> =` qui sopra.
    #[test]
    fn every_theme_color_field_is_assigned() {
        let src = include_str!("component_colors.rs");
        let toml::Value::Table(fields) = toml::Value::try_from(ThemeColor::default()).expect("ThemeColor serializzabile") else {
            panic!("ThemeColor non è una tabella");
        };
        let missing: Vec<_> = fields.keys().filter(|f| !src.contains(&format!("    c.{f} = "))).collect();
        assert!(missing.is_empty(), "campi di ThemeColor senza token: {missing:?}");
    }
}
