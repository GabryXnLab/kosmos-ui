//! Tocco: fisica del dito, trascinamento su un asse e contenitori che si trascinano (richiesta di Pneuma, 2026-12-24).
//!
//! Tre livelli, ognuno usabile da solo: [`physics`] (numeri e `Instant` del chiamante, niente GPUI), [`AxisDrag`] (il
//! controllore: preso, trascinato, lasciato, o guidato da un numero esterno) e [`DragLayer`] (gli eventi di GPUI, dito e
//! mouse). I componenti li compongono e hanno sempre un controllo equivalente per tastiera e accessibilità.

mod bottom_sheet;
mod color_swatch;
mod drag;
mod hue_track;
pub mod home;
mod image_viewer;
mod layer;
mod pad_key;
mod page_view;
pub mod physics;
mod select_tile;
mod slider_finger;
mod pull_to_refresh;
mod swipe_row;
pub mod keyboard;
pub mod notification;
pub mod quick_toggle;

pub use bottom_sheet::BottomSheet;
pub use color_swatch::ColorSwatch;
pub use drag::AxisDrag;
pub use home::{ActivityPill, Backdrop, Glass, GlassSurface, HomeDock, HomeDockMetrics, SearchPill, Wallpaper};
pub use home::{AppGrid, AppIcon, AppMetrics};
pub use home::LockClock;
pub use home::{PinDots, PinPad};
pub use home::RoundButton;
pub use home::NotificationCard;
pub use image_viewer::{ImageViewer, ImageViewerEvent};
pub use layer::{DragLayer, DragStart, DragState, drag_frame, drag_state};
pub use pad_key::{PadKey, PadTone};
pub use page_view::PageView;
pub use pull_to_refresh::PullToRefresh;
pub use select_tile::SelectTile;
pub use swipe_row::{SwipeAction, SwipeRow};
pub use keyboard::TouchKeyboard;
pub use notification::{Notification, NotificationAction};
pub use quick_toggle::{QuickToggle, ToggleState, TouchSlider};

pub use crate::tokens::MIN_TARGET;
