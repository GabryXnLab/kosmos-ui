# Audit delle «feature passive» di Kosmos rispetto a un web stack moderno

Lettura statica, nessuna compilazione. Percorsi relativi a `crates/kosmos/src/`, salvo diversa indicazione. `GP` = `~/.cargo/registry/src/*/gpui-pre-0.3.7/src`. `GB` = `gpui-base-0.7.0/src`. `GC` = `gpui-component-0.7.0/src`.

Tre fatti cambiano il quadro rispetto a ciò che dicono i doc del repo:
- GPUI 0.3.7 ha AccessKit, `focus_visible`, `tab_index`, `container_query`, molle, `reduce_motion` e ombre inset. Kosmos non usa quasi nulla di tutto questo.
- Nel crate `gpui-base` esistono `Presence` (uscite animate), `focus_trap`, `selectable_text`, `Scrollbar`, `undo_history` e `motion/stagger`. Kosmos non li usa.
- `docs/PIANO.md` e `docs/CATALOGO.md` danno per assenti cose che GPUI ha. Esempi: il «niente sfocatura» in `CLAUDE.md` e le query sul contenitore in `RICERCA-COMUNITA.md` §3.6.

Legenda dello stato: **D** in Kosmos di default; **P** in Kosmos ma opzionale o parziale; **GC** solo da gpui-component, non governato dai token; **Possibile** possibile in GPUI ma assente in Kosmos; **Impossibile** impossibile oggi in GPUI su Linux.

## Tabella A–I

### A. Spaziatura e layout

| Voce | Stato | Evidenza e qualità |
|---|---|---|
| Scala di spaziatura a token | **Possibile** | Nessun tipo `Space`: grep di `enum Space\|struct Space` a zero. Ci sono solo token puntuali: `page_pad`, `gutter`, `r_*` (`tokens/shape.rs:23-45`). I `px(` letterali fuori da `tokens/` sono circa 220 in `components/`, 243 in `modules/`, 32 in `panels/`, 13 in `overlays/`, 13 in `data/`, 224 in `plot/` (in `plot/` è geometria di disegno). `tests/style_guard.rs` vieta solo `rgb(`, `rgba(`, `hsla(` e `Duration::from_millis(`, non `px(`. Esempi: `components/legend_chip.rs:78-90`, `components/kbd.rs:29`, `components/tag_field.rs:147-191`. |
| Stack, cluster, sidebar, switcher | **D** | `modules/flow.rs:10,38,66,106,155` (`Stack`, `Cluster`, `Center`, `Sidebar`, `Switcher`). Mancano `Cover`, `Frame`, `Reel`. |
| Griglia a colonne e breakpoint | **D** | `modules/grid12.rs:151` (`Grid`), breakpoint `bp_sm/md/lg/xl` in `tokens/shape.rs`, valori in `presets/athena.rs:100`. I breakpoint sono mobile-first sul contenitore. |
| Query sul contenitore | **P** | Usa una sonda `canvas` con un fotogramma di ritardo (`modules/measure.rs:10-31`). GPUI ha `container_query` nativo (`GP/elements/container_query.rs`), che Kosmos non usa. `Page` conta ancora dalla finestra (`docs/PIANO.md` §Residui). |
| Auto-fit e wrap | **D** | `CardGrid` e `card_min_w`, `Cluster` con wrap. Non verificato se il calcolo usi la misura del contenitore in ogni modulo. |
| Densità compatta/comoda | **Possibile** | Nessuna occorrenza di `densit` fuori da grafici di rete. Esiste solo `rail_compact` (`Shape::rail_w_compact`) e il tema `mono` come variante densa, non una manopola a runtime. |
| Linea di base e margini ottici | **Possibile** | Nessuna traccia. Non verificato in GPUI (non cercato nel sorgente). |
| Sticky header | **Impossibile** | `grep -ri sticky GP` restituisce zero. Va emulato con un livello sopra lo scroll. |
| Scroll con inerzia | **Non verificato** | Dipende dalla piattaforma. `gpui-base` ha `scroll_bounce.rs`, mai usato da Kosmos. |
| Scrollbar stilizzate | **P** | Kosmos non disegna scrollbar: `Page` fa solo `overflow_y_scroll` (`modules/page.rs:143`, anche `modules/master_detail.rs:230`, `instruments/console.rs:169`), quindi una pagina lunga scorre senza indicatore. `component_colors.rs:91-93` tinge la scrollbar di gpui-component. `Scrollbar` di `gpui-base` esiste con stili propri. |
| Ellissi e line-clamp | **D** | `text_ellipsis` usato in 12 punti, per esempio `plot/chart/beside.rs:67`. GPUI offre `line_clamp` (`GP/styled.rs:145`). Non verificato se Kosmos lo usi. |
| Aspect ratio | **Possibile** | GPUI lo supporta (`GP/styled.rs:477`). Kosmos: zero occorrenze. |
| Portali e z-order | **D** | `deferred(` in 5 punti, `anchored(` in 1, `OverlayRoot` con pila toast e palette (`overlays/host.rs:60-70`). |
| Safe area e inset | **Non verificato** | `Shell` usa `ShellInsets` (`docs/PIANO.md`). Non letto il codice. |

