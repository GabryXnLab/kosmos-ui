# SPIKE-B — strada B, patch del renderer (voce S-11, 2026-11-23)

Base: Kosmos 7db031e, `gpui-kit =0.11.0` → `gpui-pre =0.3.14`. Ramo `wt/s11` (non si unisce a main): fork in
`spikes/gpui-pre-fork/` (copia intatta nel commit 36aff0b, modifiche nel commit successivo), `[patch.crates-io]` nel
`Cargo.toml` della radice, esempio `crates/kosmos/examples/spike_gradienti.rs`.

**Backend Linux**: `gpui-pre-linux` → `gpui-pre-wgpu` (wgpu, shader unico `src/shaders.wgsl`, 1507 righe; niente blade).
macOS usa `gpui-pre-apple/src/shaders.metal` (1354), Windows `gpui-pre-windows/src/shaders.hlsl` (1372): ogni primitiva
negli shader va scritta tre volte (più `shaders_webgl.wgsl` se serve il web). Il renderer wgpu fa **un solo render pass**
direttamente sulla superficie (`wgpu_renderer.rs:1425`, `main_pass`) con un pre-pass di quad opachi a profondità
(`wgpu_renderer.rs:1449`, `opaque_quads`): nessuna texture intermedia.

## Prototipo: gradienti radiali e conici nativi (fatto, funziona su Xvfb + lavapipe)

API aggiunta a `gpui` (fork): `radial_gradient(center, from, to)` (CSS `ellipse farthest-corner at x y`) e
`conic_gradient(angle, center, from, to)` (CSS `conic-gradient(from a at x y)`), con `color_space(Oklab)`, stop con
percentuale (gradini compresi) e dither come il lineare. Nessun cambio di layout del `Background` (`#[repr(C)]` condiviso
con gli shader): due tag nuovi (4, 5), il centro viaggia in `solid.h/solid.s`, l'angolo in `gradient_angle_or_pattern_height`.

| File | Righe |
|---|---|
| `gpui-pre/src/color.rs` (tag, costruttori, Debug, `is_transparent`) | +51 −1 |
| `gpui-pre/src/style.rs:717` (colore del bordo per i gradienti) | +3 −1 |
| `gpui-pre-wgpu/src/shaders.wgsl` (`prepare_background`, `gradient_stops_color`, `case 4u/5u`) | +37 −1 |
| `Cargo.toml` (exclude + patch) | +7 |
| **Totale Linux** | **~95 righe**; stima macOS + Windows: +~40 per shader (non fatto, non provato) |

