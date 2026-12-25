# RENDERER.md — decisione sul renderer (ADR, voce S-13, 2026-11-23)

**Stato: deciso.** Esito misto: **strada A** (`kosmos::fx`) per tutto ciò che è statico, **strada B solo via upstream
e su GPUI Fast**, nessun fork di `gpui-pre` in F2, **strada C** (Rune) resta il riferimento da cui copiare. Non è la
strada C per tutta la libreria: l'autopilota prosegue senza chiedere (`docs/PIANO.md` §Strategia per il renderer).

**Aggiornamento del 2026-12-23** (letto, non provato; fonti in `docs/analisi-2026-12-23/gpui.md` e `rune-web.md`). La decisione regge, ma
quattro fatti sotto sono superati e li riscrive la voce R-08 con le misure:
- dal 2026-12-24 (B-04) Kosmos usa `gpui-kit =1.1.0` con la GPUI ufficiale `gpui 0.3.0`: file e righe citati sotto sono riletti lì; misure, ricambio
  dei file e patch degli spike restano quelli di `gpui-pre` 0.3.7-0.3.14, e una patch va riscritta per `gpui`;
- la sfocatura di sfondo per elemento è riaperta a monte (gpui#374, favorevole un membro, nessuna PR);
- GPUI Fast ha una texture condivisa senza copia su Linux, ma non opacità di gruppo né sfocatura: la premessa di R-08 cambia;
- di «Perché non C» sono caduti tre motivi (patch da copiare, IME tramite winit, accessibilità non provata): Rune regge un'app vera dal
  2026-12-17. Restano nessuna versione, nessuna PR accettata, nessuna convivenza con GPUI, riscrittura intera.

Criteri: quelli di `docs/PIANO.md` §Strategia, non riaperti. Evidenze in `docs/f0/`: `SPIKE-A.md` (S-10),
`SPIKE-B.md` (S-11, fork sul ramo `wt/s11`: copia intatta 36aff0b, patch 7aabcea), `SPIKE-C.md` (S-12), `S-02.md`
(allora `gpui-kit =0.11.0`, `gpui-pre 0.3.14`), `docs/analisi-2026-11-23/stack.md` §1, §2, §5. Dove questa pagina dice
«letto, non provato» il fatto viene dal sorgente di `gpui 0.3.0` nel registro di cargo, senza una build.

## Decisione per limite

| Limite | Strada | Misura che la giustifica | Voce |
|---|---|---|---|
| Gradienti radiali e conici | **A** | Statici: carta 400×240 radiale 1,7 ms, conico 4,4 ms (2x: 6,9 e 17,8); a regime **+0,01 ms** per fotogramma contro il tetto di 1 ms. B funziona (95 righe su Linux) ma dà due sole fermate, 3 hunk su 4 dello shader non entrano in 0.3.7, Metal e HLSL non sono scritti: resta proposta upstream | R-04, R-05, R-13 |
| Gradienti animati (anello che ruota, alone che pulsa) | **A** | L'alone si stira (un'immagine scala gratis). La rotazione usa pochi fotogrammi piccoli pre-generati: ~0,4 ms l'uno per un anello 48×48 a 2x (calcolo da 4,4 ms per 96k pixel, non misurato) | R-05 |
| Rumore, texture, maschere sfumate su decorazioni | **A** | Rumore 3,8 ms, radiale con maschera 2,7 ms per carta a 1x; dithering di ±½ livello che un gradiente GPU a 8 bit non ha | R-04, R-05 |
| Bordi sfumati e luce sul bordo | **nativo + A** | Gradiente lineare e ombra interna ci sono già; il bordo radiale o conico è un anello SDF di `fx` (stessi costi delle maschere) | R-05 |
| Ombre interne | **nativo** | `BoxShadow::inset` (`gpui/src/style.rs:359`), `paint_inset_shadows` (`window.rs:5400`): nessuna strada da aprire, si espongono dai token | R-05 |
| Sfocatura di sfondo, **sfondo noto** (vetro su sfondo di scena e decorazioni) | **A** | Box×3 a σ=18: 3,6 ms per carta (2x: 18,9), indistinguibile dalla gaussiana vera che costa 28,7 e 215 ms: quella è esclusa. `Window::paint_image(bounds, image_bounds, corner_radii, …)` ritaglia un'immagine più grande con angoli arrotondati (letto, non provato): una sola copia sfocata dello sfondo, le carte ne mostrano il ritaglio, niente rigenerazione quando scorrono | R-06 |
| Sfocatura di sfondo, **contenuto vivo** (overlay su liste, barre su contenuto che scorre) | **B, non come fork di `gpui-pre`**: prova sugli strati di GPUI Fast | Fork: 550-650 righe ×3 backend in `wgpu_renderer.rs` (35% cambiato in 7 settimane) e `scene.rs` (66%); PR zed #63780 chiusa: il criterio di manutenzione di B non è soddisfatto. A non può: `render_to_image` esiste solo con `test-support` e su Linux non è implementato (`platform.rs:1552`). Rune lo fa (5 sfocature = 0,35 ms di CPU, tetto di 4 per fotogramma) ma non convive con GPUI. Finché la prova non passa: velo `float` con grana e luce di bordo | R-08; ripiego in R-06 |
| Opacità di gruppo | **B su GPUI Fast** (stessa prova); intanto calcolata in Kosmos | Fork: 400-500 righe ×3 negli stessi file instabili. Sugli strati di GPUI Fast ~150 righe (ipotesi di SPIKE-B). Gli stati fissi (disabilitato, attenuato) non hanno bisogno del renderer: colori derivati di P-03. Le dissolvenze restano per primitiva, con l'errore misurato | R-08, R-09 |
| Maschera sfumata su contenuto vivo (bordi di scorrimento) | **nativo** (emulazione) | Velo a gradiente lineare del colore del livello sotto: è già in P-09. La maschera alfa vera è la stessa primitiva dell'opacità di gruppo | P-09 (F1), R-08 |
| Spaziatura fra lettere (tracking) | **A, variante geometrica**: i glifi li posa Kosmos; ripiego B | `Window::paint_glyph` (`window.rs:5672`) e `ShapedGlyph::position` sono pubblici (letto, non provato): nessun fork. B costa 60-90 righe ma in `line_layout.rs` (50% cambiato) e `line_wrapper.rs` (43%) e obbliga ogni app al `[patch.crates-io]` | R-07, R-13 |
| A capo bilanciato | **calcolato in Kosmos** | Nessun limite del renderer: è un algoritmo sopra `shape_line` | P-11 (F1) |
| Intestazioni fisse (sticky) | **emulato in Kosmos** | Nessun limite del renderer | P-09 (F1) |
| Animazioni che non rieseguono le viste | **misura prima**, poi ciò che il renderer dà già | Oggi 1,27 ms di CPU per fotogramma, 0 oltre 8 ms (`docs/MISURE.md` K-05, release); Rune con il suo albero di render separato sta a 1,36 ms: parità, non guadagno. GPUI anima gli SVG senza rieseguire la vista (`paint_animated_svg`, interna: `pub(crate)` in 0.3.0) | R-10 |
| Renderer intero | **C no** | Vedi sotto | F4 |

