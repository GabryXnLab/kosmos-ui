# Spike C (S-12): renderer alternativo, Rune

Data 2026-11-23, build-server (aarch64, nessuna GPU: lavapipe/Vulkan software), Rune `dev` a
`ff8c5bfa1aa2458219c0a5e91ebc98cb34400e39` (MIT, toolchain 1.99.1). Codice in `spikes/rune/`, fuori dal workspace di
Kosmos. Rune si clona in `spikes/rune/rune-src/` (ignorato da git, comando nel `Cargo.toml`).

**Esito: Rune compila e gira su Xvfb.** La metà superiore della Dashboard (intestazione, hero con due anelli, card
«Riprendi», quattro KPI con sparkline e barra), con i valori del preset athena scuro, tre aure a gradiente radiale e
cinque card con `backdrop_blur(18)`, sta in **282 righe** (183 vista, 40 token, 59 bench) e si scrive al primo
tentativo: 4 errori di compilazione, tutti di nomi (`hex` sta in `rune::color`, `thread_cpu_ms` richiede la feature
`frame-profile`).

## Catture (`spike-c/`)

| File | Cosa |
|---|---|
| `mockup.html` | mockup HTML della stessa metà pagina, con `backdrop-filter: blur(18px)` e `radial-gradient` |
| `rune-headless.png` | `rune-dashboard --snap … --size 1280x800 --scale 1` (headless, stesso renderer) |
| `rune-xvfb.png` | finestra vera su Xvfb + lavapipe, presa con `ffmpeg x11grab` dopo 6 s: identica alla headless |
| `tavola-headless.png` | `scripts/fedelta.py spike-c/mockup.html#fermo spike-c/rune-headless.png` (la colonna dice «cattura GPUI» perché il titolo è fisso nello script: è Rune) |

## Misure

| Misura | Valore |
|---|---|
| Fedeltà contro Chromium (soglia 0,2) | **3,41 % pixel diversi**. Le differenze sono glifi (rasterizzazione e kerning di Geist, il titolo hero un po' più largo in Rune), anelli e bordi dei pulsanti; aure, blur, ombre, gradienti e layout coincidono a occhio |
| Difetto visto | il binario di sfondo degli anelli (polilinea chiusa, colore con alfa, cappucci tondi) esce a macchie: i segmenti sovrapposti sommano l'alfa. In SVG/Chromium è liscio. Da segnalare a Rune o disegnare l'anello con un altro primitivo |
| CPU per fotogramma, release, 1×, stato cambiato a ogni passo (vista + diff + layout + prepare/encode, come il contatore di Kosmos) | runtime **0,84 ms** media (p95 0,92) + encode **0,52 ms** (p95 0,61) = **~1,36 ms**. A 2×: 0,79 + 0,53 ms. Riferimento GPUI (`docs/MISURE.md` K-05, altra pagina, solo layout+paint): 1,27 ms |
| Stesso senza backdrop blur | runtime 0,77 ms + encode **0,17 ms**: i cinque blur costano ~0,35 ms di CPU |
| Muro con GPU compresa (lavapipe, software) | con blur p50 78 ms (1×) / 130 ms (2×); senza blur p50 **19,5 ms**. Su lavapipe il blur domina; su una GPU vera non misurato |
| Finestra su Xvfb, `--native --trace --frames 240` | 223 fotogrammi, intervallo p50 49 ms, p95 65 ms (~20 fps, lavapipe con 5 blur) |
| Primo fotogramma headless | init GPU 561 ms, primo fotogramma 105 ms (rasterizzazione glifi); 1227 istanze, 102 nodi di layout, 671 glifi |
| Build | release da zero ~5 min con `-j 4`; incrementale 5-10 s. Binario 42,7 MB (release, non strippato, tooling incluso) |

## Cosa manca oggi (dal README e dal codice alla rev indicata; non provato qui salvo dove detto)

| Area | Stato in Rune |
|---|---|
| Campi di testo e IME | `text_input` con caret, selezione, undo, appunti; IME preedit **tramite winit**, che il PLAN stesso dichiara incompleto (shell proprie previste in M2). Non provato |
| Accessibilità | AccessKit nella feature di default (AT-SPI su Linux), albero anche in `--tree`. Contraddizione nel README: «Differences from PLAN.md» dice ancora «No AccessKit». Non provato con Orca |
| X11 / Wayland | winit 0.30 patchato: X11 **provato** (Xvfb, finestra e trace); Wayland supportato con limiti dichiarati (niente hide, niente drag di file, overlay non interattivi). Servono `libxkbcommon-x11` e un driver Vulkan |
| Liste virtualizzate | `.virtualize(h)` su growth stack in scroll, solo verticali; indice di altezze a sum-tree; obiettivo 1M righe ≤ 1 ms nel PLAN (non misurato) |
| Effetti | backdrop blur per elemento (max **4** per fotogramma: gli altri disegnano solo il fill; qui le card sono 5, la quinta non è stata verificata a pixel), gradienti lineari e radiali (8 stop), ombre gaussiane, group opacity, blur di sottoalbero. Conici non citati |
| Stabilità dell'API | pre-release, si fissa una rev di `dev`; le PR non si accettano (solo issue); patch obbligatorie di winit, sctk-adwaita, parley_engine, wgpu-hal, accesskit da copiare in ogni app. Nessuna release semver |
| Licenza | MIT (codice preso da Zed: Apache-2.0, in `THIRD_PARTY_NOTICES.md`) |
| Integrazione con Kosmos | nessuna: modello di stato e albero propri (`fn view(&S) -> El`), non convive con GPUI nella stessa finestra. Adottarlo è riscrivere la libreria, non sostituire il renderer |

## Verdetto

Rune regge la metà pagina con fedeltà alta e CPU alla pari di GPUI, e dà oggi ciò che a GPUI manca (backdrop blur,
gradienti radiali, headless deterministico); non è ancora una base per tutta la libreria (IME via winit, API non
stabile, nessuna convivenza con GPUI): resta il riferimento da cui copiare, con una seconda prova possibile su una
superficie isolata.

## Note di metodo

- La target è quella condivisa di Athena, non `spikes/rune/target`: l'hook `guard-bash` vieta target nuove
  (`CARGO_TARGET_DIR` rifiutato). Il binario è `~/repos/athena/target/release/rune-dashboard`.
- `[workspace] exclude = ["rune-src"]` serve: senza, i crate di Rune sotto la cartella diventano membri e
  `edition.workspace` non si risolve.
- Bench: `RUNE_DASH_BENCH=300 [RUNE_DASH_SCALE=2] [RUNE_DASH_NOBLUR=1] rune-dashboard`, macchina con load ~6.