Catture (1040×640, `scripts/scatta.sh spike_gradienti`): `spike-b/gradienti-scuro.png`, `spike-b/gradienti-chiaro.png`,
`spike-b/gradienti-mono-scuro.png`. Righe: lineare (riferimento), radiali (centro, alone fuori centro, vignetta, gradino),
conici (da 0°, da 90° in Oklab, anello a gradino al 65%, dall'angolo). Geometria verificata a occhio sulla cattura
(gradino del conico al 65% a ~236° dall'alto, atteso 234°). Fotogrammi non misurati (lavapipe non è indicativo).

Build: prima build col fork 1 min 53 s (ricompila `gpui-pre` e tutti i dipendenti: `gpui-pre-linux`, `gpui-kit`, kosmos);
poi 35-45 s per `scatta.sh` dopo il `touch`. Disco: spazio libero da 75 a 71 GB durante la voce (≤ 4 GB, include
eventuale attività di altri processi; la misura diretta nella target di Athena è negata dai permessi). Copia del fork
nel ramo: 9,3 MB.

## Le altre tre primitive: dove si tocca, quanto

| Primitiva | Cosa serve | File:riga da toccare | Stima |
|---|---|---|---|
| **Sfocatura di sfondo per elemento** | primitiva nuova nella scena (`BackdropBlur` + variante di `PrimitiveBatch`); il renderer spezza `main_pass` a ogni batch di sfocatura, copia la superficie (o rende su una texture intermedia, oggi assente), sfoca in 2-4 pass (downsample + gaussiana separabile), ricompone nel rettangolo arrotondato; il pre-pass dei quad opachi va limitato ai quad prima della prima sfocatura, altrimenti la copia contiene ciò che sta sopra | `scene.rs` (~905, accanto a `Shadow`; `batches()`), `window.rs:5112` (`paint_quad`, nuovo `paint_backdrop_blur`), `style.rs:302` (campo di stile), `wgpu_renderer.rs:1425-1560` (pass), pipeline e shader nuovi in `shaders.wgsl` | **550-650 righe** su Linux, ×3 backend; costo per fotogramma: una copia della superficie + pass di sfocatura per ogni elemento sfocato. La PR zed #63780 (stessa idea) è stata chiusa senza merge |
| **Opacità di gruppo** | oggi `opacity` è per primitiva (`window.rs:4640` `with_element_opacity` moltiplica l'alfa di ogni quad e glifo: dove i figli si sovrappongono si vede attraverso). Serve un gruppo nella scena (push/pop), resa del suo intervallo su una texture fuori schermo e composizione come sprite con alfa (`PolychromeSprite.opacity` esiste già, `scene.rs:1155`) | `scene.rs` (gruppo + batch), `window.rs:4640` e `style.rs:302` (`opacity` → gruppo se ha figli), `wgpu_renderer.rs` (texture per gruppo, pool, pass) | **400-500 righe** ×3 backend. Con GPUI Fast: ha già strati rasterizzati in texture e composti come sprite (`gpui-fast-wgpu/src/fast/layers/`, 1725 righe) → stima ~150 righe sopra a quello [ipotesi, non provato] |
| **Spaziatura fra lettere** | niente shader: campo `letter_spacing` in `TextStyle` (`style.rs:438`) passato a `TextRun`/`FontRun` (`text_system.rs:1074`, `line_layout.rs:780`), nella chiave della cache (`line_layout.rs:790`), spostamento dei glifi dopo lo shaping (`line_layout.rs:709`, x += i·spaziatura, larghezza) e nel misuratore dell'a capo (`line_wrapper.rs:550` `width_for_char`) | 5 file del core, indipendente dalla piattaforma | **60-90 righe**; rischio: `line_layout.rs` e `line_wrapper.rs` cambiano molto (tabella sotto) |
| **Gradienti radiali/conici** | fatto (sopra). Più di due stop richiede cambiare `colors: [LinearColorStop; 2]` → layout `repr(C)` di tutti i quad e i path in 3 shader | — | 95 righe fatte; multi-stop +~100 |

## Manutenzione contro gli snapshot settimanali

`gpui-kit` fissa `gpui-pre` a versione esatta, quindi il fork va riallineato a ogni minore di gpui-kit (cadenza
settimanale) e deve mantenere lo stesso numero di versione. Misura: `diff` fra `gpui-pre 0.3.7` e `0.3.14` del registro
(7 snapshot, ~7 settimane):

| File | Righe (0.3.14) | Righe cambiate 0.3.7→0.3.14 |
|---|---|---|
| `gpui-pre/src/color.rs` | 1070 | 0 |
| `gpui-pre/src/style.rs` | 1529 | 4 |
| `gpui-pre-wgpu/src/shaders.wgsl` | 1507 | 771 (sezione `background_color`: 82) |
| `gpui-pre-wgpu/src/wgpu_renderer.rs` | 2890 | 998 |
| `gpui-pre/src/scene.rs` | 1475 | 978 |
| `gpui-pre/src/window.rs` | 11169 | 2730 |
| `gpui-pre/src/text_system/line_layout.rs` | 1074 | 532 |
| `gpui-pre/src/text_system/line_wrapper.rs` | 2068 | 899 |
| `gpui-pre/src/text_system.rs` | 1400 | 419 |
| `gpui-pre-apple/src/shaders.metal` | 1354 | 1019 |
| `gpui-pre-windows/src/shaders.hlsl` | 1372 | 836 |

Prova diretta: la patch dei gradienti applicata a 0.3.7 con `patch --dry-run`: le parti Rust entrano, **3 hunk su 4 dello
shader falliscono** (in quelle settimane la sezione dei gradienti è stata riscritta: preparazione nel vertex shader,
dither). Stima: gradienti e spaziatura ~30-60 min di riallineamento a mano ogni 3-4 settimane (conflitti piccoli e
localizzati); sfocatura e opacità di gruppo toccano `wgpu_renderer.rs`/`scene.rs`, che cambiano per un terzo-due terzi in
7 settimane: riallineamento di ore a ogni snapshot, ×3 backend. Insostenibile per un solo proprietario.

## Verdetto

Strada B sì per primitive piccole e localizzate (gradienti radiali/conici, spaziatura fra lettere: < 100 righe ciascuna),
meglio ancora proposte upstream a zed per azzerare la manutenzione; no per sfocatura di sfondo e opacità di gruppo via
fork (500-650 righe nei file più instabili, ×3 backend): per quelle strada A o gli strati di GPUI Fast.

## Rischi

- `[patch.crates-io]` vale solo nel workspace radice: Athena e Riftgate dovrebbero portare la stessa sezione e lo
  stesso fork (git o path), e il fork deve chiamarsi `0.3.14` come il pin di gpui-kit: ogni salto di gpui-kit blocca le
  app finché il fork non è riallineato.
- macOS e Windows non provati: senza le righe in Metal/HLSL i tag 4 e 5 cadono nel `default` e disegnano il solo
  `solid` (che nel fork contiene il centro, non un colore): su quelle piattaforme il risultato sarebbe sbagliato, non
  degradato. Il web (`shaders_webgl.wgsl`) non ha gradienti affatto.
- La patch ricompila `gpui-pre` e tutti i dipendenti nella target condivisa con Athena (≤ 4 GB in più, misura indiretta).
- Non provati: fotogrammi/ms (lavapipe), clippy sul ramo, path (`fs_path_tile` usa lo stesso `background_color`, quindi
  dovrebbe funzionare anche sui tracciati, non catturato).
