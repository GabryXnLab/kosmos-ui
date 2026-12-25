# Kosmos: an agent catalog of 845 public symbols, all 845 checked against the source by a test, plus a renderer measurement with its method

Reproduce the count with `python3 scripts/catalogo.py --controlla` (exit 0) and
`awk '/^```text/{f=1;next}/^```/{f=0}f&&NF' docs/catalogo/INDICE.md | wc -l` (845), re-run on 2026-12-12; the `catalogo_guard`
test runs the first one. What the test checks: the catalog is regenerated from the sources (signatures, `///` docs, re-exports)
and compared byte for byte, so no entry can name a symbol that does not exist or lag behind the code; it does not prove that
an entry is the right one to use (the compiled examples in `docs/CATALOGO.md` are a separate check). The renderer measurement (a radial gradient computed in Rust and cached: 1.7 ms once, then 0.01 ms per frame, release build, single thread) is declared in `docs/RENDERER.md` and `docs/f0/SPIKE-A.md` with its method and was **not re-verified**
for this README; the table in [What is measured](#what-is-measured) has the command.

> Kosmos is developed in a private repository; this mirror receives one commit per sync, so the history here is short
> on purpose.

A design system and component library for desktop apps written in Rust with [GPUI](https://www.gpui.rs/).
It has its own visual identity (two presets, each in light and dark), and a machine-readable catalog of its
public API (`llms.txt`, checked by a test) so that AI coding agents can build screens with it without guessing.

| Athena, dark | Athena, light |
|---|---|
| ![Athena preset, dark](docs/screenshots/athena-dark.png) | ![Athena preset, light](docs/screenshots/athena-light.png) |
| **Mono preset, dark** | **Charts (Athena, dark)** |
| ![Mono preset, dark](docs/screenshots/mono-dark.png) | ![Area and line charts](docs/screenshots/k06/grafici-athena-scuro.png) |

> Status: **pre-release** (`2.0.0-alpha`), not published on crates.io, API not stable. 
> Kosmos was built by directing AI coding agents; every claim below is backed by a test or a measurement in this repo,
> and the ones that are not are marked. The method and its tools: [turncost](https://github.com/GabryXnLab/turncost).

## Why it exists

Kosmos was extracted from three desktop apps of one author so they would share components, motion and look, and differ only by a *theme* (colour, shape, motion and
font tokens). Two rules follow from that:

- **Views never write style.** Components read colours, radii, shadows and durations from tokens; a guard test
  (`crates/kosmos/tests/it/style_guard.rs`) fails on a literal `rgb(`, `px(N)` spacing or `Duration::from_millis(`
  outside the token files.
- **Agents are first-class users.** A screen is built from three levels (tokens, components, whole-screen modules such
  as `AppShell`, `Page`, `MasterDetail`, `DataView`); there is a compact catalog and compiled screen skeletons.

## How it relates to other GPUI libraries

Kosmos is not a general-purpose GPUI component library and does not try to compete with
[gpui-component](https://github.com/longbridge/gpui-component) (Longbridge), which is more complete in that role.
What it adds is a design system with a fixed identity, plus tooling aimed at agents.

Dependencies, from `Cargo.toml` and `Cargo.lock`: Kosmos does not depend on the `gpui` crate directly. It depends on **one** GPUI
crate, `gpui-kit =1.1.0` (Longbridge, Apache-2.0; features `gpui-pre`, `component`, `assets`, plus `x11` through the default `x11` feature of Kosmos), pinned to an exact version so that apps
and Kosmos resolve the same types. That version fixes the GPUI revision: `gpui-kit` brings in `gpui-component 1.1.0`,
`gpui 0.3.0` (the official release from Zed Industries, Apache-2.0) and `gpui-base`; `gpui-fast` is in the lockfile but not compiled. GPUI is not stable, so
moving to another GPUI means moving `gpui-kit` and re-running the tests. The lockfile has no git sources and no crate of the Zed editor besides the official `gpui` crates; the published forks of third-party libraries (`zed-font-kit`, `zed-scap`, `zed-xim*`) are MIT or MIT OR Apache-2.0 (Zed itself is mostly GPL-3.0). Licences of the 851 packages in `Cargo.lock`, read with `cargo metadata` on 2026-12-24: no GPL-only crate; two are
dual-licensed with a permissive option (`r-efi`, `self_cell`). Kosmos code imports `gpui_kit` almost everywhere and `gpui_component` in one place. Other direct dependencies: `toml` (optional,
hot-reload of tokens in examples) and `image` (dev only). The component colours of `gpui-component` (140 fields) are filled from
Kosmos tokens, field by field; a test fails if one is missing.

## Quickstart

Requirements:

- Rust **1.100.1** (`rust-toolchain.toml` pins it; `rustup` installs it on first use) and a C toolchain.
- Linux with an X11 or Wayland session (applications tested on X11 only; on Wayland, the optional `kosmos-shell` crate is tested against a minimal test compositor). `gpui-kit` always enables Wayland; X11 is the default feature `x11` of
  Kosmos, so an app with `default-features = false` is Wayland-only.
  A Vulkan-capable driver is needed to open a window (Mesa `lavapipe` works for software rendering).
- Tested here only on Linux (aarch64 and x86_64). Windows **compiles** (`x86_64-pc-windows-gnu`, tests run under wine) but has
  never run on real Windows: see `docs/WINDOWS.md` (in Italian). macOS is **not tested**.
- A debug build of the example is large (hundreds of crates, a ~1 GB binary with debug info: see
  `docs/MISURE.md` §S-07); expect minutes on a cold build and several GB of disk.

```bash
git clone <repository-url> kosmos && cd kosmos
cargo run --features examples --example vetrina                      # every component, Athena preset
KOSMOS_THEME=mono KOSMOS_LIGHT=1 cargo run --features examples --example vetrina
KOSMOS_SMOKE_SECS=3 cargo run --features examples --example vetrina  # open, render, exit (smoke test)
```

Headless (no GPU): `scripts/scatta.sh vetrina -o out.png` runs it under Xvfb with Mesa lavapipe
(`VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json`) and saves a screenshot.

Tested from a clean clone: `cargo build --features examples --example vetrina` finished in 41 min on a loaded 16-core aarch64 machine (cold, ~570
crates). Opening the window in that clone with plain `xvfb-run` failed because Mesa picked a hardware Vulkan driver that
was not usable; use the lavapipe setting above or a real GPU. The window itself was run on 2026-12-12 in a development checkout
(not a fresh clone, warm build): `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json KOSMOS_SMOKE_SECS=3 xvfb-run -a -s '-screen 0 1440x900x24' cargo run --features examples --example vetrina`
exited 0 in 7 s, and `scripts/scatta.sh vetrina -o out.png` saved a screenshot (its frame-stability check timed out on the animated
page, the capture is still a full render). A run on a real GPU or on a fresh clone with lavapipe is **not** verified.

Use it from an app: depend on Kosmos by git tag and on the same `gpui-kit = "=1.1.0"`; at start-up call
`gpui_kit::init(cx)`, `kosmos::register_fonts(cx)` and `kosmos::install(presets::athena(), dark, cx)`; start each
screen with `use kosmos::prelude::*;`. The full recipe is in `docs/CATALOGO.md`.

## What is measured

Each number below has its method in the linked file; the machine was a 16-core aarch64 Linux server with other
builds running, so they are indicative.

| Claim | Number | Where / how to reproduce |
|---|---|---|
| Renderer: radial gradient computed in Rust, cached as an image (400x240 card, release, single thread) | 1.7 ms once; +0.01 ms per frame afterwards | `docs/RENDERER.md`, `docs/f0/SPIKE-A.md`; bench `KOSMOS_FX_BENCH=1 cargo run --release --features examples --example fx_spike` |
| Renderer: background blur for a known backdrop (box blur x3, sigma 18, same card) | 3.6 ms once (a true Gaussian: 28.7 ms, rejected) | same |
| Frame cost of the animated "Movement" page (release, software Vulkan, CPU time of layout + prepaint + paint, no GPU raster) | mean 1.27 ms, 0 frames over 8 ms in 164 | `docs/MISURE.md` §K-05; `KOSMOS_FRAME_STATS=1 KOSMOS_MOTION_LOOP=1 KOSMOS_PAGE=Movimento KOSMOS_SMOKE_SECS=8 cargo run --release --features examples --example vetrina` |
| Agent catalog size | 845 public symbols; `docs/catalogo/INDICE.md` is about 24 KB (about 6k tokens) | `python3 scripts/catalogo.py --controlla`; the `catalogo_guard` test fails if the catalog is behind the code |
| A cheap coding agent builds a screen from an 11-line brief | DeepSeek V4.1 Flash: 57 turns, 185 s, about 0.05 USD, 174 lines; Sonnet: 8 calls, 55 s, 115 lines. Both compiled, passed clippy and the style guard, with no serious visual deviation | `docs/MISURE.md` §K4b, screenshots in `docs/screenshots/k4b/` |

Not reproduced for this README: the figures in the table are as recorded in the files above; only the
`--controlla` check and the build in the next section were re-run at the time of writing.

## Limits and negative results

- Only Linux/X11 has been exercised. Release-mode builds of GPUI did not fit on the build server's disk for some
  measurements, which is stated where it happens in `docs/MISURE.md`.
- The renderer has no native per-element background blur, conic/radial gradients or group opacity. Kosmos computes the
  static ones in Rust (`kosmos::fx`); for live content the decision (`docs/RENDERER.md`) is to wait for upstream.
- The first agent run (K4b) exposed real library defects (decimal formatting in `MetricTile`, rows of tiles not filling
  the width, undocumented ids); they are listed in `docs/MISURE.md` and were fixed in the library, not in the brief.
- The agent results are two runs on one brief; they show the catalog is sufficient for that case, not a benchmark.
- Interface texts default to a neutral vocabulary in Italian and English (`src/labels.rs`); the apps set their own.

## Layout of the repository

- `crates/kosmos/`: the library, examples (`vetrina`, `galleria`, `catalogo`, ...) and tests.
- `docs/`: catalog (`CATALOGO.md`, `catalogo/`), screen recipes (`ricette/`), renderer decision (`RENDERER.md`),
  measurements (`MISURE.md`), plan (`PIANO.md`), screenshots (`screenshots/`, `catture/`).
- `llms.txt`: entry point of the catalog for agents.
- `scripts/`: catalog generator, screenshot capture under Xvfb (`scatta.sh`), visual regression, checks.
- `CLAUDE.md`, `scripts/agent/`, `docs/`: working notes and tooling for AI agents. **In Italian**, kept as they are.
  (`handoff/` and `richieste/`, the agents' planning files, live only in the private development repository.)

Checks: `cargo test -j 4`, `cargo clippy --all-targets --features examples -- -D warnings`, `scripts/pubblico.sh` (no personal or
infrastructure data in tracked files).

## Licence

`MIT OR Apache-2.0` as declared in `Cargo.toml` (`LICENSE-MIT`, `LICENSE-APACHE`). Bundled fonts: Geist and
Geist Mono and STIX Two Text under the SIL Open Font License (`crates/kosmos/assets/fonts/OFL.txt`,
`STIX-OFL.txt`). Icons come from Lucide via `gpui-kit-assets` (ISC, see that crate). `gpui-kit`, `gpui-component`
and `gpui-pre` are Apache-2.0.