### B. Stati interattivi

| Voce | Stato | Evidenza e qualità |
|---|---|---|
| Hover animato | **P** | `hover_level` (`components/motion.rs:53-69`) con `motion.fast`, in 17 file: `Button`, `IconButton`, `Segmented`, `Checkbox`, `Nav`, `Card`, `ChipGroup` e altri. Restano 34 `.hover(` istantanei, per esempio `components/switch.rs:52`, `panels/tabs.rs:57,69`, `panels/menu.rs:101`, `components/breadcrumb.rs:136`, `modules/calendar/month.rs:70`, `components/tag_field.rs:180`. |
| Pressed | **P** | `press_level` solo in `Button` (`components/button.rs:144`). Nessuno scale-down, e il motivo è dichiarato in `components/motion.rs:73-75`. Gli altri controlli non hanno stato pressed. |
| Focus visibile con anello | **P** | `focus_ring` solo per i campi (`components/field.rs:21`, `components/tag_field.rs:206`, `math_edit/field_view.rs:192`). `Button`, `IconButton`, `Switch`, `Checkbox`, `Segmented`, `Slider`, `Tabs`, `ListRow` non hanno né anello né `tab_index`: grep di `tab_stop\|tab_index\|focus_visible` a zero. Il focus da tastiera non raggiunge i controlli propri. |
| Disabled | **D** | Opacità 0,45 e testo `fg3`. `Button` al `button.rs:121`, `Switch` a `switch.rs:50`. |
| Selected | **D** | `ListRow.selected`, `Segmented`, `Nav.active`. |
| Loading | **Possibile** | `Button` non ha stato `loading` (nessuna occorrenza in `button.rs`). Esiste `Skeleton` come segnaposto, non uno spinner. gpui-component ha `spinner.rs`, non usato. |
| Transizione fra stati | **P** | Colori via `mix` con token `fast` e `EaseOut`. Nessuna transizione di ombra o scala. Hover di `Switch`, `Tabs`, `Menu` e `Calendar` istantanei. |
| Cursori | **D** | `cursor_pointer` in decine di punti, `cursor_col_resize`/`row_resize`, `cursor_grab`, `cursor_text`, `cursor_crosshair`. Non verificata la coerenza su ogni controllo cliccabile. |
| Area minima di clic | **Non verificato** | Nessun test. `IconButton` usa `control_h`. |
| Ripple | **Possibile** | Assente. Sostituito dal colore di pressione. |

### C. Movimento