Sfocatura della **finestra** (il desktop dietro): c'è già su Wayland (`ext-background-effect`), non è un limite per
elemento e non ha voci in F2.

### Perché non C

Rune supera lo spike sulla resa: 3,41% di pixel diversi da Chromium con sfocatura e gradienti, ~1,36 ms di CPU per
fotogramma contro 1,27 di GPUI, metà Dashboard in 282 righe. Non supera il criterio fissato: IME solo tramite
winit (incompleto per il suo stesso PLAN, non provato), accessibilità dichiarata in modo contraddittorio e non provata,
liste virtualizzate solo verticali e non misurate, Wayland con limiti, API senza versioni (si fissa una rev di `dev`,
patch di winit, sctk-adwaita, parley_engine, wgpu-hal e accesskit da copiare in ogni app, PR non accettate). Soprattutto
**non convive con GPUI nella stessa finestra**: adottarlo vuol dire riscrivere 274 file e 45k righe e perdere
`gpui-component`. Da Rune si copiano le idee: primitiva `Backdrop` con un tetto di sfocature per fotogramma, opacità di
gruppo come strato, cattura headless deterministica.

## `kosmos-core`

Nome e posto: **`kosmos-core`**, `crates/kosmos-core`, stessa versione del workspace. **Nessuna dipendenza da GPUI,
nemmeno opzionale**; solo `std`, più `toml` opzionale per leggere e scrivere i token (`dev-tokens`). Regola di confine:
un modulo sta in `kosmos-core` se compila senza `gpui-kit` e non disegna.

