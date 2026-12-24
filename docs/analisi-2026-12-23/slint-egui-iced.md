# Concorrenti: Slint, egui, Iced (+libcosmic), 2026-12-23

Scala e assi di `CRITERI.md`. Etichette: [V] letto alla fonte, [P] misura pubblicata da altri, [I] inferenza, [N] cercato e non trovato.
Sorgenti letti (clone superficiale): slint `8c40384` (23/12), egui `74e4dac` (17/12), iced `1778a67` (11/12), libcosmic `ea55b48` (23/12). Nessuna build, nessun [M].
Sigle: `SL` = https://github.com/slint-ui/slint, `EG` = https://github.com/emilk/egui, `IC` = https://github.com/iced-rs/iced, `LC` = https://github.com/pop-os/libcosmic,
`GB` = https://github.com/huacnlee/gui-bench (`data/2026-12-16-linux-x64/summary.csv`).

## 0. La misura pubblicata che conta (GB) [P]

Core Ultra 7 270K, iGPU Intel, Arch, compositor headless `fakeland`, 16/12. Slint 1.19.1 (FemtoVG), eframe 0.37.0, iced 0.14.0, **gpui-kit 0.11.0** (la versione di Kosmos).
L'autore del fork lavora in longbridge (gpui-kit): parte interessata, ma qui gpui-kit non esce bene. Accessibilità spenta (`run.json`).
Stessa dashboard; `app` costruisce tutte le righe (30 = 558 elementi, 1000 = 11.228), `list` è virtualizzata.

| Misura | iced | egui | Slint | gpui-kit | Rune |
|---|---|---|---|---|---|
| primo contenuto, 30 righe (ms) | 147 | 174 | 189 | **113** | 140 |
| PSS a riposo, 30 / 1000 righe (MB) | **49 / 70** | 56 / 72 | 73 / 89 | 74 / 148 | 52 / 133 |
| CPU a riposo, 1000 righe (ms/s) | **1,4** | 6,2 | 3,8 | 19,2 | 2,4 |
| hover p95, 1000 righe (ms) | **10,3** | 18,3 | 14,3 | 47,9 | 12,1 |
| tasto p95, 1000 righe (ms) | **13,3** | 25,4 | 13,2 | 32,9 | 21,3 |
| CPU/fotogramma in scroll, 1000 righe (ms) | **1,5** | 8,8 | 5,9 | 11,4 | 5,2 |
| CPU/fotogramma, lista virtuale 1M (ms) | 0,9 | 0,7 | 1,0 | **0,6** | 1,0 |

