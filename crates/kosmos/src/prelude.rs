//! `use kosmos::prelude::*;` basta a una schermata: componenti, moduli, primitive di layout, token, `Labels`, i trait
//! di Kosmos e il sottoinsieme del renderer che una vista nomina (CONTRATTI §C3, misurato da `catene.py --import`).
//!
//! Fuori per scelta, perché sono la porta dello stile: `div`, `h_flex`, `v_flex`, `px`, `rems`, `Styled`, `rgb`,
//! `hsla`, `Hsla`, `Animation`. Chi li usa scrive `use gpui_kit::…` e la guardia lo conta. `Text` è quello di Kosmos.

pub use crate::*;

// Il renderer che una vista nomina (contesto, entità, elementi, eventi, geometria minima).
pub use gpui_kit::prelude::{FluentBuilder, InteractiveElement, IntoElement, ParentElement, Render, RenderOnce, StatefulInteractiveElement, VisualContext};
pub use gpui_kit::{
    Action, AnyElement, AppContext, AnyView, AnyWindowHandle, App, Axis, Bounds, ClickEvent, ClipboardItem, Context, Corners, Div, ElementId, Empty,
    Entity, EventEmitter, FocusHandle, Focusable, FontWeight, Global, KeyDownEvent, Keystroke, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Point, ScrollHandle, ScrollEvent, SharedString, Size, Stateful, Subscription,
    WeakEntity, Window, canvas, img, point, relative, size,
};
// Disegno, liste, immagini e tastiera: i nomi che le viste con canvas, elenchi virtuali e scorciatoie importano.
pub use gpui_kit::{
    Background, Font, FontStyle, Image, ImageFormat, KeyBinding, Keymap, List, ListState, ObjectFit, Path, PathBuilder,
    PathPromptOptions, RenderImage, Scene, StyledText, TextRun, View, fill, list, uniform_list,
};
// Eventi dei campi (`cx.subscribe_in(.., |.., ev: &InputEvent, ..|)`) e `window.close_dialog(cx)` / `open_dialog`, senza `use gpui_kit`.
pub use gpui_kit::component::input::InputEvent;
pub use gpui_kit::component::WindowExt;

// Punto d'estensione: A-02b / integrazione aggiungono qui Layer, Cover, Reel (già in `crate::*` con `modules`) e ciò che
// serve ai loro file; il prelude elenca solo ciò che esiste.
