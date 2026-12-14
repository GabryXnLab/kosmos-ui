# Rivalutazione delle «feature passive» di Kosmos, 2026-11-24

Rifà `docs/analisi-2026-11-23/passive.md` (commit 56ef5ef, 2026-11-23 19:02) sul codice di `main` a b0dfef5 (2026-11-24 06:10, 159 commit dopo). Lettura statica con grep e letture mirate; nessuna build e nessun test lanciato (solo `scripts/kpi.py --stampa`). Percorsi relativi a `crates/kosmos/src/`. `GB` = `gpui-base-0.11.0/src`, `GC` = `gpui-component-0.11.0/src`. Dal 23/11 il repo è su `gpui-kit =0.11.0` (gpui-pre 0.3.14, gpui-base 0.11), non più sulle 0.7 citate in passive.md.

Legenda come nel documento di partenza: D / P / GC / Possibile / Impossibile / NV (non verificato). Freccia: ↑ migliorata, = uguale, ↓ peggiorata. Un asterisco su D indica una riserva scritta nella riga.

Fase: chiuse P-01, P-02, P-02b, P-03, P-04a/b/c, P-08, P-11, P-13a, P-13c (`handoff/f1-fondamenta/voci.json`). P-10 ha il codice su main (902f7c1) ma `passes: false` (portale e cambio aspetto a caldo non provati).

## Punteggio sintetico (righe D su totale)

| Sezione | Righe | D il 23/11 | D oggi | Delta |
|---|---|---|---|---|
| A. Spaziatura e layout | 14 | 5 | 6 | +1 |
| B. Stati interattivi | 10 | 3 | 6 | +3 |
| C. Movimento | 11 | 4 | 5 | +1 |
| D. Luce e profondità | 12 | 5 | 6 | +1 |
| E. Tipografia | 12 | 4 | 7 | +3 |
| F. Input e accessibilità | 14 | 4 | 6 | +2 |
| G. Tema | 7 | 5 | 6 | +1 |
| H. Componenti dati per scontati | 17 | 8 | 8 | 0 |
| I. Strumenti | 6 | 1 | 3 | +2 |
| **Totale** | **103** | **39 (38 %)** | **53 (51 %)** | **+14** |

