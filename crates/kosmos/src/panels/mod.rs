//! Menu, popover, pannelli flottanti e staccati, split e schede. L'aspetto di menu e popover viene da gpui-component
//! (già allineato ai token in `component_colors.rs`); qui ci sono i contorni coerenti col tema e le parti pure testabili.

mod detached;
mod anchored;
mod floating;
mod hover_machine;
mod hover_card;
mod context_menu;
mod menu;
#[cfg(test)]
mod menu_tests;
#[cfg(test)]
mod context_menu_tests;
mod menu_entries;
mod popover;
#[cfg(test)]
mod hover_card_tests;
#[cfg(test)]
mod popover_tests;
mod section_nav;
mod split;
mod tabs;

pub use detached::{DetachedRoot, detach_to_window};
pub use floating::{FloatingPanel, clamp_position};
pub use menu::{MenuBuilder, MenuLabel, MenuTrigger, PopupMenu, PopupMenuItem, context_menu, menu_button, menu_button_open, menu_dropdown, menu_item, menu_item_danger, menu_separator};
pub(crate) use context_menu::is_open as context_menu_is_open;
pub use menu_entries::{MenuEntry, MenuItemSpec, menu_from_entries, ordered_entries};
pub use hover_card::HoverCard;
pub use gpui_kit::base::{Align, Placement};
pub use popover::{Popover, PopoverClose};
pub use section_nav::{COMPACT_BELOW, SectionItem, SectionNav, SectionSelected};
pub use split::{Split, clamp_pixels, clamp_split};
pub(crate) use split::clamp_room;
pub use tabs::Tabs;

use gpui_kit::prelude::*;
use gpui_kit::*;

/// Vista invisibile che GPUI chiede come «fantasma» di un trascinamento: qui il movimento lo disegna il pannello stesso.
pub(crate) struct DragGhost;

impl Render for DragGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_0()
    }
}
