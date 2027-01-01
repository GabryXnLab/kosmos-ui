//! Pezzi di una home di sistema: lo sfondo e le superfici traslucide che vi poggiano (richiesta di Pneuma, 2026-12-24).

mod activity;
mod app_grid;
mod app_icon;
mod dock;
mod glass;
mod later;
mod lock_clock;
mod notification_card;
mod pin_pad;
mod raster;
mod round_button;
mod search;
mod wallpaper;

pub use crate::tokens::{AppMetrics, Glass, HomeDockMetrics};
pub use activity::ActivityPill;
pub use app_grid::AppGrid;
pub use app_icon::AppIcon;
pub use dock::HomeDock;
pub use glass::GlassSurface;
pub use lock_clock::LockClock;
pub use notification_card::NotificationCard;
pub use pin_pad::{PinDots, PinPad};
pub use round_button::RoundButton;
pub use search::SearchPill;
pub use wallpaper::{Backdrop, Wallpaper};