Nessuna riga peggiorata. Di queste 53, 10 portano un asterisco (D con riserva: scala di spaziatura, hover, focus, uscita, elevazione, bordo luminoso, a capo bilanciato, selezione, ordine di tab, alto contrasto); senza di esse i D «pieni» sono 43, cioè +4 rispetto ai 39 del 23/11 (alcune righe del 23/11 erano già D con riserva non dichiarata, per esempio l'elevazione). La lettura onesta è «+14 righe D sulla carta, 10 delle quali con un comportamento ancora parziale» (vedi la sezione sul formale ma assente). Ho promosso a D solo ciò che ha codice e test; ho lasciato P ciò che il nucleo calcola ma non disegna (pressione) o a cui manca una parte decisiva (ruoli, roving, scrollbar).

## Tabelle A–I

### A. Spaziatura e layout

| Voce | 23/11 | Oggi | Evidenza (codice attuale) |
|---|---|---|---|
| Scala di spaziatura a token | Possibile | **D*** ↑ | `tokens/space.rs:7-41` (`Space`, 13 passi, `comfortable`/`compact`, scalata sul body size del tema). Guardia a cricchetto `tests/style_guard.rs` (`spacing_ratchet`, `SPACING_DIRS` = components, modules, panels, overlays, data, instruments) con elenco `tests/style_guard/ratchet.rs`: spaziature libere a 0 in ogni file. Riserva: restano 268 `px(N)` «misure» (kpi.py; erano 359 contando in modo diverso; `components/object_list/row.rs` da solo 35) e 24 chiamate di spaziatura con `px(COSTANTE)` o variabile (`components/switch.rs` `.px(px(THUMB_INSET))`, `breadcrumb.rs` `gap(px(gap))`) che la guardia non vede perché cerca solo `px(<numero>)` (`px_literal_at`). `plot/` e `math_edit/` fuori guardia (geometria). |
| Stack, cluster, sidebar, switcher | D | **D** = | `modules/flow.rs`. Mancano ancora `Cover`, `Frame`, `Reel`. |
| Griglia e breakpoint | D | **D** = | `modules/grid12.rs`, `container_width` in `modules/measure.rs`. |
| Query sul contenitore | P | **P** = | Sempre la sonda `canvas` (`modules/measure.rs:10-31`), 9 chiamate a `container_width`; `modules/layout.rs:49` e altri 13 punti usano ancora `viewport_size()`. `container_query` nativo non adottato: P-14 `passes:false`, bloccata con motivo scritto (le dimensioni vengono da stile e genitore, il contenuto non influisce sull'altezza). |
| Auto-fit e wrap | D | **D** = | `CardGrid`, `Cluster` con wrap; `tests/card_grid.rs`. |
| Densità compatta/comoda | Possibile | **P** ↑ | `Space::compact` con test di monotonia (`tokens/space.rs:69-71`), `KOSMOS_DENSITY=compatta` negli esempi (`examples/vetrina/main.rs:74`, `galleria.rs:52`). I due preset usano solo `comfortable` (`presets/athena.rs:14`, `mono.rs:14`) e non c'è un cambio a runtime: manopola da esempio, non funzione di libreria. |
| Linea di base e margini ottici | Possibile | **Possibile** = | Nessuna traccia. |
| Sticky header | Impossibile | **Impossibile** = | `grep -i sticky` sul sorgente di Kosmos a zero. Emulazione prevista in P-09 (aperta). |
| Scroll con inerzia | NV | **NV** = | |
| Scrollbar stilizzate | P | **P** = | `modules/page.rs:144`, `master_detail.rs:233,255`, `instruments/console.rs:170` ancora `overflow_y_scroll()` senza indicatore. Unica novità: `overlays/sheet.rs:127` usa `overflow_y_scrollbar()` di gpui-component (tinta da `component_colors.rs:93-95`). P-09 aperta. |
| Ellissi e line-clamp | D | **D** ↑ | `line_clamp` usato in 6 punti (`text.rs` via `Text::lines`, `check_list.rs:188`, `action_tiles.rs:83`, `preview_card.rs:113`, `tool_grid/cards.rs:83`, `calendar/week.rs:369`); `text_ellipsis` 8 punti. |
| Aspect ratio | Possibile | **Possibile** = | `grep aspect_` a zero. |
| Portali e z-order | D | **D** = | 8 `deferred(`/`anchored(` fuori dai test; `OverlayRoot` ospita anche lo sheet. |
| Safe area e inset | NV | **NV** = | Non riletto. |

### B. Stati interattivi

| Voce | 23/11 | Oggi | Evidenza |
|---|---|---|---|
| Hover animato | P | **D*** ↑ | Il nucleo `components/interact/mod.rs:73,136` dà a ogni `Control` un livello `hover` animato (`hover_level`, `motion.fast`); 42 file lo usano nello stile. I `.hover(` istantanei sono scesi da 33 a 6, tutti eccezioni motivate in `tests/interact_guard/ratchet.rs` (`tree/render.rs:194`, `tag_field.rs:179`, `symbol_keyboard/view.rs:159,178`, `data/rows.rs:233`, `timeline/week.rs:128`). Riserva: il preset mono tiene `list_row_hover_instant: true` (`presets/mono.rs:248`) per scelta; le voci di `PopupMenu` hanno l'hover di gpui-component. |
| Pressed | P | **P** = | Il nucleo calcola `Levels.press` per i 49 file che usano `Control`, ma lo disegnano solo `button.rs:182`, `icon_button.rs`, `link.rs` e il grilletto di `panels/menu.rs`: 4 file su 49. `Switch` (`switch.rs`), `Checkbox`, `Segmented`, `Tabs`, `ListRow`, `Nav` leggono `lv.hover` ma non `lv.press`. Nei due preset `button_press_dim` è `false` (`presets/athena.rs:156`, `mono.rs:156`). |
| Focus visibile con anello | P | **D*** ↑ | Anello del nucleo (`interact/mod.rs:151-167`): bordo `accent` concentrico a `radius`, fuori dal layout, solo se `window.last_input_was_keyboard()` (`mod.rs:98`). Riserva: `Slider` (`components/slider.rs`) non passa dal nucleo, ha solo `probe`; `Field`/`TagField` usano un secondo anello diverso (`components/field.rs:22-23`, box-shadow `opacity(0.35)`). |
| Disabled | D | **D** ↑ | Ora da `Palette::disabled_of` (`tokens/palette.rs:92`) e non da opacità; il nucleo esclude i disabilitati dal tab stop (`GB/button.rs:301`) ma li annuncia. Test `presets/tests.rs:73` (testo disabilitato ≥ 3). |
| Selected | D | **D** = | `Control::selected`. |
| Loading | Possibile | **D** ↑ | `components/spinner.rs`, `Button::loading` (`button.rs:168`, `.busy(self.loading)`), `tests/attesa.rs`. |
| Transizione fra stati | P | **P** = | Colori in `mix` con livello animato. La manopola dello `Switch` salta (`switch.rs` `.when(on, justify_end())`, nessun `Tween` di posizione), nessuna transizione di ombra o scala. P-07 aperta. |
| Cursori | D | **D** ↑ | `cursor_pointer` ora solo nel nucleo (`interact/mod.rs:124`), assente per disabilitati e busy; la guardia ha `.cursor_pointer(` nei `PATTERNS`. |
| Area minima di clic | NV | **NV** = | Nessun test. |
| Ripple | Possibile | **Possibile** = | |

### C. Movimento

| Voce | 23/11 | Oggi | Evidenza |
|---|---|---|---|
| Curve e durate a token | D | **D** ↑ | `tokens/motion.rs`: aggiunti `spin`, `shimmer`. Le durate del `Dialog` di gpui-component sono agganciate al token (`theme.rs:160-163`: `duration_normal = m.slow`). |
| Molle | P | **P** = | `Easing::Spring` resta il «back out» (`tokens/motion.rs:29-34`); `SpringAnimation` nativa non usata. |
| Ingresso | D | **D** = | `Stagger`, `presence::sample` per gli overlay. |
| Uscita | P | **D*** ↑ | Un solo punto decide ingresso e uscita (`overlays/presence.rs:14-19`) sopra `Presence` di `GB`, con `exit_duration` a 0 col movimento ridotto. Usato da toast (`toast.rs:120`), palette (`host.rs:72`), fullscreen (`fullscreen.rs:101,136`), sheet (`sheet.rs:87,105`), popover (`popover.rs:141`), hover card (`hover_card.rs:93`), menu contestuale (`context_menu.rs:58`); il dialog esce animato via gpui-component (`GC/dialog/dialog.rs:570-578`, durata `slow`, non `fast`). Guardia `tests/presence_guard.rs` solo su 6 file; `floating.rs:150`, `shell.rs:242`, `tour/view.rs:166` hanno ancora `with_animation` (ingressi). Toast: pausa in hover fatta (`toast.rs:98-102,153`), niente swipe. |
| Stagger | D | **D** = | |
| Layout animato | Possibile | **Possibile** = | P-12 aperta; `Accordion`/`Collapsible` a zero. |
| Transizioni di pagina | Possibile | **Possibile** = | |
| Contatori animati | D | **D** = | `count_up.rs`. |
| Skeleton | P | **P** = | `components/states.rs:226-231`: ancora un respiro di opacità `0.75 + 0.25·|cos|` con letterali nel componente, non uno shimmer; il periodo è ora `Motion::shimmer`, il colore `Palette::skeleton_of` (test ≥ 1,4:1, `presets/tests.rs:24`). |
| Movimento ridotto | P | **P** ↑ | `system.rs:68-72`: `apply` imposta `cx.set_reduce_motion` dal portale (`gdbus`, sondaggio ogni 3 s). Lo attiva l'app con `install_system`; negli esempi solo con `KOSMOS_SYSTEM=1`. P-10 `passes:false`: portale non provato su build-server. |
| Interrompibilità | P | **P** = | `Tween::go`; le animazioni `with_animation` (shell, tour, floating) non sono interrompibili. Interrompibilità di `Presence`: non verificata. |

### D. Luce e profondità

| Voce | 23/11 | Oggi | Evidenza |
|---|---|---|---|
| Ombre multistrato | D | **D** = | `Palette::shadow` (`tokens/palette.rs:116-131`). |
| Elevazione a livelli | D | **D*** = | Fuga ancora presente: `components/badge.rs:187` (`BoxShadow`, spread `px(3.)`, `opacity(0.18)`). La guardia di P-03 ammette `opacity(0.` per «ombre e anelli» e quindi la legittima. Altre ombre a mano: `field.rs:23`, `object_list/row.rs:369`, `tool_grid/cards.rs:29`, `timeline/view.rs:158`, `math_edit/paint.rs:74`. |
| Glow e alone | D | **D** = | `Elevation::AccentGlow` ora presente in `docs/CATALOGO.md:39`. |
| Ombre interne | Possibile | **Possibile** = | Tutti i `BoxShadow` hanno `inset: false`. |
| Gradienti | P | **P** = | 10 `linear_gradient` fuori dai test. Radiali e conici: Impossibile (strada A di `docs/RENDERER.md`, F2). |
| Bordi sfumati | Possibile | **Possibile** = | |
| Sfocatura backdrop | Impossibile | **Impossibile** = | Frase di `CLAUDE.md` corretta («per elemento», righe 79-83). Nessun modulo `fx` in `lib.rs`: strada A non ancora attuata (F2). |
| Trasparenze | D | **D** = | |
| Rumore e texture | Possibile | **Possibile** = | |
| Bordo luminoso al focus | P | **D*** ↑ | Vedi B «Focus visibile»; stessa riserva su `Field`. |
| Angoli concentrici | D | **D** = | `Shape::inner`; l'anello del nucleo è a `radius + gap + w` (`interact/mod.rs:159`). |
| Clip arrotondato | NV | **NV** = | |

### E. Tipografia

| Voce | 23/11 | Oggi | Evidenza |
|---|---|---|---|
| Scala tipografica a token | D | **D** = | `tokens/type_scale.rs`. `text_size(` ora vietato fuori da `components/text.rs` (`style_guard.rs`). |
| Tracking | Impossibile | **Impossibile** = | `type_scale.rs:12` ancora «non applicato»; nessun `letter_spacing` nei componenti. Voce R-07 di F2. |
| Cifre tabulari | D | **D** = | `tabular` 20 occorrenze in 10 file (il «23» del documento era un altro conteggio, non un calo). |
| Feature OpenType | P | **P** = | Solo `tnum` (`components/text.rs:15-17`). |
| Troncamento | D | **D** ↑ | Vedi A. |
| A capo bilanciato | Impossibile | **D*** ↑ | `components/balance.rs` e `balanced_text.rs`: Kosmos misura con `shape_line` e sceglie gli a capo; `TextVariant::balanced()` vale per Hero, Display, H1-H3 (`text.rs:105`). Test `tests/testo.rs`. Riserva: cede a `StyledText` se la riga è una sola o c'è clamp. Il 23/11 era dato Impossibile perché GPUI non ha `text_wrap`: la correzione è «impossibile in GPUI, fatto in Rust». |
| Selezione del testo | Possibile | **D*** ↑ | `Text` usa `SelectableText` di `GB` per Lead, Body, BodyStrong, Caption, Numeric, Code (`text.rs:100-102,224-230`); test `tests/testo.rs:51` (selezione e Ctrl-C). Riserva: la copia richiede una `Root` di gpui-base con `TextSelectionLayer` (`GB/root.rs:3`); il test la monta, per la vetrina (`open_window` di gpui-kit) non ho verificato che avvolga in quella Root. |
| Copia | P | **P** ↑ | Copia dei paragrafi sì; `math_edit/field.rs:224` ha la sua. |
| Link e markdown | Possibile | **D** ↑ | `components/link.rs` (72 righe, ruolo `Link` nel nucleo), `components/markdown.rs` (92 righe, token Kosmos, `.on_link`). |
| Evidenziazione ricerca | D | **D** = | |
| Font di ripiego | NV | **NV** = | |
| Resa non HiDPI | NV | **NV** = | |

### F. Input e accessibilità

| Voce | 23/11 | Oggi | Evidenza |
|---|---|---|---|
| Ordine di tab | Possibile | **D*** ↑ | Il nucleo usa il `Button` senza stile di `GB` (`interact/mod.rs:9`): `tab_index(0)`, `tab_stop(true && !disabled)` (`GB/button.rs:63-64,300-301`). Test headless di Tab per Button/IconButton (`tests/interact.rs:70-79`), Switch, Checkbox, Segmented, Tabs, ChipGroup, Breadcrumb (`interact_p04b1.rs`), ListRow, Pill, Card, Nav, Dock (`interact_lotto2.rs:70-77`), Tree e i lotti P-04c. Riserva: tutti i controlli sono tab stop indipendenti (nessun roving: una `Tabs` da 8 schede costa 8 Tab); `Slider` e i campi di gpui-component restano fuori dal nucleo. P-05 `passes:false`. |
| Trappola del focus nei dialog | GC | **GC** = | `grep focus_trap` in Kosmos e in `GC/dialog` a zero: non verificata. Restituzione del focus alla chiusura fatta per palette, sheet, tour (`overlays/host.rs:56`, `sheet.rs:79`, `tour/mod.rs:174`). |
| Frecce (roving) | P | **P** = | `Tabs` e `Segmented` ancora senza `on_key_down` (grep a zero in `panels/tabs.rs`, `components/segmented.rs`). Nuovi: `Pagination` e `Stepper` hanno le frecce (`pagination.rs:142`, `stepper.rs:117`) e il fuoco passa al controllo corrente agli estremi (P-13c). `MasterDetail`, `Tree`, `Palette`, `Calendar`, `ToolGrid` come prima. |
| Scorciatoie | D | **D** = | |
| Esc | D | **D** = | Sheet nuovo: Esc da `GB::Sheet`. |
| IME | GC | **GC** = | |
| Annulla/ripeti e appunti | GC | **GC** = | |
| Validazione con messaggi | D | **D** = | |
| Ruoli e etichette per screen reader | Possibile | **P** ↑ | I ruoli reali (AccessKit) vengono solo dal nucleo: `.role(a11y_role(..))` e `.accessibility_label(..)` con `Control::new(id, label, role)` (`interact/mod.rs:118-120`), 49 file, più `Role::Dialog` del popover (`popover.rs:147`). Gli altri «ruoli» (`Probe::new(Role::Slider/Heading/Alert/TextInput/Card…)` in `slider.rs:54`, `section_header.rs:74`, `callout.rs:114`, `field.rs:158`, `text_area.rs:91`, `card.rs:199`) sono solo il registro dell'ispettore (`inspect.rs`), non AccessKit. Nessun test legge l'albero AccessKit (`grep debug_a11y|accesskit` nei test a zero). |
| Contrasto verificato | D | **D** ↑ | `presets/tests.rs`: aggiunti stati derivati (`:54` ≥ 4,0), disabilitato (`:73` ≥ 3), skeleton, hover/press visibili, alto contrasto (`:332`, ≥ 7 sui testi). |
| Alto contrasto | Possibile | **D*** ↑ | `presets/high_contrast.rs` (60 righe), `set_accessibility` (`theme.rs:99`), lettura dal portale (`system.rs:56-62`). Riserva: P-10 `passes:false`; niente prova su un'app reale. |
| Scala del testo utente | Possibile | **P** ↑ | `text_scale.rs` (44 righe), `Theme::scaled`, `KOSMOS_TEXT_SCALE` negli esempi, lettura GNOME `text-scaling-factor`. Non provata in chiaro e mono a 760 (`voci.json` P-10). |
| RTL | Possibile | **Possibile** = | |
| Target touch | NV | **NV** = | |

### G. Tema

| Voce | 23/11 | Oggi | Evidenza |
|---|---|---|---|
| Chiaro/scuro e cambio a caldo | D | **D** = | |
| Segue il sistema | Possibile | **P** ↑ | `system.rs:77-85`: `follow_window_appearance` con `observe_window_appearance`; ogni finestra deve chiamarla (GPUI ha un solo osservatore per finestra). Opt-in negli esempi (`KOSMOS_SYSTEM=1`). |
| Colori semantici | D | **D** = | |
| Scale derivate | P | **D** ↑ | `Palette::hover_of/press_of/soft_of/skeleton_of/disabled_of` (`tokens/palette.rs:73-92`), `StateScale` nel preset; `opacity(0.` fuori dai token ammessi solo in elenco (`style_guard.rs:154-190`); restano 17 occorrenze fuori da `component_colors.rs`, tutte ombre, gradienti, serie dati o animazioni (lette una a una). Test di contrasto sugli stati. |
| Temi per app | D | **D** = | |
| Colori dei grafici | D | **D** = | |
| Colori di gpui-component | D | **D** = | |

### H. Componenti dati per scontati

| Voce | 23/11 | Oggi | Evidenza |
|---|---|---|---|
| Tooltip con ritardo | P | **P** ↑ | Offset ora da scala (`components/tooltip.rs`: `ml(sp.s2).mt(sp.s2)`). Il ritardo resta quello di GPUI (500 ms), non un token: nessun `tooltip_delay` in `Motion`. HoverCard 700/300 da token. |
| Popover e menu con flip | D | **D** = | |
| HoverCard | D | **D** ↑ | Uscita animata (`hover_card.rs:93`), `hover_card_tests.rs`. |
| Menu contestuale | D | **D** ↑ | Uscita animata al punto del clic (P-08, `context_menu.rs:58`). |
| Drag and drop | P | **P** = | Solo Tree, calendario (`modules/calendar/drag.rs`), pannelli. Nessun riordino generico; `on_file_drop` a zero. |
| Ridimensionamento pannelli | D | **D** = | |
| Virtualizzazione | D | **D** = | |
| Immagini | Possibile | **Possibile** = | `img(` a zero. |
| SVG e icone | D | **D** = | |
| Stati vuoto/errore/caricamento | D | **D** ↑ | `DataView::empty_action` (P-13c) chiude il difetto «`DataView` non disegna l'azione di `Empty`». |
| Toast | P | **P** ↑ | Pausa in hover e uscita fatte; niente swipe; `Toast: Clone` è P-13f (aperta). |
| Formulari | D | **D** = | |
| Date picker | Possibile | **Possibile** = | P-13b aperta; `DatePicker` a zero. |
| Combobox e autocomplete | P | **P** = | |
| Upload di file | Possibile | **Possibile** = | |
| Notifiche di sistema | Possibile | **Possibile** = | |
| Altri componenti non wrappati | Possibile | **P** ↑ | Fatti `Spinner`, `Pagination`, `Stepper`, `Link`, `Markdown`. A zero: `Radio`, `Accordion`, `ColorPicker`, `OtpInput`, `NumberInput`, `Carousel`. |

### I. Strumenti per chi sviluppa

| Voce | 23/11 | Oggi | Evidenza |
|---|---|---|---|
| Ricarica a caldo | P | **P** = | Token a caldo (`dev_tokens.rs`), codice no. |
| Ispettore degli elementi | P | **P** = | `kosmos::inspect` (registro proprio con `Probe`), dump `KOSMOS_PAGE=elementi --albero`; la feature `gpui/inspector` non attivata. Copre solo i componenti strumentati, nessuna gerarchia. |
| Galleria | D | **D** = | |
| Test visivi/regressione | P | **D** ↑ | `scripts/regressione.sh` confronta 234 PNG di `docs/baseline` (38 pagine × 3 temi × 2 larghezze) con soglia, esce 1; `scripts/kpi.py` misura i traguardi. Il verdetto ultimo resta all'occhio (`CLAUDE.md`), ma il confronto automatico con baseline c'è. |
| Test d'interazione headless | P | **D** ↑ | 42 file in `tests/` (erano 26 secondo passive.md), tra cui nove `interact*.rs`, `presence_guard.rs`, `system.rs`, `testo.rs`, `attesa.rs`; Tab, Invio, Spazio, selezione e copia simulati. |
| Errori di compilazione | NV | **NV** = | |

## Le 15 lacune più gravi rifatte su oggi

Colmabili in Kosmos:

1. **Focus da tastiera e anello**: chiusa per i controlli propri (49 file, tab stop reali, anello solo da tastiera, test Tab più Invio/Spazio). Resta: `Slider` fuori dal nucleo, due anelli di forma diversa (nucleo contro `Field`), nessun roving (P-05).
2. **Ruoli e etichette di accessibilità**: parziale. Ruolo e nome sono obbligatori nel nucleo ma solo per ciò che è attivabile; Heading, Alert, Slider, campi, Card statica, Badge hanno solo il registro dell'ispettore; nessun test legge l'albero AccessKit; tre `Switch` della libreria senza etichetta. P-06 aperta.
3. **Uscite animate**: chiusa per sette overlay più il dialog. Restano fuori dalla guardia i tre `with_animation` di ingresso (floating, shell, tour) e lo swipe del toast.
4. **Transizioni mancanti sugli stati**: hover chiuso (33 → 6, eccezioni motivate). Restano la manopola dello `Switch` che salta, la pressione disegnata da 4 file su 49 e l'assenza di transizioni di ombra (P-07).
5. **Scrollbar visibili**: non chiusa (`Page`, `MasterDetail`, `Console` senza indicatore); solo lo sheet. P-09 aperta.
6. **Scala di spaziatura**: chiusa come meccanismo e come cricchetto a zero sulle spaziature libere; residuo di 268 misure `px(N)` e 24 `px(COSTANTE)` fuori dalla guardia.
7. **Segue chiaro/scuro e movimento ridotto del sistema**: codice fatto (`system.rs`), non provato dal vivo (portale in timeout su build-server) e opt-in per app; P-10 non chiusa.
8. **Scale di stato derivate**: chiusa (`hover_of/press_of/soft_of/disabled_of`, test di contrasto).
9. **Selezione, link e markdown**: chiusa (P-11), con la dipendenza dalla `Root` di gpui-base per la copia.
10. **Spinner, loading del bottone, shimmer**: spinner e `Button::loading` chiusi; lo shimmer no (respiro di opacità).
11. **Date picker, combobox, upload, stati vuoti di `DataView`**: fatto solo lo stato vuoto (`empty_action`); date picker (P-13b), combobox e upload a zero.
12. **Layout animato**: non iniziata (P-12).

Limiti di GPUI:

13. **Sfocatura dello sfondo per elemento**: invariata, strada A `kosmos::fx` in F2.
14. **Tracking, a capo bilanciato, sticky**: a capo bilanciato risolto in Rust; tracking ancora non applicato; sticky ancora da emulare (P-09).
15. **Gradienti radiali e conici**: invariato.

Nuove lacune (non nel documento del 23/11):

- N1. **Etichetta accessibile vuota su `Switch` e `Checkbox` della libreria**: `Switch::label` ha default vuoto (`components/switch.rs`, `SharedString::default()`) e le tre istanze nel crate non lo impostano: `modules/settings_form.rs:126`, `instruments/value_row.rs:295`, `modules/workbench/render.rs:173`. `Checkbox::label` è `Option` e finisce `unwrap_or_default()` (`checkbox.rs:58`); `check_list.rs:135` costruisce il «tutti» senza etichetta. Un lettore di schermo annuncia «interruttore» senza nome.
- N2. **Pressione disegnata da 4 file su 49** (vedi B): il livello c'è, il comportamento no.
- N3. **Due ritardi e due anelli**: tooltip 500 ms di GPUI contro `hover_open` 700 ms; anello del nucleo (bordo accent pieno) contro anello di `Field` (box-shadow al 35 %).
- N4. **Guardia «ombre e anelli» troppo larga**: ammette ogni `opacity(0.` su `BoxShadow` e legittima `badge.rs:187`.

## Incoerenze interne di passive.md: risolte o no

| Incoerenza del 23/11 | Esito oggi |
|---|---|
| `button.rs` senza focus e pressed al 100 % mentre gli altri no | Focus risolto (nucleo). Pressed ancora asimmetrico: solo Button, IconButton, Link, menu lo disegnano. **Aperta** |
| `switch.rs:52` hover istantaneo, manopola che non scorre | Hover risolto (livello animato). Manopola ancora `justify_end`. **Aperta a metà** |
| `slider.rs:37,43,58` px a mano, anello del cursore | `px(20.)`, `px(3.)`, `px(-7.)`, `px(6.)` ancora lì (`slider.rs:38,39,45,60`); `Slider` fuori dal nucleo. **Aperta** |
| `tabs.rs:57,69`, `menu.rs:101` hover istantaneo | `Tabs` e trigger del menu su `Control`; le voci di `PopupMenu` restano di gpui-component (eccezione in guardia). **Risolta salvo le voci del menu** |
| `badge.rs:167` ombra nel componente | Ora `badge.rs:187`, identica. **Aperta** (P-16) |
| `toast.rs:107` `px(16.)` invece di `enter_dy`; niente pausa né uscita | Usa `motion.enter_dy` (`toast.rs:118`); pausa in hover e uscita fatte. **Risolta** |
| `tooltip.rs:19,23` offset letterali; ritardo non da token | Offset da `sp.s2` risolto; ritardo ancora di GPUI. **Metà** |
| `legend_chip.rs:85,90` `px(12.5)`, `px(3.)` | Ancora letterali nel componente: `px(14.)` (`legend_chip.rs:85`), `px(12.5)` (`:109`), `px(3.)` (`:81`), `px(28.)` (`:102`). **Aperta** (P-16) |
| `kbd.rs:29,35` letterali accanto a `kbd_pad_*` | `px(22.)`, `px(6.)`, `px(11.5)` ancora in `kbd.rs:30,36` (il padding ora da `sp.s2`). **Aperta** (P-16) |
| `type_scale.rs:12` contro CATALOGO «Tracking» | Invariata, voce R-07 di F2. **Aperta** |
| `controls.rs` ~150 campi `Option` | Oggi 127 campi `pub` e 48 `Option`; il 23/11 mattina erano 123 e 48 (il «~150» del documento era sopra la misura). Non ridotto, P-15 aperta. **Aperta** |
| `CATALOGO.md:39-41` omette `AccentGlow` | Corretto (`CATALOGO.md:39`). **Risolta** |
| `CLAUDE.md` sfocatura «GPUI su Linux non la offre» e `RICERCA-COMUNITA.md` §3.6 | `CLAUDE.md:79-83` riscritto («per elemento»). `RICERCA-COMUNITA.md:75-77` oggi dice «GPUI espone i bounds … non confermato», non più «non espone le query»; non cita il `container_query` nativo, ma P-14 documenta perché non è adottabile. **Risolta** |

Nuova incoerenza: `docs/PIANO.md` P-05 promette «guardia: ogni cliccabile è raggiungibile», ma `tests/interact_guard.rs` conta cinque forme grezze (`.on_click(`, `.hover(`, `.cursor_pointer(`, `tab_index`, `.role(`, `aria_`) e non `on_mouse_down` o `on_key_down`: un cliccabile fatto con quelli non è visto.

## Soddisfatto in modo formale, comportamento assente o parziale

1. **kpi «senza focus / senza ruolo» da 118/118 a 0/0** (`scripts/kpi.py --stampa`, riga 2026-11-24). Il calo è vero per i siti passati dal nucleo, ma `kpi.py` e la guardia saltano le righe che finiscono con `// componente` (73 righe fuori dal nucleo, `tests/interact_guard.rs:34`). Ho letto l'elenco: quasi tutte chiamano davvero `on_click` di un componente Kosmos (Button, IconButton, Switch, Dialog), corretto; una parte sono `TypeStyled::role` (stile del testo, 7 righe in `text.rs`, `plot/chart/*`, `markdown.rs`) o `PopupMenuItem` di gpui-component. Il meccanismo regge, ma non verifica che il destinatario sia davvero un componente: un commento scritto a mano mette la riga fuori conto.
2. **Pressione**: `Levels.press` è calcolato per tutti i 49 file, ma 45 non lo usano. La metrica «hover e pressione animati ovunque» è soddisfatta nel nucleo, assente a schermo.
3. **Ruolo accessibile ≠ ruolo dell'ispettore**: i test di `tests/interact*.rs` controllano il registro `Probe`; nessuno legge l'albero AccessKit reale. Il nome accessibile è «obbligatorio» nel costruttore del nucleo ma può essere vuoto per tipo: `Switch` e `Checkbox` passano `SharedString::default()` (N1).
4. **Focus**: «ogni controllo è un tab stop» è vero, ma senza roving: `Tabs`, `Segmented`, `ChipGroup` moltiplicano i tab stop (P-05). `Slider` e i campi sono fuori dal nucleo.
5. **Cliccabili fuori dalla guardia**: `panels/popover.rs:115` (il div del trigger prende `on_mouse_down` e fa il toggle; il `Control` dentro è quello raggiungibile, ma la radice resta un cliccabile senza ruolo); `modules/shell.rs:289-290` (pulsanti di navigazione del mouse, ammissibile); `object_list/row.rs:45,216,313` (solo `stop_propagation`, innocui). Non ho trovato un cliccabile reale non raggiungibile fuori dalle eccezioni elencate, ma la guardia non lo garantisce.
6. **Uscite animate**: `presence_guard` controlla 6 file, non tutti gli overlay; `with_animation` sopravvive in `floating.rs`, `shell.rs`, `tour/view.rs`.
7. **Spaziatura a zero**: lo zero vale per `px(<numero>)` e per le utility numeriche, non per `px(COSTANTE)` o `px(variabile)` (24 chiamate, es. `switch.rs` `THUMB_INSET`, `breadcrumb.rs` `gap(px(gap))`); 268 misure `px(N)` restano in elenco fino a P-15.
8. **«Ombre e anelli» in `style_guard`**: l'ammissione di `opacity(0.` per ombre e anelli lascia fuori controllo `badge.rs:187` e `field.rs:23`; la scala di stato non copre gli anelli.
9. **Copia del testo**: i `Text` selezionabili funzionano solo sotto una `Root` di gpui-base; il test la monta, per un'app con altra radice non verificato.
10. **Dialog**: uscita animata con durata `slow` (`GC/dialog/dialog.rs:570-578`), non la `fast` degli altri overlay; focus trap non verificato.

## Non verificato in questa rilettura

Margini ottici, inerzia di scorrimento, safe area, clip arrotondato, area minima di clic, target touch, font di ripiego, resa non HiDPI, IME e undo di `math_edit`, focus trap effettivo dei dialog, interrompibilità di `Presence`, feature `gpui/inspector`, portale `gdbus`. Nessun test è stato rieseguito: i test citati sono letti nel sorgente, non lanciati, e l'esito di `scripts/agent/verify.sh` non è stato rimisurato. I conteggi di `grep` includono solo `src/` e `examples/`; per i totali di `kpi.py` mi fido dello script.
