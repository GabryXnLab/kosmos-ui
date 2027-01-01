//! Kosmos: design system e componenti GPUI comuni alle app desktop (Athena, Riftgate, Iris).
//! Un'app dà il suo [`Theme`] (un preset di [`presets`] o uno suo) e usa i componenti, che leggono solo i token.

pub mod component_colors;
#[cfg(feature = "dev-tokens")]
pub mod dev_tokens;
pub mod components;
pub mod guard;
pub mod data;
mod fonts;
mod input_insert;
pub mod labels;
pub mod modules;
pub mod overlays;
pub mod inspect;
pub mod instruments;
pub mod panels;
pub mod math_edit;
pub mod plot;
pub mod prelude;
pub mod presets;
mod secret;
pub mod theme;
pub mod touch;
mod system;
mod text_scale;
pub mod tokens;

pub use fonts::register_fonts;
pub use input_insert::input_insert;
pub use labels::{BoardLabels, ChartLabels, CommonLabels, ConfirmLabels, DataViewLabels, FieldLabels, InspectorLabels, KeyboardLabels, Labels, NotificationLabels, QuickToggleLabels, TouchKeyboardLabels, MasterDetailLabels, ObjectListLabels, PaletteLabels, PanelLabels, ShellLabels, TimelineLabels, ToolGridLabels, TransportLabels, VariablesLabels, WorkbenchLabels, set_labels};
pub use system::{SystemOptions, SystemPrefs, follow_window_appearance, install_system};
pub use theme::{Kosmos, Theme, install, install_tokens, set_accessibility, set_dark, window_size};
pub use theme::{set_accent, set_render_profile};
pub use theme::set_theme_fade;
pub use tokens::{RenderProfile, WidthClass};
pub use theme::{ThemeRecipe, ThemeScope, replace_theme};
pub use secret::{WipeOnFree, wipe_input};
pub use tokens::{Oklch, hue_stops};
pub use tokens::{BorderTone, ConsequencesStyle, Controls, DangerStyle, DotHalo, Easing, ErrorStyle, HoverStyle, ListRowStyle, MetricStyle, PageHeaderStyle, ProgressFill, SegmentedStyle, SortCycle, ToastStyle, Elevation, Fonts, Level, Motion, Palette, RadiusStep, Shape, Space, Spacing, StateScale, TypeRole, TypeScale, TypeStyle};
pub use components::*;
pub use data::{Cell, Column, ColumnKind, ColumnSize, DataTable, DataTableEvent, RowActions, RowBackground, RowOptions, Selection, SelectionChanged, StringRows, TableSource, Variable, VariableSelected, VariablesPanel, format_number, format_number_in, sort_order};
pub use instruments::*;
pub use panels::*;
pub use modules::*;
pub use plot::*;
pub use labels::TouchLabels;
pub use touch::{ActivityPill, Backdrop, BottomSheet, Glass, GlassSurface, HomeDock, HomeDockMetrics, PageView, PullToRefresh, SearchPill, SwipeAction, SwipeRow, Wallpaper};
pub use touch::LockClock;
pub use touch::{PinDots, PinPad};
pub use touch::RoundButton;
pub use touch::{PadKey, PadTone};
pub use touch::ColorSwatch;
pub use touch::SelectTile;
pub use touch::NotificationCard;
pub use touch::{ImageViewer, ImageViewerEvent};
