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

## What a desktop application gets from the copies

Both are optional, taken from the application's **root** workspace, with the same tag or `rev` as `kosmos`:

```toml
[patch.crates-io]
gpui_renderer_wgpu = { git = "<kosmos repository>", rev = "<the same as kosmos>" }
gpui_platform_linux = { git = "<kosmos repository>", rev = "<the same as kosmos>" }
```

They need GPUI 0.3.0 (`gpui-kit =1.1.0`); check with `cargo tree -i <crate>`, which must show the git source.

| Copy | Worth it for a desktop application | Not needed when |
|---|---|---|
| `gpui_renderer_wgpu` | several windows or surfaces (pipelines compiled once, not per window); weak GPUs and GL drivers (cheaper shadows, quads and gradients, opaque pass) | one window on a capable Vulkan GPU: same pixels, gain not measured |
| `gpui_platform_linux` | Wayland touchscreens, on-screen keyboards (`kosmos/text-content`), layer, popup and lock surfaces, `movable` and `session-lock` of `kosmos-shell` | mouse and keyboard only, with ordinary windows |

Measured only on a small GL GPU (Adreno 306); with software Vulkan and GL the copies change no pixel of the gallery.

## The pieces

| Piece | Files | Drop it when |
|---|---|---|
| Wayland touch (`wl_touch`), from zed-industries/gpui#446 | `client.rs` | GPUI Kit pins a GPUI release that contains #446 |
| Touch fixes on top of it: a replaced seat, a window blocked by a dialog mid-touch, release on disconnect | `client.rs`, `window.rs` | upstream has them; check them one by one, #446 alone does not |
| Raw touches of a window (`raw_touch`), for an on-screen keyboard | `raw_touch.rs`, two calls in `window.rs` | GPUI lets an element receive every finger |
| Moving a layer surface after it opens (`layer_margin`), for a surface the user drags | `layer_margin.rs` | GPUI's `Window` sets the margins of an open layer surface and says when they took effect |
| When the finger did it (`raw_touch::event_time`), to time gestures in a busy application | `raw_touch.rs`, `client.rs` | GPUI's touch and mouse events carry the time |
| What the focused field holds (`text_content`): password, PIN, number, email, URL, sensitive data, for on-screen keyboards | `text_content.rs`, `client.rs`, `window.rs` | `gpui::TextInputConfiguration` carries a purpose and the Wayland backend sends it |
| Layer, popup and lock surfaces report server decorations (nothing to draw), so gpui-component's `Root` adds no frame | `window.rs` (`window_decorations`) | upstream stops reporting client decorations for surfaces without a toplevel |
| A surface hidden and shown again on the same output is not redrawn (`Enter`/`Leave`) | `window.rs` (`handle_surface_event`) | upstream redraws there only when the display changes |
| `ext-session-lock-v1` (`session_lock`) | `session_lock.rs`, a few lines in `client.rs` and `window.rs` | GPUI has a lock surface of its own; then `kosmos-shell` switches to it |

`gpui_renderer_wgpu/` is the published `gpui_renderer_wgpu` 0.3.0 (Apache-2.0, same authors) plus
`gpui_renderer_wgpu.patch`, opted in by the same kind of line. Upstream builds shader modules, bind group layouts
and pipelines again for every window; on a GL driver each window then compiles and links every program again. Here
they belong to the `WgpuContext`, keyed by surface format and premultiplied alpha, so they are dropped with it when
the device is lost. The glyph atlas stays per window: its "textures were dropped" flag is consumed by the one
renderer that holds bind groups on them. Drop the copy when upstream shares pipelines between windows.
It also passes a drop shadow's center to the fragment shader instead of reading its record at every pixel, seven
texel fetches where instances live in a texture (GL without storage buffers): six shadows took 390 ms on an Adreno 306, now 40.
Quads get the same cure: bounds, corners, borders and the gradient line travel as flat varyings, and only dashed borders
and patterns still read the record. Rectangles filled by an opaque gradient join the opaque pass, so what they cover is
rejected by the depth test: a settings page went from 268 to 112 ms on the same GPU.
A second round took the settings screen page from 76 to 48 ms (GPU time of one redraw while scrolling): rounded
quads with an opaque background join the opaque pass with their interior; quads that are neither dashed nor patterned
get a fragment program without that code (13 registers against 8: 55 to 48 ms); the other instance records are
decoded texel by texel like quads, and a quad a pass skips reads only what decides it (vertices alone: 19 to 14 ms);
gradients with close stops are converted to linear once per vertex, within one 8-bit level (1.4 ms); the depth buffer
has 16 bits (2.5 ms), so a scene of 32768 quads or more draws none of them opaque.
A border around a transparent background (the outline drawn over a card) rasterizes only its rim, four strips, instead
of shading its whole empty inside; not yet measured on a GPU.
Its test does not run in the Kosmos workspace: `cargo test --lib renderers_of_one_context` from a copy of the
folder with its own `[workspace]`, on a machine with a GPU or a software GL or Vulkan driver.

Without the patch everything else in Kosmos works; a touchscreen does nothing on Wayland, every text field
is normal text to an on-screen keyboard, and the `session-lock`, `raw-touch` and `movable` features of `kosmos-shell` and the
`text-content` feature of `kosmos` do not compile.

An application that patches should also enable `kosmos/text-content`: without it passwords are still declared as
normal text. With it a masked `Field` is a password on its own.

- `scripts/patch-gpui.sh --controlla` checks that each copy is exactly the published crate plus its patch.
- After editing a copy, `scripts/patch-gpui.sh --rigenera` rewrites the patch files.
- On a GPUI upgrade: replace each copy with the new published crate, `git apply --directory=patches/<crate>`
  its patch, update version and sha256 in the script.