| Voce | Stato | Evidenza e qualità |
|---|---|---|
| Curve e durate a token | **D** | `Motion.{fast,base,slow,toast,hover_open,hover_close,stagger,enter_dy,spring_bounce}` e `Easing::{EaseOut,EaseInOut,Spring}` (`tokens/motion.rs:7-90`). `style_guard` vieta `Duration::from_millis` fuori dai token. |
| Molle | **P** | `Easing::Spring` è un «back out» con sovraelongazione del ~6% (`tokens/motion.rs:29-34`). `motion_math::spring` è analitica (`components/motion_math.rs:37`). GPUI ha `SpringAnimation` nativa e interrompibile (`GP/elements/animation.rs:172,590`), non usata. |
| Ingresso | **D** | `Stagger` (`components/enter.rs`), `with_animation` in `toast.rs`, `palette.rs`, `fullscreen.rs`, `flip_card.rs`. |
| Uscita | **P** | Solo `Fullscreen` ha `closing` (`overlays/fullscreen.rs:40,100`). Toast: `dismiss_toast` rimuove subito (`overlays/toast.rs:72-75`). Palette: `close_palette` fa `take()` subito (`overlays/host.rs:47`). Popover: stato non verificato. Dialog e sheet arrivano da gpui-component (`GC/dialog/dialog.rs:23,607`: 0,25 s con `cubic_bezier`, non dai token). Esiste `gpui-base::Presence`, non usata. |
| Stagger | **D** | `Stagger::new(id, i)` con tetto `STAGGER_MAX` = 8 (`tokens/motion.rs`). Solo al primo montaggio. |
| Layout animato (riordino, altezza) | **Possibile** | Nessuna animazione di altezza né FLIP: `Accordion` e `Collapsible` hanno zero occorrenze. Il tree espande senza transizione (non verificato). |
| Transizioni di pagina e shared-element | **Possibile** | Assenti. |
| Contatori animati | **D** | `components/count_up.rs`. |
| Skeleton | **P** | Pulsa in opacità, niente shimmer (`components/states.rs:223-229`). gpui-component ha `shimmer.rs`, non usato. `Controls::skeleton_animated` lo spegne in `mono`. |
| Movimento ridotto | **P** | Letto da `cx.reduce_motion()` in 17 punti. Su Linux GPUI non lo imposta dal sistema (nessun `set_reduce_motion` in `gpui-pre-linux`). Kosmos lo imposta solo dall'env `KOSMOS_REDUCED_MOTION` dell'esempio (`examples/vetrina/main.rs:79`). Ogni app deve cablarlo da sé. |
| Interrompibilità | **P** | `Tween::go` riparte dal valore corrente (`components/motion.rs:42-47`) per hover e pressione. Le animazioni `with_animation` (toast, ingresso) non sono interrompibili. |

### D. Luce e profondità

| Voce | Stato | Evidenza e qualità |
|---|---|---|
| Ombre multistrato | **D** | `Palette::shadow` con `Card`, `Float` (2 strati), `Modal` (2 strati), inchiostro ×3,5 sul tema scuro (`tokens/palette.rs:62-90`). |
| Elevazione a livelli | **D** | `desk<bg<surface<raised<float` e `Elevation`. Fuga: `components/badge.rs:167` scrive un `BoxShadow` a mano con `px(3.)` e `0.18` invece di usare un'`Elevation`. |
| Glow e alone colorato | **D** | `Elevation::AccentGlow`, `Palette.glow`, `Palette.aura`. |
| Ombre interne | **Possibile** | GPUI le supporta (`GP/scene.rs:583`). Kosmos: tutti i `BoxShadow` hanno `inset: false` (`tokens/palette.rs:77,86`). |
| Gradienti | **P** | Solo lineari: 10 usi di `linear_gradient`. GPUI ha soltanto `Solid`, `LinearGradient`, `PatternSlash` e `Checkerboard` (`GP/color.rs:745-750`). Radiali e conici sono **impossibili** oggi. |
| Bordi sfumati | **Possibile** | Nessuno (filetto `top_highlight` 1 px a `components/card.rs:150`). |
| Sfocatura backdrop | **Impossibile** | Nessuna API per elemento. C'è `WindowBackgroundAppearance::Blurred` a livello di finestra solo su Wayland con protocollo KDE (`gpui-pre-linux/src/linux/wayland/window.rs:2239`), non su X11. Correggere in `CLAUDE.md` la frase «GPUI su Linux non la offre» in «non per elemento». |
| Trasparenze | **D** | Uso diffuso di `opacity(` e `mix` premoltiplicato (`tokens/mod.rs:42`). |
| Rumore e texture | **Possibile** | Assenti. `Checkerboard` e `PatternSlash` esistono in GPUI e non sono usati. |
| Bordo luminoso al focus | **P** | `focus_ring` solo nei campi (`components/field.rs:21`). |
| Angoli concentrici | **D** | `Shape::inner` (`tokens/shape.rs:64`), usato in `components/card.rs:164`, `components/nav.rs:209`. |
| Clip arrotondato | **Non verificato** | Non cercato nel sorgente di GPUI. |

