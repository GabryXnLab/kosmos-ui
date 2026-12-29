// Modified copy of gpui_platform_linux 0.3.0 by the GPUI authors (Apache-2.0, see LICENSE-APACHE).
// Changes by Kosmos: Wayland touch (upstream pull request #446), `layer_margin`, `raw_touch`, `session_lock` and
// `text_content`.
#![cfg(any(target_os = "linux", target_os = "freebsd"))]
mod linux;

#[cfg(feature = "wayland")]
pub use linux::{layer_margin, raw_touch, session_lock, text_content};
pub use linux::{current_platform, linux_platform};
