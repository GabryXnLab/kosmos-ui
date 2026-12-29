# Patched GPUI crates

`gpui_platform_linux/` is the published `gpui_platform_linux` 0.3.0 (Apache-2.0, by the GPUI authors) plus
`gpui_platform_linux.patch`. Kosmos itself never uses it: only an application that needs it opts in, from its
**root** workspace:

```toml
[patch.crates-io]
gpui_platform_linux = { git = "<kosmos repository>", tag = "<the same tag as kosmos>" }
```

The version number is the published one on purpose: with any other, cargo ignores the patch without an error.
Check with `cargo tree -i gpui_platform_linux`, which must show the git source.

| Piece | Files | Drop it when |
|---|---|---|
| Wayland touch (`wl_touch`), from zed-industries/gpui#446 | `client.rs` | GPUI Kit pins a GPUI release that contains #446 |
| Touch fixes on top of it: a replaced seat, a window blocked by a dialog mid-touch, release on disconnect | `client.rs`, `window.rs` | upstream has them; check them one by one, #446 alone does not |
| Raw touches of a window (`raw_touch`), for an on-screen keyboard | `raw_touch.rs`, two calls in `window.rs` | GPUI lets an element receive every finger |
| Moving a layer surface after it opens (`layer_margin`), for a surface the user drags | `layer_margin.rs` | GPUI's `Window` sets the margins of an open layer surface and says when they took effect |
| What the focused field holds (`text_content`): password, PIN, number, email, URL, sensitive data, for on-screen keyboards | `text_content.rs`, `client.rs`, `window.rs` | `gpui::TextInputConfiguration` carries a purpose and the Wayland backend sends it |
| Layer, popup and lock surfaces report server decorations (nothing to draw), so gpui-component's `Root` adds no frame | `window.rs` (`window_decorations`) | upstream stops reporting client decorations for surfaces without a toplevel |
| `ext-session-lock-v1` (`session_lock`) | `session_lock.rs`, a few lines in `client.rs` and `window.rs` | GPUI has a lock surface of its own; then `kosmos-shell` switches to it |

Without the patch everything else in Kosmos works; a touchscreen does nothing on Wayland, every text field
is normal text to an on-screen keyboard, and the `session-lock`, `raw-touch` and `movable` features of `kosmos-shell` and the
`text-content` feature of `kosmos` do not compile.

An application that patches should also enable `kosmos/text-content`: without it passwords are still declared as
normal text. With it a masked `Field` is a password on its own.

- `scripts/patch-gpui.sh --controlla` checks that the copy is exactly the published crate plus the patch.
- After editing the copy, `scripts/patch-gpui.sh --rigenera` rewrites the patch file.
- On a GPUI upgrade: replace the copy with the new published crate, `git apply --directory=patches/gpui_platform_linux`
  the patch, update version and sha256 in the script.