### E. Tipografia

| Voce | Stato | Evidenza e qualità |
|---|---|---|
| Scala tipografica a token | **D** | `TypeScale` a 8 ruoli con `size`, `line_height`, `weight`, `tracking` (`tokens/type_scale.rs:1-95`), via `type_style`. Rimane un doppione: `shape.text`, `text_sm`, `title`, `display` e `heading` sono «la copia» (`theme.rs:15`). |
| Tracking | **Impossibile** | Il token esiste ma non viene applicato: «GPUI 0.7 non ha spaziatura fra le lettere» (`tokens/type_scale.rs:12`). `grep letter_spacing GP` è vuoto. Il token è documentazione, non resa. |
| Cifre tabulari | **D** | `.tabular()` (`components/text.rs:43`), usato in 23 punti. |
| Feature OpenType | **P** | Usata per `tnum`. `font_features` è in `GP/style.rs:446`. Non verificate altre feature. |
| Troncamento | **D** | Vedi A. |
| A capo bilanciato | **Impossibile** | Nessun `text_wrap`, `balance` o `hyphen` in `GP/styled.rs` e `style.rs`. |
| Selezione del testo nei contenuti | **Possibile** | `Text` non è selezionabile (nessun `Selectable` in `components/text.rs`). `gpui-base` ha `selectable_text.rs` e `text_selection.rs`. Solo i campi e `HoverCard` («selezionabile», `panels/hover_card.rs:51`) lo permettono. |
| Copia | **P** | 4 occorrenze di `clipboard`. Non verificato altrove. |
| Link e markdown | **Possibile** | Nessun `Link`, `TextView` o markdown. gpui-component ha `link.rs` e `text/`. |
| Evidenziazione ricerca | **D** | `MarkedText` e `RegionHighlight` (CATALOGO). |
| Font di ripiego | **Non verificato** | Solo Geist e Geist Mono incorporati (`fonts.rs`). |
| Resa non HiDPI | **Non verificato** | `GP` espone `TextRenderingMode` (`app.rs:822`) e il backend Linux ha `set_subpixel_layout` (`x11/window.rs:774`). Nessuna misura in Kosmos. |

### F. Input e accessibilità

| Voce | Stato | Evidenza e qualità |
|---|---|---|
| Ordine di tab | **Possibile** | Nessun `tab_index`/`tab_stop`. Funziona solo dove un componente prende un `FocusHandle` (16 file). |
| Trappola del focus nei dialog | **GC** | I dialog usano la `Root` di gpui-component. Il `focus_trap` è in `GB/focus_trap.rs`, non verificato come attivo. `Popover` gestisce focus dentro e ritorno (`panels/popover.rs`, CATALOGO). |
| Frecce (roving) | **P** | `MasterDetail`, `Tree`, `Palette`, `Calendar`, `ToolGrid` hanno `on_key_down`. `Tabs` e `Segmented` non hanno tastiera (`docs/PIANO.md`: «schede senza tastiera»; `panels/tabs.rs` non ha handler di tasti). |
| Scorciatoie | **D** | `overlays::bind_keys` (Ctrl K), `Kbd`, `Command.shortcut`. |
| Esc | **D** | Dialog, sheet, palette, popover e fullscreen si chiudono con Esc. |
| IME | **GC** | Nei campi da gpui-component. `math_edit` è un editor proprio: IME non verificato. |
| Annulla/ripeti e appunti | **GC** | Campi `Input`/`Textarea` di gpui-component. `math_edit` ha `edit.rs`/`cursor.rs`: undo non verificato. |
| Validazione con messaggi | **D** | `LabeledField.error(s)/warnings` con icona e tono (`components/labeled_field.rs:86-89`). |
| Ruoli e etichette per screen reader | **Possibile** | AccessKit è integrato in GPUI (`GP/_accessibility.rs`, `GP/window/a11y.rs`; dipendenza `accesskit_unix` in `gpui-pre-linux/Cargo.toml:85-89`). `div` ha `.role`, `.aria_label`, `.aria_description` (`GP/elements/div.rs:1304+`) e il `Button` di gpui-component imposta il ruolo (`GC/button/button.rs:765`). Kosmos usa un solo ruolo di accessibilità, `Role::Dialog` (`panels/popover.rs:110`). Gli altri `.role(` nel codice sono `TypeRole` tipografici. Zero `aria_label`. Il `Button` di Kosmos è un `div` senza ruolo, quindi per un lettore di schermo non esiste. |
| Contrasto verificato | **D** | `presets/tests.rs:24-45`: `fg` e `fg2` ≥ 4,5, `fg3` ≥ 3, primario e accento ≥ 4,5, serie su `surface` e `raised`. |
| Alto contrasto | **Possibile** | Nessuna occorrenza di `high_contrast`. |
| Scala del testo utente | **Possibile** | Solo `rem_size` letto in `overlays/dialog_card.rs:90`. Nessuna manopola. |
| RTL | **Possibile** | Nessuna occorrenza. |
| Target touch | **Non verificato** | Non cercato. `control_h` è il solo riferimento. |