| In `kosmos-core` | Resta in `kosmos` |
|---|---|
| Tipi propri `Color` (HSLA `f32`) e `Px`, `#[repr(C)]` con gli stessi campi di `Hsla` e `Pixels` | Conversione verso i tipi di GPUI (un trait in `kosmos`: la regola degli orfani vieta `From` fra due tipi esterni) |
| Token (`Palette`, `Shape`, `Motion`, `TypeScale`, `Controls`, la scala `Space` di P-02), preset `athena` e `riftgate_mono`, test di contrasto | `Theme`, `Kosmos::get(cx)`, `install`, `component_colors.rs`, registrazione dei font |
| `Labels` e le sue strutture (testi come `&'static str` o `Arc<str>`) | `set_labels` e il `Global` che le tiene |
| Logica pura già senza GPUI: oggi 61 file e 8.678 righe con i test (`Flattener` e albero, `NetGraph`, geometria dei grafici, `decimate`, `ticks`, calendario `date`/`geom`, modello di `math_edit`, `fuzzy`, `hover_machine`, `motion_math`, ordinamento, selezione e formato dei dati, storia, logica di `tool_bar`, `tour`, `canvas_workspace`) | Tutto ciò che implementa `Render`, `RenderOnce` o `Element`; misura del testo (`math_edit/text_measure.rs`); `paint` |
| Rasterizzatori di `fx` (gradienti, rumore, maschere SDF, sfocatura box×3, conversione in BGRA8): pixel in, pixel fuori, provabili senza finestra | `kosmos::fx`: cache per chiave, generazione fuori dal thread principale, `RenderImage`, `drop_image`, elementi |

Le app dipendono solo da `kosmos`, che riesporta `kosmos-core` (e in F3 il `prelude`, A-03). I token oggi usano tipi di
GPUI in 123 punti (`Pixels`), 47 (`Hsla`), 27 (`FontWeight`), 4 (`BoxShadow`), 4 (`Animation`). Vincolo per R-02: i
punti d'uso nei componenti non cambiano, `Kosmos::get(cx)` continua a dare loro i tipi di GPUI (il come, per esempio un
tema risolto una volta all'installazione, lo sceglie la voce). Un altro renderer, se mai servirà, è un crate accanto
(`kosmos-<renderer>`) sopra lo stesso `kosmos-core`.

## Patch nostre a GPUI: il criterio, e il fork del renderer non adottato

**Criterio** (proprietario, 2026-12-24; sostituisce il vecchio tetto di righe, che è tolto perché limitante). Una patch nostra si tiene, di
qualunque dimensione, se:
- **serve**: una funzione che ci occorre e che upstream non dà ancora;
- **è provata**: compila e le sue prove sono verdi, comprese quelle contro un sistema vero;
- **è isolata**: facoltativa, in un crate o dietro una feature; chi non la sceglie usa la GPUI pubblicata;
- **dice** a quale versione di GPUI si applica, come si riadatta a una nuova e quando si ritira.

La decisione è nata dalla patch di `gpui_platform_linux` per il tocco su Wayland e il blocco della sessione. Ciò che segue riguarda
il renderer.

In F2 non c'è fork del renderer: nessuna app deve portarsi un `[patch.crates-io]`. Il prototipo dei gradienti resta sul ramo `wt/s11`
come materiale per upstream: **il ramo non si cancella prima di R-13**.

Se una voce dovesse aprirlo (per ora solo il ripiego di R-07), valgono queste regole.

- **Cosa può entrare**: primitive che rispettano il criterio qui sopra, in file a basso ricambio misurato (`color.rs` 0 righe cambiate su
  1070 fra 0.3.7 e 0.3.14, `style.rs` 4 su 1529) o in una sezione isolata dello shader, con la proposta upstream già
  scritta. **Mai** modifiche di struttura a `wgpu_renderer.rs` (35%), `scene.rs` (66%), `window.rs` (24%),
  `shaders.wgsl` (51%), `shaders.metal` (75%), `shaders.hlsl` (61%).
- **Forma**: una serie di patch in un repo dedicato, applicate dallo script di riallineamento sulla copia del registro
  (`copia → git apply → build → scripts/regressione.sh`). Il fork porta lo **stesso numero di versione** del pin di
  `gpui-kit` (`gpui 0.3.0` oggi), altrimenti cargo non lo sostituisce.
- **Ritmo**: Kosmos non segue ogni snapshot settimanale. Sale di `gpui-kit` una volta per fase (S-02 ha fatto quattro
  minori in una voce) e il riallineamento sta nella stessa voce. Misura di SPIKE-B: 30-60 minuti ogni 3-4 settimane per
  una patch piccola. Una primitiva che chiede più di due ore esce dal fork e torna al ripiego.