macOS (M6, 09/12, GB PR #25): binario stripped iced 9,3 MB, egui 11,6, Slint 14,1, GPUI Kit 19,9; memoria Slint 282 MB a 30 righe e **2,6 GB** a 3000 (FemtoVG; iced 73→136).
Altre misure, non confrontabili fra loro: Windows 11, finestra vuota (https://github.com/chrisliebert/native-gui-rs, autore concorrente, data e versioni assenti): binario egui 4,0 MiB, iced 10,3, Slint 11,35; finestra in 137 / 474 / 148 ms.
Lettore musicale Windows, 10/10 (https://www.michaelblaess.de/en/blog/egui-vs-iced/): RAM a riposo egui 72 MB, iced 143; CPU in riproduzione 8% contro 1,9%.

## 1. Novità (rispetto a `analisi-2026-12-10/stack.md`)

- **Slint**: nessuna release dopo 1.19.1 (24/11) [V, SL/releases]. Ma il 10/12 mancavano: `backdrop-blur` (Skia e FemtoVG), ombre interne, `spring`, riduzione movimento (solo Windows/Android), skill nel crate, MCP incorporato nell'app (18 strumenti, `internal/backends/testing/mcp_server.rs`), plugin per Claude Code/Codex/Antigravity/VS Code [V, SL/blob/master/CHANGELOG.md]. Il 10-13/12 aperti difetti a11y: SL/issues/15505, 15532.
- **egui**: 0.38.1 (14/12), solo documentazione [V]. Da 0.35 (25/06): protocollo di ispezione e `egui_mcp`; 0.37: emoji a colori e font di sistema; nel dicembre una serie di issue a11y precise (EG/issues/9084-9086, 9328, 9342).
- **Iced**: ancora 0.14.0 (07/12/2025); 796 commit su master non rilasciati (`widget::transition`, `popover`, `sticky`) [V]. Bozza AccessKit IC/pull/3111 (solo Button e Text) ferma al 10/12; IC/issues/552 aperta.
- **libcosmic**: LC/issues/1569 (aperta oggi): con `a11y` l'albero AT-SPI resta vuoto, Orca non legge nulla [V, segnalazione].

## 2. Voti

| # | Asse | Slint | egui | Iced | Motivo ed evidenza |
|---|---|---|---|---|---|
| 1 | Spaziatura e layout | 2 | 1 | 1,5 | Slint: layout dichiarativi con `padding`/`spacing`, nessuna scala a token [I]. egui: `Style::spacing` globale [I]. Iced: `responsive` (query sul contenitore), `grid`, `table`, nessun token [V, `widget/src`]. **libcosmic 2,5**: scala `space_none…` e densità in `cosmic-theme/src/model/spacing.rs` [V] |
| 2 | Stati e transizioni | 2,5 | 1,5 | 1,5 | Slint: `animate`, `states`, `spring` che conserva la velocità; movimento ridotto non su Linux/macOS [V CHANGELOG]. egui: `animate_bool`/`animate_value_with_time`, `reduce_motion` [N]. Iced 0.14: `Animation` a mano; `transition` solo su master [V] |
| 3 | Focus e tastiera | 2 | 2 | 1 | Slint: `FocusScope`, Tab; MenuBar senza tastiera (SL/issues/15204). egui: Tab e frecce, livello modale, `focused_via` [V]. Iced: nei widget implementano il focus solo `text_input`, `text_editor`, `combo_box` [V, grep `widget/src`]; IC/issues/489 aperta. libcosmic 1,5 (`src/keyboard_nav.rs`) |
| 4 | Accessibilità | 2 | 2 | 0 | Slint: AccessKit, `accessible-live-region` [V]; mancano righe/celle (SL/issues/14965), collapse (15505), elementi scrollati nascosti (15532), ruoli nei menu Linux (14989); costo su liste grandi (3867, 2023, aperta). egui: AccessKit maturo ma radice senza nome per Orca (9328), viewport secondarie senza albero (9342), `Modal` senza nome, heading come label, azioni sul widget sbagliato se cambiano gli id (8917). Iced: nulla in upstream [V]. libcosmic 0,5. **Prove pubblicate e ripetibili con Orca/NVDA: [N] per tutti**; un riassunto di terzi dà Narrator ok per Slint ed egui, no Iced (https://boringcactus.com/2025/04/13/2025-survey-of-rust-gui-libraries.html, apr 2025, non letto integralmente) |
| 5 | Uscite e layout animati | 1 | 1 | 1 | Slint: animazioni di proprietà, nessuna uscita degli elementi `if`/`for` né elemento condiviso [I]. egui: `CollapsingHeader` animato, niente presenza [I]. Iced: a mano con `Animation` [I] |
| 6 | Effetti | 2,5 | 1 | 1 | Slint: `backdrop-blur`, radiale (anche ellisse), conico, ombre esterne e interne, opacità; dipendono dal renderer, maschere e grana [N] [V CHANGELOG]. egui: solo ombra sfumata lineare (`rect_shape.rs:49`), sfocatura di sfondo [N]. Iced: gradienti lineari, radiale «TBD» (`core/src/gradient.rs:7`) [V]. libcosmic 1,5 (sfocatura di finestra/popup, `core.rs:203`) |
| 7 | Componenti dati | 2 | 2,5 | 1,5 | Slint: `ListView` virtuale, `StandardTableView`, date/time picker; grafici e alberi [N]. egui: `egui_extras::Table` virtualizzata, `egui_plot` 0.39, color e date picker, `TextEdit`; alberi solo di terzi [V/I]. Iced: `table`, `text_editor`, `canvas`; **nessuna lista virtuale** (GB/IDIOMS.md) e grafici [N] |
| 8 | Tema | 2 | 2 | 2 | Slint: `Palette.color-scheme` segue il sistema; palette std non ridefinibile (GB/IDIOMS.md) [P]; alto contrasto [N]. egui: chiaro/scuro di sistema, alto contrasto [N] (`memory/theme.rs:67`). Iced: `system::theme_changes`, palette estese derivate [V]; alto contrasto [N]. **libcosmic 3**: alto contrasto, derivazione, accento (`cosmic-theme/src/model/derivation.rs`) |
| 9 | Agenti e documentazione | 3 | 2 | 1 | Slint: skill nel crate, plugin su marketplace, MCP nell'app, `headless`, `slint.dev/llms.txt` 200 (3,5 KB, solo indice; `docs.slint.dev` llms 404) [V]. egui: `egui_inspection` (albero, eventi, cattura, **serve finestra visibile**) + `egui_mcp` esterno (5 stelle, install da git); llms/skill [N]. Iced: docs.rs ed esempi; llms/MCP [N] |
| 10 | Prestazioni | 2,5 | 2 | 3 | §0 [P]. Iced 3 e non 4: numeri di terzi non rifatti da noi e niente lista virtuale. egui ridisegna tutto a ogni fotogramma. Slint ha rendering parziale e software |
| 11 | Memoria e peso | 2 | 3 | 3 | §0 [P]. Slint: «runtime < 300 KiB» (llms.txt) riguarda l'embedded; su desktop è il più pesante dei tre, col caso macOS |
| 12 | Testo | 2,5 | 1,5 | 2 | Slint: parley (bidi, variabili, emoji a colori, `letter-spacing`, `StyledText` selezionabile) [V]; a capo bilanciato [N]. egui: harfrust, variabili, emoji, subpixel binning; **niente bidi** (EG/issues/1016 dal 2021), cursore rotto in arabo/ebraico da 0.35 (8576). Iced: cosmic-text (`Shaping::Auto`); tracking non esposto (grep vuoto) [V] |
| 13 | IME | 2 | 2 | 2 | Slint: preedit disegnato come selezione (SL/issues/15608), ultimo carattere perso al cambio finestra (10861). egui: composizione rifatta in 0.35; Fcitx5 X11 (EG/issues/7975), interruzioni (8813, 9308). Iced: IME dalla 0.14; giapponese Windows (IC/issues/3189) |
| 14 | Scene 3D | 2,5 | 2,5 | 2 | Nessuno ha mesh/glTF/luci proprie: §3. Slint ha gli esempi Bevy nei due versi con glTF [V] |
| 15 | Piattaforme | 3 | 3 | 2,5 | Slint: X11, Wayland, KMS, Windows, macOS, iOS, Android, web, MCU. egui: desktop, web, Android. Iced: desktop, web debole (IME CJK in wasm, IC/issues/2843). libcosmic: di fatto Linux |
| 16 | Prove e strumenti | 3 | 3 | 2,5 | Slint: backend di test (non disegna pixel), `Window::take_snapshot`, headless con MCP, live preview, LSP, editor visuale; API di test «preliminary». egui: `egui_kittest` (query AccessKit + immagini wgpu, `kittest.toml` con soglie), ispezione; ricaricamento [N]. Iced: `Simulator` con `matches_image/hash`, tester `.ice` con registratore (F12), comet, time travel e hot «very experimental» |
| 17 | Maturità | 3 | 2,5 | 1,5 | Slint: 1.x stabile, edizioni, azienda, app vere (LibrePCB, `libs/librepcb/ui`); licenza §4. egui: rotture a ogni minor (~6 settimane), usato da Rerun. Iced: 0.x, 12 mesi senza release; Halloy, Sniffnet, COSMIC |
| | **Totale su 68** | **39,5** | **34,5** | **29** | differenze di 0,5 per asse non significative |

## 3. Come condividono la texture con il 3D (idea da copiare)

| | Meccanismo [V] | Pro / limiti |
|---|---|---|
| egui_wgpu | `CallbackTrait::{prepare, finish_prepare, paint}`: disegna **nella stessa render pass** della UI (`egui-wgpu/src/renderer.rs:88`); oppure `register_native_texture` (Rgba8Unorm) e la si mostra come immagine | zero copie; nella pass della UI niente profondità né MSAA propri se la UI non li ha |
| Iced | `shader::Program` → `Primitive{prepare, draw, render}` + `Pipeline` condivisa per tipo (`wgpu/src/primitive.rs`): `draw` riusa la pass, se torna `false` `render` riceve encoder, `TextureView` e rettangolo di ritaglio | **la forma migliore**: scelta per primitiva fra pass condivisa e pass propria; il widget partecipa a layout ed eventi |
| Slint | `Image::try_from(wgpu::Texture)` (Rgba8Unorm/Srgb, `TEXTURE_BINDING`+`RENDER_ATTACHMENT`, `internal/core/graphics/wgpu_30.rs`), `set_rendering_notifier` per underlay; `examples/bevy/slint-hosts-bevy`: tre texture (front, back, in volo) scambiate via canali, Bevy rende in `ManualTextureView`; `bevy-hosts-slint-gpu`: `render_to_texture` + raycast per i clic | disaccoppia i ritmi di 3D e UI; versione di wgpu fissata da feature `unstable-wgpu-*` |

Per Kosmos (GPUI): `Viewport3d` con contratto alla Iced (prepare/draw/render, ritaglio, risorse per tipo) e, per motori esterni, il triplo buffer di Slint. Licenze: Iced MIT, egui MIT/Apache; l'esempio Slint ha l'intestazione MIT (documentazione ed esempi MIT per `LICENSE.md`; controllare il file).

## 4. Licenza di Slint [V, SL/blob/master/LICENSE.md]

Tre a scelta: **GPLv3** (gratis, app aperte), **Royalty-free 2.0** (gratis per app proprietarie desktop/mobile/web con obbligo di `AboutSlint` o badge; esclusi l'embedded e la ridistribuzione che espone le API), **commerciale** (a pagamento). Documentazione ed esempi MIT.
Per Kosmos: **non copiare codice del runtime** (`internal/`, widget `.slint`); solo idee ed esempi con intestazione MIT. egui MIT/Apache-2.0, Iced MIT, libcosmic MPL-2.0 (copyleft per file).

## 5. Dove uno dei tre è il migliore: metrica e prova per superarlo

Base comune: clonare GB, aggiungere `apps/kosmos` (stessa `apps/shared/dashboard.rs`), `just build && just run --scenarios app,list --frameworks kosmos,iced,egui,slint,gpui-kit --rows 30,300,1000`. Build fuori dalla macchina di sviluppo se serve; `just run` dura ~2 h.

| Asse | Migliore | Traguardo per il 4 | Come si riproduce |
|---|---|---|---|
| 1 | libcosmic | 100% spaziature da scala, ≥ 3 densità, query sul contenitore | grep/guardia sui due sorgenti; stessa schermata a 3 densità senza cambiare viste |
| 2 | Slint | interruzione senza salto di velocità; movimento ridotto su X11/Wayland/Win/mac | test a orologio finto: cambiare bersaglio a metà, campionare la derivata; porting del caso in `.slint` con `spring` |
| 3 | egui/Slint | 100% controlli della dashboard raggiungibili e azionabili da tastiera, focus restituito | script di soli tasti su `fakeland`/Xvfb, contare i controlli raggiunti |
| 4 | Slint/egui | 0 difetti: nome della finestra, righe/celle con indici, modale nominata, tutto il testo letto | stessa dashboard, dump AT-SPI (`scripts/atspi.py`) delle tre app + sessione Orca registrata. Nessuno l'ha pubblicata: chi la pubblica è primo |
| 6 | Slint | blur di sfondo + radiale + conico + ombra interna sullo stesso riquadro, costo in ms | scena identica, cattura e diff contro riferimento; `frame_cost.cpu_ms_per_frame` e `gpu_fence_ms_p95` |
| 7 | egui | tabella 1M righe ordinabile, grafico 1M punti, albero | `list --rows 1000000`: CPU/fotogramma < 0,6 ms, PSS < 58 MB |
| 9 | Slint | stesso compito dato a un agente: meno chiamate e zero API inventate | 5 schermate, stesso modello, Slint+MCP contro Kosmos; contare chiamate, token, errori di compilazione (prova A-09 estesa) |
| 10 | Iced | a 1000 righe: scroll < 1,5 ms CPU/fotogramma, hover p95 < 10 ms, riposo < 1,4 ms/s | GB `app --rows 1000` |
| 11 | Iced (PSS, binario macOS), egui (binario finestra vuota) | PSS < 49 MB (30) e < 70 MB (1000); stripped < 9 MB; primo contenuto < 113 ms | GB `startup` e `idle`; `cargo build --release && strip` della finestra vuota per tutti |
| 12 | Slint | bidi con cursore e selezione corretti, emoji, variabili, tracking, a capo bilanciato | corpus arabo/ebraico/misto/emoji: confronto per immagine e posizioni del cursore |
| 14 | Slint/egui | riquadro 3D glTF con UI sopra: zero copie, ms e MB aggiunti | stesso glTF, Kosmos contro `slint-hosts-bevy` e `egui_wgpu` |
| 16 | egui/Slint | test UI con query semantiche **e** immagine senza display, secondi per 100 test | stessi 20 scenari in `egui_kittest` e in Kosmos, tempo e flakiness su 100 giri |
| 5, 8, 13, 15, 17 | nessuno dei tre spicca | 5: uscita + riordino + elemento condiviso; 8: libcosmic (segue sistema e alto contrasto); 13: matrice IME (Fcitx5, IBus, giapponese Windows); 15, 17: non sono misure da banco | |

## 6. Cosa copiare

1. **MCP dentro l'app** (Slint, solo idea): albero a11y, eventi, cattura, registrazione; `SLINT_BACKEND=headless`. Meglio di un MCP sul catalogo; in egui la versione permissiva (protocollo `egui_inspection`, MIT/Apache) è riusabile.
2. **Test con query AccessKit** (egui, `kittest` https://github.com/rerun-io/kittest, MIT/Apache): un solo albero serve a11y, test e agenti; soglie per piattaforma in un file.
3. **Skill che viaggia nel crate** (Slint, idea): sempre alla versione giusta.
4. **Contratto `Primitive` di Iced** (MIT) e triplo buffer di `slint-hosts-bevy` per il 3D.
5. **GB come banco pubblico** (Apache-2.0 nelle app lette; fork di https://github.com/zortax/gui-bench): aggiungere Kosmos invece di scrivere `fotogrammi.sh` da zero.
6. Scala di spaziatura con densità e derivazione del tema di libcosmic (MPL-2.0: idee, non file).
7. Test `.ice` di Iced: scenari registrati e rieseguibili in testo (MIT).

## 7. Conseguenze per il piano

- Il «primato sulle prestazioni» di Kosmos **non è dato**: GPUI + gpui-kit 0.11 è ultimo fra questi a 1000 righe non virtualizzate (hover 4,7×, scroll 7,6× di Iced) e primo solo nella lista virtuale e nell'avvio con poco contenuto. Serve misurare Kosmos in GB prima di F2: virtualizzazione e `cached` per difetto, effetti con bilancio di ms.
- L'accessibilità è lo spazio libero: nessuno dei tre pubblica una prova con lettore vero e tutti hanno buchi noti; Slint manca di semantica di tabella.
- Su effetti e agenti il riferimento Rust nativo è Slint, non solo Rune.

## 8. Non verificato

- Nessuna build né misura nostra: tutti i numeri sono [P] di una macchina; GB letto solo nel run del 16/12 (egui 0.37, non 0.38), una ripetizione per l'avvio nelle righe viste; non ho controllato che le app disegnino davvero pixel identici.
- Accessibilità: letta da issue e sorgenti, nessun lettore provato; LC/issues/1569 non riprodotta. «Narrator ok» viene da un riassunto di terzi.
- Voti [I] da rivedere per primi: assi 1 e 5 (tutti), 7 (alberi/grafici Slint), 13, 15. Penna e tocco, appunti: non guardati.
- Slint: non ho misurato se `backdrop-blur` funzioni su Vello/software; `egui_mcp` non letto (solo il protocollo); prezzi della licenza commerciale non letti.
- libcosmic: il fork `pop-os/iced` non clonato; i suoi voti sono parziali.
- Rune compare solo come colonna di confronto in §0 (fuori dalla mia famiglia).