### G. Tema

| Voce | Stato | Evidenza e qualità |
|---|---|---|
| Chiaro/scuro e cambio a caldo | **D** | `set_dark(dark, window, cx)` (`theme.rs:60`) e `replace_theme` dei token a caldo. |
| Segue il sistema | **Possibile** | Zero occorrenze di `window_appearance`. GPUI offre `observe_window_appearance` (`GP/window.rs:2210`). L'app deve cablarlo. |
| Colori semantici | **D** | `ok/warn/err/info` più `Tone` (`tokens/palette.rs:42-46`). |
| Scale derivate | **P** | Hover e pressed sono letterali per componente: `p.primary.opacity(0.88)` e `0.72` (`components/button.rs:127-133`), `err.opacity(0.12)`, `0.2`, e `opacity(0.` compare 61 volte nei componenti. Non c'è una scala a passi: la proposta Radix di `RICERCA-COMUNITA.md` §4 non è fatta. `hover` e `press` sono token fissi, non calcolati dall'accento. |
| Temi per app | **D** | Preset `athena` e `riftgate_mono`, `install_tokens` per chi governa gpui-component. |
| Colori dei grafici | **D** | `series: [Hsla; 8]` più test di contrasto. |
| Colori di gpui-component | **D** | `component_colors.rs` scrive i 141 colori come letterale completo. |

### H. Componenti dati per scontati

| Voce | Stato | Evidenza e qualità |
|---|---|---|
| Tooltip con ritardo | **P** | `tooltip(..)` di Kosmos avvolge il `.tooltip` di GPUI, con ritardo fisso a 500 ms (`GP/elements/div.rs:53`), non a token. Il posizionamento è deciso da GPUI. Offset fisso `px(8.)` (`components/tooltip.rs:19`). |
| Popover e menu con flip | **D** | `Positioner::side` di `gpui-base` ribalta (`panels/anchored.rs:18`). Menu da gpui-component. |
| HoverCard | **D** | 700/300 ms da token (`tokens/motion.rs`, `panels/hover_card.rs`). |
| Menu contestuale | **D** | `context_menu` (`panels/menu.rs:126`), `menu_from_entries`. |
| Drag and drop | **P** | Tree (`components/tree/render.rs:68-75,227`), pannelli flottanti, split, three-pane. Nessun riordino generico di liste. Upload da file di sistema (`on_file_drop`, `ExternalPaths`): zero in Kosmos. |
| Ridimensionamento pannelli | **D** | `Split` (`panels/split.rs`), `three_pane_resize.rs`, colonne di `DataTable`. |
| Virtualizzazione | **D** | Tabelle e grafici (vedi lista superiori). |
| Immagini | **Possibile** | Zero `img(`. Nessun segnaposto o stato di errore. |
| SVG e icone | **D** | Lucide via `icon(...)`. |
| Stati vuoto/errore/caricamento | **D** | `EmptyState`, `ErrorState`, `Skeleton`, `SkeletonRows`, `PageState`. `DataView` non disegna l'azione di `PageState::Empty` (`docs/PIANO.md`). |
| Toast | **P** | In pila, max visibili, azione. Nessuna pausa in hover, nessuna uscita, nessun swipe (`overlays/toast.rs`). |
| Formulari | **D** | `LabeledField`, `SettingsForm`, `Param`. |
| Date picker | **Possibile** | Esiste `GC/time/date_picker.rs`, non esposto da Kosmos. Il modulo `calendar/` è una vista agenda, non un picker. |
| Combobox e autocomplete | **P** | `select` con ricerca (`components/select.rs`, GC). `Combobox` esiste in gpui-component, non usato. |
| Upload di file | **Possibile** | Assente. |
| Notifiche di sistema | **Possibile** | Assenti. |
| Altri componenti non wrappati | **Possibile** | Zero usi di `Radio`, `Accordion`, `Pagination`, `Stepper`, `ColorPicker`, `OtpInput`, `NumberInput`, `Spinner`, `Carousel`. |