- **Vincolo delle app**: `[patch.crates-io]` vale solo nel workspace radice, quindi Athena e Riftgate devono copiare la
  sezione con la stessa rev. Per questo Kosmos **deve compilare anche senza fork**: la primitiva nativa sta dietro una
  feature (`renderer-fork`, spenta di default) e ha sempre un ripiego. Un salto di `gpui-kit` non blocca un'app: spegne
  la feature, toglie la patch, continua. Se il fork si apre, la guardia delle app (A-04) controlla che feature e patch
  stiano insieme.
- **Backend**: senza le righe in Metal e HLSL una primitiva nuova su macOS e Windows disegna sbagliato, non degradato
  (SPIKE-B §Rischi). La feature vale solo su Linux finché gli altri shader non sono scritti e provati.
- **GPUI Fast**: è un'altra famiglia di crate (`gpui-fast-*`), una patch di `gpui-pre` non la tocca. Se R-08 passa,
  Kosmos e le app accendono la stessa feature `gpui-fast` di `gpui-kit` e il riallineamento contro zed lo fa Longbridge,
  che le app seguono già. La primitiva nuova si propone a Longbridge; finché non è accolta è una patch di `gpui-fast`
  alle stesse regole di questa sezione (feature spenta di default, ripiego, `[patch]` nelle app).

## Cosa si propone upstream

L'invio è una pubblicazione verso l'esterno: R-13 prepara il materiale, **manda solo dopo la conferma del proprietario**.

| A chi | Cosa | Stato |
|---|---|---|
| zed-industries/zed | `radial_gradient` e `conic_gradient` nativi | Patch pronta su `wt/s11` (95 righe, Linux); mancano Metal e HLSL (~40 righe l'uno, da scrivere senza poterli provare) |
| zed-industries/zed | `letter_spacing` in `TextStyle` | 60-90 righe, indipendente dalla piattaforma; da scrivere in R-13 se R-07 mostra che serve anche a chi non usa Kosmos |
| longbridge/gpui-fast | opacità di gruppo e sfocatura di sfondo sugli strati | Solo se R-08 ne mostra la fattibilità |
| anomalyco/rune | difetto: polilinea chiusa con alfa e cappucci tondi esce a macchie (SPIKE-C) | Segnalazione: le PR non si accettano |

La sfocatura di sfondo per elemento non si ripropone a zed: la PR #63780 con la stessa idea è stata chiusa.

## Conseguenze

- Il traguardo 2 si raggiunge senza cambiare renderer: la pagina «Resa» usa vetro su sfondo di scena, gradienti, rumore,
  maschere e tracking, tutti in Rust sopra `gpui-pre`. `docs/anteprima.html`, il riferimento approvato, usa 5 gradienti
  radiali e 13 `letter-spacing`, nessun `backdrop-filter`.
- Resta **aperto con una strada in prova** ciò che segue il contenuto vivo: sfocatura sotto gli overlay e opacità di
  gruppo vera. Se R-08 non passa la sua soglia, quella voce porta al proprietario «STATO: decisione» con le misure e le
  alternative: fork solo Linux al costo misurato, attesa di upstream, emulazione definitiva.
- Memoria: ogni immagine di `fx` pesa `w × h × 4` byte due volte (RAM e atlante). Lo spike arriva a 29 MiB a 2x per
  finestra intera; R-04 mette un tetto e genera a risoluzione ridotta ciò che è sfocato.
- Mono resta piatto: gli effetti sono token del preset, `riftgate_mono` non ne ha.

## Non provato

Costo sulla GPU (tutte le misure sono CPU su lavapipe); schermo HiDPI vero e Wayland frazionario; trascinamento della
finestra con un window manager; macOS e Windows; `paint_image` con ritaglio e `paint_glyph` per il tracking (letti nel
sorgente); GPUI Fast con Kosmos (nessuna build fatta); la quinta sfocatura di Rune.

## Quando si riapre

- `gpui` upstream acquista una di queste primitive (gradienti, `letter_spacing`, strati fuori schermo): `fx` passa al
  nativo dietro la stessa API, senza cambiare le app.
- Rune pubblica una versione stabile con IME proprio e API a versioni: si rifà lo spike C (già previsto in F4).
- GPUI Fast diventa il default di `gpui-kit` o sparisce: si rilegge R-08.
- Un'app deve uscire su macOS o Windows: le regole del fork sui backend diventano vincolanti prima di accenderlo.