### I. Strumenti per chi sviluppa

| Voce | Stato | Evidenza e qualità |
|---|---|---|
| Ricarica a caldo | **P** | Token: 173, 216, 494 ms (`docs/MISURE.md` M-02, 500 ms di polling). Codice: 5,3 s di `cargo build` dopo `touch`, 8,2-9,3 s con cattura. Nessun hot-patch del codice. |
| Ispettore degli elementi | **P** | `gpui/inspector` è una feature di `gpui-kit`; CATALOGO e PIANO non dicono se Kosmos l'attiva. Non verificato. |
| Galleria | **D** | `examples/vetrina` (rail con pagine, `KOSMOS_PAGE`), `galleria`, `catalogo`. |
| Test visivi/regressione | **P** | `scripts/scatta.sh` + `scripts/fedelta.py` producono tavole con % di pixel diversi. Il confronto con baseline PNG automatico non c'è: la percentuale è «un indizio» (`CLAUDE.md`). |
| Test d'interazione headless | **P** | `test-support` in dev-dependencies. 26 file in `tests/`, per esempio `navigation_keys.rs`, `palette_ctrl_k.rs`, `page_scroll.rs`. |
| Errori di compilazione | **Non verificato** | `docs/CANONE.md` K-16: «il canone non riduce gli errori di compilazione» (6 e 4 errori in due corse). |

## Le 15 lacune passive più gravi, in ordine di impatto visibile

**Colmabili in Kosmos**

1. **Focus da tastiera e anello su tutti i controlli** (B, F). `Button`, `IconButton`, `Switch`, `Checkbox`, `Segmented`, `Slider`, `Tabs` e `ListRow` non sono raggiungibili con Tab. Servono `tab_index` e `focus_visible` (GPUI: `GP/elements/div.rs:800-823,1289`) riusando `focus_ring` di `components/field.rs:21`. Stima: ~150-250 righe, in `components/` più un helper in `components/field.rs`.
2. **Ruoli e etichette di accessibilità** (F). AccessKit c'è già (`GP/_accessibility.rs`); l'API `.role`/`.aria_label` si usa su ogni controllo e su `Button` (`components/button.rs:160`). Stima: ~200 righe e una guardia di test.
3. **Uscite animate** (C). Toast, palette, popover, dialog e sheet scompaiono di colpo; `gpui-base::Presence` lo risolve. Stima: ~120 righe in `overlays/toast.rs`, `overlays/host.rs`; dialog e sheet dipendono dal codice di gpui-component (`GC/dialog/dialog.rs:607`).
4. **Transizioni mancanti sugli stati** (B). 34 `.hover(` istantanei e un `Switch` con la manopola che salta: portarli a `hover_level` e a un `Tween` della posizione. Stima: ~100 righe, `components/switch.rs`, `panels/tabs.rs`, `panels/menu.rs`.
5. **Scrollbar visibili** (A). `Page`, `MasterDetail` e `Console` scorrono senza indicatore; usare `Scrollbar` di `gpui-base` governata dai token. Stima: ~60 righe in `modules/page.rs` più un `ScrollbarStyles` in `component_colors.rs`.
6. **Scala di spaziatura a token** (A). 500+ `px(` di layout fuori dai token; aggiungere `Space` e vietare `px(` di margine con `style_guard`. Stima: ~80 righe in `tokens/` più un'ondata di sostituzioni.
7. **Seguire sistema chiaro/scuro e movimento ridotto del sistema** (C, G). `observe_window_appearance` (`GP/window.rs:2210`) e un lettore del portale per `set_reduce_motion`. Stima: ~60 righe in `theme.rs`.
8. **Scale di stato derivate** (G). Sostituire gli `opacity(0.88)`, `0.72`, `0.12`, `0.2` sparsi (61 punti) con `Palette::hover_of(c)` e `press_of(c)`. Stima: ~50 righe in `tokens/palette.rs`, più sostituzioni nei componenti.
9. **Selezione, link e markdown nei contenuti** (E). `Text` non selezionabile, nessun `Link`; riuso di `GB/selectable_text.rs` e `GC/link.rs`. Stima: ~150 righe in `components/text.rs`.
10. **Spinner, loading del bottone, shimmer** (B, C). Stima: ~100 righe in `components/button.rs`, `components/states.rs`, con `GC/spinner.rs` e `GC/shimmer.rs`.
11. **Date picker, combobox, upload e stati vuoto di `DataView`** (H). Wrapper di `GC/time/date_picker.rs`, `GC/combobox.rs` e `on_file_drop`. Stima: ~300 righe in `components/`.
12. **Layout animato** (C): collasso/espansione in altezza e riordino di liste. Stima: ~200 righe nuove in `components/`.

**Limiti di GPUI**

13. **Sfocatura dello sfondo per elemento** (D). Nessuna API (`GP/style.rs:377` è solo il `blur_radius` dell'ombra). Unica via: sfocatura dell'intera finestra su Wayland KDE (`gpui-pre-linux/src/linux/wayland/window.rs:2239`).
14. **Tracking, a capo bilanciato, sticky** (E, A). Nessun `letter_spacing` in `GP`, nessun `text_wrap`/`balance`, nessun `sticky` (grep a zero). Il tracking di `TypeScale` non è applicato (`tokens/type_scale.rs:12`).
15. **Gradienti radiali e conici** (D). `BackgroundTag` ha solo `Solid`, `LinearGradient`, `PatternSlash`, `Checkerboard` (`GP/color.rs:745-750`). Le trasformazioni di scala valgono solo per SVG e path, non per i `div` (`components/motion.rs:73-75`).

## Dove Kosmos/GPUI è già superiore al web (con misura)

- **Costo CPU per fotogramma**: pagina Movimento in release, 164 fotogrammi, media 1,27 e 1,30 ms, p95 1,32 e 1,39 ms, 0 fotogrammi oltre 8 ms (`docs/MISURE.md`, K-05 release; Xvfb con lavapipe). Il paragone con un browser non è misurato nel repo.
- **Ridisegno puntuale**: a riposo non si chiedono fotogrammi (`components/motion.rs:57-61`). Con movimento ridotto la pagina Movimento produce 2 fotogrammi in 4 s (`MISURE.md` K-05).
- **Grafici con cache**: path di area e linea 29,0 ms → 0,84 ms per fotogramma, 35× (K-06); `BandChart` a 1e5 punti 19,9 ms di costruzione e 0,55 ms di clone per fotogramma (K-08, build debug); `Sparkline` 1e5 punti 2,6 ms (debug).
- **Strutture di dati**: `Flattener` su 10 000 voci: 0,090 ms mediana a tutto aperto, budget ≤ 1 ms (V-30, release, aarch64).
- **Coerenza garantita dai tipi**: token come campi di `Palette`/`Shape`/`Controls`, `Tone` e `Level` enum, e `style_guard` che vieta `rgb(`, `hsla(`, `Duration::from_millis(` fuori dai token. Un colore sbagliato non compila.
- **Contrasto AA come cancello di test** (`presets/tests.rs:24-45`), che sul web in genere si ferma a un audit esterno.
- **Ciclo di prova**: token a caldo in 173-494 ms; build calda più cattura di una schermata in 3,4-9,3 s (M-01, M-02). I tempi per cambi di codice restano molto sopra un HMR web.
- **Ombre colorate e doppio strato per tema** (`Palette::shadow`), angoli concentrici calcolati (`Shape::inner`), numeri tabulari e `ignoto = «—» in fg3` come regola di tipo.

Non misurati: memoria, avvio, resa del testo su schermi non HiDPI. Non va citato come «superiore» ciò che `docs/MISURE.md` non contiene. Il paint reale su GPU è dichiarato «da fare su desktop-pc» (K-06, K-08).

## Incoerenze interne

- `components/button.rs`: nessun focus (vedi tabella B) e pressed al 100% via `press_level`, mentre `Switch`, `Slider`, `Checkbox` e `Tabs` non hanno `press_level`.
- `components/switch.rs:52`: l'hover è istantaneo (`.hover(...)` di GPUI) e la manopola non scorre (`justify_end` al `:44`).
- `components/slider.rs:37,43,58`: `px(20.)`, `px(3.)`, `px(-7.)`, `px(6.)` scritti a mano. Il cursore non ha hover né focus. `docs/PIANO.md` §Residui di K1 elenca ancora «manca l'anello d'accento del cursore» (non verificato se risolto, il codice ha `border_color(p.accent)` a `:51`).
- `panels/tabs.rs:57,69` e `panels/menu.rs:101`: hover istantaneo nonostante `Motion::fast`.
- `components/badge.rs:167`: ombra scritta nel componente (`BoxShadow`, `px(3.)`, `opacity(0.18)`), che aggira `Palette::shadow` e il principio «nessuna vista ne inventa una» (`tokens/palette.rs:61`).
- `overlays/toast.rs:107`: ingresso con `px(16.)` letterale invece di `Motion::enter_dy`. `overlays/toast.rs:62-69`: timer di scadenza senza pausa in hover, nessuna uscita.
- `components/tooltip.rs:19,23`: offset `px(8.)` e gap `px(8.)` letterali. Ritardo non da token (500 ms di GPUI contro `hover_open` 700 ms di `HoverCard`: due ritardi diversi per lo stesso gesto).
- `components/legend_chip.rs:85,90`: `px(12.5)` come altezza di riga e `px(3.)` come raggio, ignorando `TypeScale` e `Shape`.
- `components/kbd.rs:29,35`: `px(22.)`, `px(7.)`, `px(6.)`, `px(11.5)` letterali accanto a `kbd_pad_*` e `kbd_radius` in `Controls`.
- `tokens/type_scale.rs:12` contro `docs/CATALOGO.md` («Tracking»): il token è definito su 8 ruoli per 2 preset ma nessun componente lo applica.
- `tokens/controls.rs`: ~150 campi `Option` per variante di app. Va contro «API senza manopole» di `docs/PIANO.md` §Obiettivo guida e indica che le differenze fra preset sono scritte come flag (`list_row_hover_instant`, `button_press_dim`, ...) invece di derivare da pochi token.
- `docs/CATALOGO.md:39-41` elenca `Elevation: Flat Card Float Modal` e omette `AccentGlow`. `components/card.rs` e `CLAUDE.md` lo usano.
- `CLAUDE.md` («GPUI su Linux non la offre» per la sfocatura) e `docs/RICERCA-COMUNITA.md` §3.6 («GPUI non espone le query sul contenitore») sono smentiti dal sorgente: vedi `wayland/window.rs:2239` e `GP/elements/container_query.rs`.

Stato al 2026-11-24 (voce P-16, base a9454d1): le incoerenze di badge, legend_chip, kbd, `Elevation::AccentGlow`, RICERCA-COMUNITA §3.6 e le Pill larghe quanto la riga (Callout, ChatMessage) sono chiuse (commit d367ba6, 39b8966, 1326120, a0203d3, c581b60, e0b5dc0; `tests/chat_compatti.rs`); `Controls` a 31 campi (ab087ce) e `px(N)` di slider, toast e tooltip tolti dalla scala fissa. Resta il doppione `shape.text*`/`TypeScale` (vedi `handoff/f1-fondamenta/PIANO-SCALA.md` §6): i due sono tenuti uguali da `text_scale.rs` e dal test di `components/text.rs`, ma ~50 usi nel repo e le app lo leggono, quindi la rimozione è una voce a parte.

## Non verificato

Margini ottici e baseline; scroll con inerzia; focus trap effettivo dei dialog di gpui-component; IME e undo di `math_edit`; font di ripiego; clip arrotondato; area minima di clic; messaggi d'errore di compilazione oltre i due conteggi di K-16; feature `inspector` attiva in Kosmos. Il paint reale su GPU non è misurato da nessuna parte. Nessun confronto con un browser è presente nel repo.
