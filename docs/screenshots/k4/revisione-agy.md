### Guscio comune (`AppShell`, `Titlebar`, `Rail` — trasversale a tutte le schermate e ai 3 temi)

> **Nota sugli screenshot `ref-*-scuro.png`**: in `ref-studio-scuro.png`, `ref-ripasso-scuro.png`, `ref-strumenti-scuro.png`, `ref-materie-scuro.png` e `ref-profilo-scuro.png` lo script di cattura ha evidenziato la voce corretta nella rail (`aria-current="page"`) ma ha lasciato visibile nel `<main>` la sezione `oggi`. Tutte le verifiche qui sotto incrociano i PNG allegati con le rispettive sezioni `data-screen="<id>"` di [anteprima.html](docs/anteprima.html).

1. **[ALTA] Sfondo dell'area contenuto principale (`p.desk` invece di `p.bg`) e bordo rigido sotto la titlebar**
   - **Dove**: **Libreria** — [`AppShell::render`](crates/kosmos/src/modules/shell.rs#L127-L188) (visibile in tutte le schermate, critico in [kosmos-oggi-chiaro.png](docs/screenshots/k4/kosmos-oggi-chiaro.png)).
   - **Problema**: la radice `#kosmos-shell` usa `.bg(p.desk)` (`#0A0C11` scuro / `#DCE1EA` chiaro) mentre `title_bar` e [`Rail`](crates/kosmos/src/components/nav.rs#L112) usano `.bg(p.bg)` (`#0F1218` / `#F6F7FA`) con un `.border_b_1().border_color(p.line)` sulla titlebar. Nel riferimento ([anteprima.html](docs/anteprima.html#L86-L107)) tutta la finestra `.win` ha un unico fondo continuo `--win` (`p.bg`) senza filetti divisori; in tema chiaro il salto cromatico tra rail bianco-ghiaccio (`#F6F7FA`) e area pagina grigio-azzurra (`#DCE1EA`) spezza l'unità della finestra.
   - **Correzione (Libreria)**: in [`AppShell::render`](crates/kosmos/src/modules/shell.rs#L182) impostare `.bg(p.bg)` al posto di `.bg(p.desk)` (lasciando `p.desk` ai soli canvas/grafici che lo richiedono) e applicare `.border_b_1().border_color(p.line)` sulla `title_bar` (righe 135-136) solo quando `!s.card_shadow` (tema Mono).

2. **[MEDIA] Titlebar incompleta a sinistra (manca il badge logo) e a destra (mancano stato sincronizzazione, notifiche e avatar)**
   - **Dove**: **Libreria** ([`AppShell`](crates/kosmos/src/modules/shell.rs#L112-L139)) + **Schermata/Esempio** ([`Anteprima::render`](crates/kosmos/examples/anteprima/main.rs#L63-L70)).
   - **Problema**: a sinistra compare solo il testo `"Athena"` senza il quadrato stondato `.owl` (`28×28px`, raggio `10px`, gradiente `145°` `accent` → `mix(accent, highlight, 0.5)` con icona `Sparkles` `16px` color `on_accent`); al centro la barra di ricerca è limitata a `s.rail_w * 1.6` (`377.6px`) invece di `520px`; a destra c'è solo l'icona ingranaggio anziché `StatusDot` `"Sincronizzato"`, `IconButton` `Bell` e `Avatar` `"G"` (`32px`).
   - **Correzione (Libreria + Esempio)**: in [`AppShell`](crates/kosmos/src/modules/shell.rs#L45-L60) aggiungere un builder opzionale `.brand_icon(impl IntoElement)` e portare la `max_w` di `#kosmos-shell-search` (riga 112) a `px(520.)` con icona `Search` a `px(15.)`. In [`Anteprima::render`](crates/kosmos/examples/anteprima/main.rs#L68) passare alle `.action(...)` della shell: `StatusDot::new("Sincronizzato", Tone::Ok)`, `IconButton::new("notif", IconName::Bell)` e `Avatar::new("G").size(px(32.))`.

3. **[MEDIA] Icone della rail diverse dal riferimento, divisore al posto dell'eyebrow `MATERIE` e voci finali `Audio` / `Impostazioni` assenti**
   - **Dove**: **Schermata/Esempio** ([`Anteprima::render`](crates/kosmos/examples/anteprima/main.rs#L53-L66), [`rail_subjects`](crates/kosmos/examples/anteprima/dati.rs#L22-L41)) + **Libreria** ([`AppShell::render`](crates/kosmos/src/modules/shell.rs#L163)).
   - **Problema**:
     - `Studio`, `Strumenti` e `Materie e fonti` usano `BookOpen`, `LayoutGrid`, `Folder` invece di `GraduationCap`, `Shapes`, `Library` ([anteprima.html](docs/anteprima.html#L411-L415)).
     - Sopra l'elenco materie in [`AppShell::render`](crates/kosmos/src/modules/shell.rs#L163) c'è una riga `.border_t_1()` invece del titoletto `MATERIE` (`11px`, uppercase, `fg3`, `font-weight: 600`), e i pallini materia in [`rail_subjects`](crates/kosmos/examples/anteprima/dati.rs#L37) sono tondi `8×8px` invece di `9×9px` con `rounded(px(4.))`.
     - Mancano in fondo alla rail (dopo uno spacer `flex_1`) le due voci `Audio` (`IconName::Headphones`) e `Impostazioni` (`IconName::Settings2`).
   - **Correzione (Esempio + Libreria)**: sostituire le 3 icone in [`main.rs`](crates/kosmos/examples/anteprima/main.rs#L55-L58); in [`shell.rs`](crates/kosmos/src/modules/shell.rs#L163) rimuovere `.border_t_1()` dal `rail_footer` e lasciarlo espandere con `.flex_1()`; in [`rail_subjects`](crates/kosmos/examples/anteprima/dati.rs#L25-L40) aggiungere l'eyebrow `"MATERIE"`, portare il quadratino colore a `.size(px(9.)).rounded(px(4.))` e aggiungere dopo `div().flex_1()` le due `NavItem` `Audio` e `Impostazioni`.

---

### 1. Schermata `oggi`
Confronto: [ref-oggi-scuro.png](docs/screenshots/k4/ref-oggi-scuro.png) vs [kosmos-oggi-scuro.png](docs/screenshots/k4/kosmos-oggi-scuro.png), [kosmos-oggi-chiaro.png](docs/screenshots/k4/kosmos-oggi-chiaro.png), [kosmos-oggi-mono.png](docs/screenshots/k4/kosmos-oggi-mono.png) · Codice: [oggi.rs](crates/kosmos/examples/anteprima/oggi.rs).

1. **[ALTA] Card «Le tue materie» tagliata sul bordo inferiore della finestra (anelli e date d'esame mozzati a metà)**
   - **Dove**: **Libreria** ([`Page::render`](crates/kosmos/src/modules/page.rs#L123-L134), [`athena.rs`](crates/kosmos/src/presets/athena.rs#L84)) + **Schermata** ([`Oggi::render`](crates/kosmos/examples/anteprima/oggi.rs#L164)).
   - **Problema**: a 1280×820 la somma di `page_pad: 28px`, `.gap_6()` (`24px`) tra header e corpo in `Page`, e l'altezza di `slot` con bottone `Md` (`38px`) spinge la quarta fascia («Le tue materie») oltre i `764px` verticali disponibili, troncando a metà i 4 [`ProgressRing`](crates/kosmos/src/components/progress.rs#L94) e le scritte `Esame 14 gen` / `Esame 18 dic`.
   - **Correzione (Libreria + Schermata)**: in [`Page::render`](crates/kosmos/src/modules/page.rs#L126-L130) ridurre il gap tra header e body da `.gap_6()` (`24px`) a `.gap_4()` (`16px`, come `.screen { gap: 16px }` in [anteprima.html](docs/anteprima.html#L135)) e usare `.pt_3().px(s.page_pad).pb(s.page_pad + bottom)`; in [`oggi.rs`](crates/kosmos/examples/anteprima/oggi.rs#L164) passare `.size(ButtonSize::Sm)` al bottone `"Inizia"` (nel ref `padding: 7px 14px`).

2. **[ALTA] Frase in «Dubbi sulla lettura» spezzata su 3 righe con virgola a inizio riga e punto finale mancante**
   - **Dove**: **Schermata** — [`Oggi::render`](crates/kosmos/examples/anteprima/oggi.rs#L194-L204).
   - **Problema**: il testo è costruito come `div().flex().flex_wrap().items_center().gap_1()` con 4 blocchi flex distinti; la stringa `", ma per un moto uniformemente accelerato dovrebbe essere"` è un singolo elemento flex che non può andare a capo internamente, quindi salta intera sulla seconda riga iniziando con `, ma...` dopo uno spazio, e manda `v = v₀ + a·t` a capo sulla terza riga senza il punto fermo finale `.`.
   - **Correzione (Schermata)**: in [`oggi.rs`](crates/kosmos/examples/anteprima/oggi.rs#L194-L204) spezzare le parole in token o su due righe esplicite coerenti col riferimento (`div().flex().items_center().gap_1().child("Ho letto").child(quote("v = v₀ + a·t²", cx)).child(", ma per un moto uniformemente")` e seconda riga `div().flex().items_center().gap_1().child("accelerato dovrebbe essere").child(quote("v = v₀ + a·t", cx)).child(".")`).

3. **[MEDIA] Hero card: titolo a `15px` invece di `22px`, sfondo piatto invece di gradiente e ombra assente**
   - **Dove**: **Schermata** — [`Oggi::render`](crates/kosmos/examples/anteprima/oggi.rs#L93-L120).
   - **Problema**: il titolo `"Teorema di Lagrange: hai capito l'enunciato, manca il perché delle ipotesi."` usa `.text_size(s.title)` (`15px` in Athena), perdendo tutta la gerarchia rispetto all'H3 da `22px` del riferimento ([anteprima.html](docs/anteprima.html#L161)). Inoltre la card usa `.bg(mix(p.surface, p.accent, 0.1))` piatto e non applica `.shadow(p.shadow(Elevation::Card, s.card_shadow))` (né il bordo in tema Mono).
   - **Correzione (Schermata)**: in [`oggi.rs`](crates/kosmos/examples/anteprima/oggi.rs#L98-L118) portare il titolo a `.text_size(px(22.)).line_height(relative(1.2))`, aggiungere `.shadow(p.shadow(Elevation::Card, s.card_shadow)).when(!s.card_shadow, |d| d.border_1().border_color(p.line))` e usare un gradiente lineare/diagonale da `p.surface` a `mix(p.surface, p.accent, 0.18)`.

4. **[MEDIA] Stat card (`Ripassi dovuti`, `Giorni di fila`, `Esercizi giusti`): numeri a `15px` invece di `26px`, icon box `24px` invece di `34px`, nota in monospace**
   - **Dove**: **Schermata** — [`stat`](crates/kosmos/examples/anteprima/oggi.rs#L19-L48).
   - **Problema**: in [`stat`](crates/kosmos/examples/anteprima/oggi.rs#L35-L45) il badge icona è `.size_6()` (`24×24px`, raggio `12px`) invece di `34×34px` (`.ico` in [anteprima.html](docs/anteprima.html#L169)); il valore (`14`, `9`, `81%`) usa `s.title` (`15px`) invece di `s.display` (`26px`); l'intera riga applica `k.theme.fonts.mono` anche alle note (`≈ 22 min`, `record 12`, `7 giorni`), che nel riferimento sono in font UI `Geist` (`13px`, `font-weight: 500`).
   - **Correzione (Schermata)**: in [`stat`](crates/kosmos/examples/anteprima/oggi.rs#L35-L45) cambiare `.size_6()` in `.size(px(34.)).rounded(s.r_sm)`, impostare `.text_size(s.display)` sul valore e rimuovere `.font_family(k.theme.fonts.mono)` dal contenitore padre (o applicarlo solo alle cifre se voluto).

5. **[MEDIA] Bottoni «Correggi», «È giusto così» e «Tutte» privi di fondo e bordo (sembrano testo semplice)**
   - **Dove**: **Schermata** ([`Oggi::render`](crates/kosmos/examples/anteprima/oggi.rs#L168-L247)) + **Libreria** ([`Button::render`](crates/kosmos/src/components/button.rs#L91-L92)).
   - **Problema**: nel riferimento HTML la classe `.btn.ghost` ha `background: var(--surface-2); box-shadow: inset 0 0 0 1px var(--line)` ([anteprima.html](docs/anteprima.html#L151)), che in Kosmos corrisponde a [`ButtonVariant::Secondary`](crates/kosmos/src/components/button.rs#L91) (`(p.raised, p.fg, p.hover, p.line)`), mentre `ButtonVariant::Ghost` in Kosmos è completamente trasparente. Di conseguenza tutti i bottoni `.ghost()` usati nelle schermate perdono il contenitore a pillola visibile nel riferimento.
   - **Correzione (Schermata)**: in [`oggi.rs`](crates/kosmos/examples/anteprima/oggi.rs#L168) e riga 247 rimuovere `.ghost()` (usando il default `ButtonVariant::Secondary`) e impostare `.size(ButtonSize::Sm)`.

6. **[MEDIA] Rapporto larghezze tra «Piano di oggi» e «Dubbi sulla lettura» `1:1` invece di `1.25:1`**
   - **Dove**: **Schermata** — [`Oggi::render`](crates/kosmos/examples/anteprima/oggi.rs#L255).
   - **Problema**: nel riferimento `.today-grid` usa `grid-template-columns: 1.25fr 1fr` ([anteprima.html](docs/anteprima.html#L192)); in `oggi.rs` entrambe le card hanno `flex_1` (`50% / 50%`).
   - **Correzione (Schermata)**: avvolgere `plan` in un contenitore con `flex_basis(relative(0.555))` e `doubts` con `flex_basis(relative(0.445))`.

7. **[BASSA] Doppio pallino più chiaro sugli estremi di `ProgressRing` quando il colore della serie ha alpha < 1 (`kosmos-oggi-mono.png`)**
   - **Dove**: **Libreria** — [`ProgressRing::render`](crates/kosmos/src/components/progress.rs#L159-L166).
   - **Problema**: in [kosmos-oggi-mono.png](docs/screenshots/k4/kosmos-oggi-mono.png) l'anello di «Chimica generale» (`32%`, `series[3] = 0x38D9FF8C` con alpha `0.55` in [`mono.rs`](crates/kosmos/src/presets/mono.rs#L38)) mostra due pallini luminosi agli estremi perché i cerchi di cap (`paint_quad`) si sovrappongono allo `stroke` semitrasparente raddoppiando l'alpha. Inoltre il testo centrale usa `fonts.mono` invece di `fonts.ui` (`11px` in [anteprima.html](docs/anteprima.html#L189)).
   - **Correzione (Libreria)**: in [`mono.rs`](crates/kosmos/src/presets/mono.rs#L38) usare un colore opaco per `series[3]` (es. `hex(0x228BA3)` in dark / `hex(0x4C95A4)` in light) e in [`ProgressRing::render`](crates/kosmos/src/components/progress.rs#L176-L180) usare `k.theme.fonts.ui` con `self.size * 0.21`.

---

### 2. Schermata `studio`
Confronto: [anteprima.html](docs/anteprima.html#L473-L538) vs [kosmos-studio-scuro.png](docs/screenshots/k4/kosmos-studio-scuro.png) · Codice: [studio.rs](crates/kosmos/examples/anteprima/studio.rs), [lato.rs](crates/kosmos/examples/anteprima/studio/lato.rs).

1. **[ALTA] Grafico tagliato in basso e regolatori slider `a`/`b`, badge «Calcolato dal motore» e intero box «Prova tu» invisibili fuori schermo**
   - **Dove**: **Schermata** — [`Studio::render`](crates/kosmos/examples/anteprima/studio.rs#L152-L198).
   - **Problema**: in [kosmos-studio-scuro.png](docs/screenshots/k4/kosmos-studio-scuro.png) l'area scrollabile `#chat` taglia il blocco del grafico a metà dell'asse Y (`-2`): gli slider `a` e `b`, la pill `Calcolato dal motore · c ≈ 0,289` e l'intero esercizio interattivo `Prova tu` (righe 153-183) finiscono nascosti sotto la piega, mutilando metà dell'esperienza didattica della schermata.
   - **Correzione (Schermata)**: in [`studio.rs`](crates/kosmos/examples/anteprima/studio.rs#L152) ridurre l'altezza del contenitore del grafico da `.h(px(300.))` a `.h(px(210.))` (e `min_h` di [`Plot`](crates/kosmos/src/plot/render.rs#L73) a `px(180.)`), e ridurre i padding verticali della vista (`p(s.page_pad)` → `px(s.page_pad).py_3()`), così che nella finestra 1280×820 siano immediatamente visibili gli slider, `Calcolato dal motore` e il box `Prova tu`.

2. **[ALTA] Grafico di Lagrange con legenda ridondante a 7 voci, colori/spessori errati, secante non tratteggiata e punti `a, b, c` privi di etichetta sul piano**
   - **Dove**: **Libreria** ([`Plot`](crates/kosmos/src/plot/render.rs#L133-L227), [`Series`](crates/kosmos/src/plot/series.rs#L18-L44)) + **Schermata** ([`Studio::redraw`](crates/kosmos/examples/anteprima/studio.rs#L76-L95)).
   - **Problema**:
     - In [kosmos-studio-scuro.png](docs/screenshots/k4/kosmos-studio-scuro.png) in alto a sinistra dentro il grafico compare una legenda testuale con 7 righe (`f(x)`, `secante`, `tangente`, `tangente`, `a`, `b`, `c`, `c`, con voci duplicate), assente nel riferimento ([anteprima.html](docs/anteprima.html#L744-L758)).
     - Ogni segmento/punto riceve un indice `p.series(i)` diverso (le due tangenti hanno colori diversi turchese e rosa; i punti `a`, `b`, `c` hanno colori spaiati e raggio minuscolo `2.5px` senza etichetta sul punto), mentre nel riferimento `f(x)` è `accent` (`3px`), la secante è `highlight` (`gold`) tratteggiata, entrambe le tangenti e i punti `c` (con etichetta `"c"` sopra) sono `ok` (`good`, cerchio `r=6px` con bordo `surface`), e i punti `a, b` sono `highlight` (`r=6px` con etichette `"a"`, `"b"`).
     - Il fondo del plot usa `p.desk` (`#0A0C11`) invece di `p.surface` (`#151922`).
   - **Correzione (Libreria + Schermata)**: in [`Series`](crates/kosmos/src/plot/series.rs#L19) e [`PlotState`](crates/kosmos/src/plot/state.rs) aggiungere il supporto opzionale a `.color(Hsla)`, `.point_label(&str)` e `.show_legend(bool)` (oppure omettere dalla legenda le serie con nome vuoto o duplicato), aumentare il raggio `Scatter` a `px(5.5)` con contorno `p.surface` da `px(2.)` e lo spessore linea a `px(2.5)` in [`render.rs`](crates/kosmos/src/plot/render.rs#L167-L219). In [`Studio::redraw`](crates/kosmos/examples/anteprima/studio.rs#L83-L89) impostare i colori semantici (`p.accent` per `f(x)`, `p.highlight` per secante e `a, b`, `p.ok` per tangenti e `c`) e nascondere la legenda sovrapposta.

3. **[MEDIA] Avatar del tutor AI mostra un cerchio con la lettera `"A"` invece del badge quadrato stondato con `Sparkles`**
   - **Dove**: **Schermata** — [`Studio::render`](crates/kosmos/examples/anteprima/studio.rs#L192).
   - **Problema**: `Avatar::new("AI").size(px(30.))` estrae l'iniziale `"A"` su un cerchio. Nel riferimento ([anteprima.html](docs/anteprima.html#L204)) `.msg .av` è un quadrato `30×30px` con `border-radius: 11px`, gradiente `145°` `accent` → `highlight` e icona `IconName::Sparkles` (`16px`, colore `on_accent`).
   - **Correzione (Schermata)**: sostituire `Avatar::new("AI").size(px(30.))` in [`studio.rs`](crates/kosmos/examples/anteprima/studio.rs#L192) con un `div().size(px(30.)).flex_none().flex().items_center().justify_center().rounded(px(11.)).bg(linear_gradient(145., linear_color_stop(p.accent, 0.), linear_color_stop(mix(p.accent, p.highlight, 0.5), 1.))).child(icon(IconName::Sparkles).size(px(16.)).color(p.on_accent))`.

4. **[MEDIA] Formula `f′(c)` priva del riquadro `p.raised` e citazione «Bramanti, p. 212» / «Vedi profilo» difformi**
   - **Dove**: **Schermata** — [`Studio::render`](crates/kosmos/examples/anteprima/studio.rs#L187-L189) e [`lato::panel`](crates/kosmos/examples/anteprima/studio/lato.rs#L78-L84).
   - **Problema**:
     - La formula in [`studio.rs`](crates/kosmos/examples/anteprima/studio.rs#L187) è testo semplice senza il contenitore `math[display="block"]` (`padding: 12px; border-radius: 16px; background: var(--surface-2)` in [anteprima.html](docs/anteprima.html#L208)).
     - Nella terza card laterale «Come ti sto spiegando» ([`lato.rs`](crates/kosmos/examples/anteprima/studio/lato.rs#L83)), `Button::new("see-profile", "Vedi profilo").ghost()` appare come testo grigio isolato invece di una pillola `Tone::Accent` (`background: var(--accent-soft); color: var(--accent)` in [anteprima.html](docs/anteprima.html#L534)).
   - **Correzione (Schermata)**: in [`studio.rs`](crates/kosmos/examples/anteprima/studio.rs#L187) aggiungere `.p_3().rounded(s.r_md).bg(p.raised)` al `div` della formula; in [`lato.rs`](crates/kosmos/examples/anteprima/studio/lato.rs#L83) sostituire il bottone ghost con `Pill::new("Vedi profilo").tone(Tone::Accent)`.

5. **[MEDIA] Campo di testo nel composer con bordo e sfondo propri («pillola dentro la pillola»)**
   - **Dove**: **Schermata** ([`Studio::render`](crates/kosmos/examples/anteprima/studio.rs#L212)) + **Libreria** ([`Field`](crates/kosmos/src/components/field.rs#L45-L63)).
   - **Problema**: in [kosmos-studio-scuro.png](docs/screenshots/k4/kosmos-studio-scuro.png) `Field::new(&self.ask)` disegna un bordo `p.line_strong` e uno sfondo `p.raised` dentro la barra `.composer`, mentre nel riferimento ([anteprima.html](docs/anteprima.html#L243)) l'input nel composer è nudo (`border: 0; background: none`).
   - **Correzione (Libreria + Schermata)**: aggiungere un metodo `.bare()` su [`Field`](crates/kosmos/src/components/field.rs#L18-L39) (senza sfondo `p.raised` né `border_1`) e usarlo in [`studio.rs`](crates/kosmos/examples/anteprima/studio.rs#L212).

---

### 3. Schermata `ripasso`
Confronto: [anteprima.html](docs/anteprima.html#L540-L558) vs [kosmos-ripasso-scuro.png](docs/screenshots/k4/kosmos-ripasso-scuro.png) · Codice: [ripasso.rs](crates/kosmos/examples/anteprima/ripasso.rs).

1. **[ALTA] Domanda e risposta della flashcard troppo piccole (`15px` e `12px`), gerarchia visiva piatta**
   - **Dove**: **Schermata** — [`Ripasso::render`](crates/kosmos/examples/anteprima/ripasso.rs#L50-L70).
   - **Problema**: sulla fronte della carta `"Enuncia il teorema di Rolle"` usa `.text_size(s.title)` = **`15px`** (contro **`21px`** in [anteprima.html](docs/anteprima.html#L313)), risultando quasi indistinguibile dall'eyebrow `"ANALISI 1 · ENUNCIATO"` (`12.5px`) sopra e dal suggerimento `"Tocca per girare"` (`12.5px`) sotto. Ancora peggio sul retro (riga 54): la risposta usa `s.title * 0.8` = **`12px`** (contro **`16px`** in [anteprima.html](docs/anteprima.html#L314)), diventando più piccola dell'etichetta `"RISPOSTA"` (`12.5px`)!
   - **Correzione (Schermata)**: in [`ripasso.rs`](crates/kosmos/examples/anteprima/ripasso.rs#L53-L59) impostare la domanda a `.text_size(px(21.)).line_height(relative(1.3))`, la risposta a `.text_size(px(16.)).line_height(relative(1.55))` e gli eyebrow `"ANALISI 1 · ENUNCIATO"` / `"RISPOSTA"` a `.text_size(px(11.5))`.

2. **[MEDIA] Bottoni di voto (`Di nuovo`, `Difficile`, `Bene`, `Facile`) con gap interno assente e testo secondario troppo grande**
   - **Dove**: **Schermata** — [`Ripasso::render`](crates/kosmos/examples/anteprima/ripasso.rs#L91-L113).
   - **Problema**: i 4 bottoni hanno `text_size` implicita `14px` e sotto-etichetta `12.5px` senza `.gap_0p5()`; nel riferimento ([anteprima.html](docs/anteprima.html#L318-L320)) il label è `13px` semibold e il tempo (`1 min`, `6 min`, `1 g`, `4 g`) è `11.5px` medium con `gap: 2px`.
   - **Correzione (Schermata)**: in [`ripasso.rs`](crates/kosmos/examples/anteprima/ripasso.rs#L97-L112) aggiungere `.gap_0p5().text_size(px(13.))` al bottone e `.text_size(px(11.5)).font_weight(FontWeight::MEDIUM)` alla durata.

---

### 4. Schermata `strumenti`
Confronto: [anteprima.html](docs/anteprima.html#L560-L597) vs [kosmos-strumenti-scuro.png](docs/screenshots/k4/kosmos-strumenti-scuro.png) · Codice: [strumenti.rs](crates/kosmos/examples/anteprima/strumenti.rs).

1. **[ALTA] Griglie degli strumenti spezzate su 3 colonne + 1 carta orfana a capo invece di 4 colonne per riga**
   - **Dove**: **Libreria** ([`CardGrid`](crates/kosmos/src/modules/grid.rs#L10-L52), [`athena.rs`](crates/kosmos/src/presets/athena.rs#L83)) + **Schermata** ([`Strumenti::render`](crates/kosmos/examples/anteprima/strumenti.rs#L103)).
   - **Problema**: in [kosmos-strumenti-scuro.png](docs/screenshots/k4/kosmos-strumenti-scuro.png) sia «Calcolo e grafici» sia «Fisica» dispongono 3 card sulla prima riga e mandano la quarta (`Scena 3D` e `Dinamica dei corpi`) da sola sulla riga successiva. Ciò accade perché `available_width` a 1280px è `1280 - 236 - 56 = 988px` e [`grid_columns`](crates/kosmos/src/modules/layout.rs#L19-L26) con `card_min_w = 272px` e `gap = 16px` calcola `floor((988 + 16) / 288) = 3` (servirebbero `1136px` per 4 colonne!). Oltre a rompere la griglia 4×1 del riferimento ([anteprima.html](docs/anteprima.html#L267)), le due righe extra raddoppiano l'altezza del catalogo e spingono «Calcolo simbolico» e «Moto del proiettile» fuori dalla finestra.
   - **Correzione (Libreria)**: in [`athena.rs`](crates/kosmos/src/presets/athena.rs#L83) ridurre `card_min_w` da `px(272.)` a `px(220.)` (e in [`mono.rs`](crates/kosmos/src/presets/mono.rs#L83) da `px(260.)` a `px(220.)`), oppure aggiungere `.min_card_w(Pixels)` su [`CardGrid`](crates/kosmos/src/modules/grid.rs#L10-L36). Con `220px`, `floor((988 + 16) / 236) = 4` colonne esatte sia in `strumenti` sia in `materie`.

2. **[ALTA] «Calcolo simbolico» e «Moto del proiettile» impilati verticalmente anziché affiancati, e «Moto del proiettile» reso con `Workbench` (console + split) invece della card simulatore del riferimento**
   - **Dove**: **Schermata** — [`Strumenti::render`](crates/kosmos/examples/anteprima/strumenti.rs#L116-L127).
   - **Problema**: nel riferimento ([anteprima.html](docs/anteprima.html#L268,L577-L596)) sotto il catalogo c'è una griglia a 2 colonne affiancate (`1fr 1.15fr`): a sinistra la card «Calcolo simbolico» e a destra la card «Moto del proiettile» (header con icona `Target`, `60 fps`, bottoni `Pause`/`RotateCcw`, grafico traiettoria con vettore velocità `v`, 2 slider orizzontali `Velocità iniziale` e `Angolo`, e 3 box `.ro` `Gittata`, `Altezza max`, `Tempo di volo`). In `strumenti.rs:127` sono invece impilati uno sotto l'altro e per il proiettile viene usato [`Workbench`](crates/kosmos/src/modules/workbench.rs#L89) alto `720px` (con `ParamInspector` laterale da `340px`, bottone `Esegui` e `Console` terminale a comparsa), completamente invisibile sotto la piega.
   - **Correzione (Schermata)**: in [`strumenti.rs`](crates/kosmos/examples/anteprima/strumenti.rs#L116-L127) affiancare in un `div().flex().items_start().gap_3p5()` la `Card` «Calcolo simbolico» (`flex_1`) e una `Card` «Moto del proiettile» (`flex_1`) che contenga: intestazione con `.ico.warn` `Target` + controlli play/reset, [`Plot`](crates/kosmos/src/plot/render.rs#L25) alto `px(220.)`, i due [`Slider`](crates/kosmos/src/components/slider.rs#L13) (`Velocità iniziale 22 m/s`, `Angolo 52°`) e i 3 readout compatti in riga (`Gittata`, `Altezza max`, `Tempo di volo` su fondo `p.raised`).

3. **[MEDIA] Card strumento selezionata priva del bordo `2px` in accento (`aria-pressed="true"`)**
   - **Dove**: **Schermata** — [`Strumenti::render`](crates/kosmos/examples/anteprima/strumenti.rs#L87-L103).
   - **Problema**: nel riferimento ([anteprima.html](docs/anteprima.html#L262)) la card attiva (`Calcolo simbolico` e `Moto del proiettile`) ha un contorno `2px var(--accent)` sulla card intera e mantiene il quadratino icona con fondo tenue `p.soft(c)`; in [kosmos-strumenti-scuro.png](docs/screenshots/k4/kosmos-strumenti-scuro.png) la card non ha alcun bordo attivo e viene invece invertito il colore del quadratino icona (`if on { c } else { p.soft(c) }`).
   - **Correzione (Schermata + Libreria)**: aggiungere `.selected(bool)` su [`Card`](crates/kosmos/src/components/card.rs#L8-L34) (che applica `.border_2().border_color(p.accent)`), oppure in [`strumenti.rs`](crates/kosmos/examples/anteprima/strumenti.rs#L87-L103) rendere le 4 card con `div().flex().gap_2p5()` di `Card` dotate di `.when(on, |d| d.border_2().border_color(p.accent))`, lasciando sempre l'icona con `.bg(p.soft(c))` e `.color(c)`.

4. **[MEDIA] Titoli di gruppo «Calcolo e grafici» e «Fisica» resi come `SectionHeader` (`15px` bianco) anziché eyebrow maiuscolo (`11.5px` `fg3`), icona `Molle e oscillatori` errata e bottone «Cerca uno strumento» senza bordo/azione**
   - **Dove**: **Schermata** — [`Strumenti::render`](crates/kosmos/examples/anteprima/strumenti.rs#L20,L84,L103).
   - **Problema**: `SectionHeader::new(*title)` disegna un titolo `15px` `p.fg` invece di un eyebrow maiuscolo `11.5px` `p.fg3` ([anteprima.html](docs/anteprima.html#L563,L570)); «Molle e oscillatori» usa `IconName::Activity` invece di `IconName::Waves`; il bottone «Cerca uno strumento» usa `.ghost()` (senza sfondo né bordo) e non apre la palette comandi.
   - **Correzione (Schermata)**: in [`strumenti.rs`](crates/kosmos/examples/anteprima/strumenti.rs#L20,L84,L103) usare `IconName::Waves`, sostituire `SectionHeader::new(*title)` con `div().text_size(px(11.5)).font_weight(FontWeight::SEMIBOLD).text_color(p.fg3).child(title.to_uppercase())` e per `"find-tool"` usare `Button::new("find-tool", "Cerca uno strumento").icon(IconName::Search).on_click(|_, w, cx| w.dispatch_action(kosmos::overlays::OpenPalette.boxed_clone(), cx))`.

---

### 5. Schermata `materie`
Confronto: [anteprima.html](docs/anteprima.html#L599-L617) vs [kosmos-materie-scuro.png](docs/screenshots/k4/kosmos-materie-scuro.png) · Codice: [materie.rs](crates/kosmos/examples/anteprima/materie.rs).

1. **[ALTA] Le 4 card delle materie vanno su 3 colonne + 1 orfana (`Chimica generale` da sola sulla seconda riga) e tagliano la dropzone in basso**
   - **Dove**: **Libreria** ([`athena.rs`](crates/kosmos/src/presets/athena.rs#L83), [`CardGrid`](crates/kosmos/src/modules/grid.rs#L52)) + **Schermata** ([`Materie::render`](crates/kosmos/examples/anteprima/materie.rs#L82)).
   - **Problema**: in [kosmos-materie-scuro.png](docs/screenshots/k4/kosmos-materie-scuro.png) `Chimica generale` finisce a capo da sola sulla seconda riga (lasciando due terzi della riga vuoti) invece di allinearsi in una riga da 4 card come nel riferimento ([anteprima.html](docs/anteprima.html#L285): `repeat(auto-fill, minmax(210px, 1fr))`). La riga extra spinge inoltre in basso la card «Fonti di Fisica 1» tagliando il bordo inferiore della dropzone tratteggiata.
   - **Correzione (Libreria)**: come indicato per `strumenti`, portare `card_min_w` in [`athena.rs`](crates/kosmos/src/presets/athena.rs#L83) a `px(220.)` dispone tutte e 4 le materie su una sola riga e fa rientrare per intero la dropzone nella finestra 1280×820.

2. **[ALTA] Barre di avanzamento delle 4 materie tutte blu (`p.accent`) invece del colore della singola materia (`p.series(i)`)**
   - **Dove**: **Libreria** ([`ProgressBar`](crates/kosmos/src/components/progress.rs#L14-L68)) + **Schermata** ([`Materie::render`](crates/kosmos/examples/anteprima/materie.rs#L42)).
   - **Problema**: in [kosmos-materie-scuro.png](docs/screenshots/k4/kosmos-materie-scuro.png) `Fisica 1` (arancione), `Geometria e algebra` (turchese) e `Chimica generale` (rosa) hanno tutte la barra di avanzamento blu `Tone::Accent`, perché [`ProgressBar`](crates/kosmos/src/components/progress.rs#L14) non espone il metodo `.color(Hsla)` (presente invece su [`ProgressRing`](crates/kosmos/src/components/progress.rs#L119)). Nel riferimento ([anteprima.html](docs/anteprima.html#L292)) ogni barra ha il colore `--c` della propria materia.
   - **Correzione (Libreria + Schermata)**: aggiungere `color: Option<Hsla>` e il builder `pub fn color(mut self, c: Hsla) -> Self` a [`ProgressBar`](crates/kosmos/src/components/progress.rs#L14-L66) (usando `self.color.unwrap_or_else(|| self.tone.color(&p))` alla riga 65), e in [`materie.rs`](crates/kosmos/examples/anteprima/materie.rs#L42) chiamare `ProgressBar::new(Some(sub.progress)).color(c).id(("subject-bar", i))`.

3. **[MEDIA] Metadati della materia (`9 fonti`, `142 concetti`, `68%`) spalmati con `justify_between` e icona di «Geometria e algebra»**
   - **Dove**: **Schermata** — [`Materie::render`](crates/kosmos/examples/anteprima/materie.rs#L44-L50) e [`SUBJECTS`](crates/kosmos/examples/anteprima/dati.rs#L18).
   - **Problema**: `.justify_between()` allontana i 3 dati agli estremi della card; nel riferimento ([anteprima.html](docs/anteprima.html#L291)) `.scard .meta` usa `gap: 10px` allineato a sinistra, il `.glyph` è `44×44px` (`rounded(px(15.))`) e l'icona di Geometria è `Grid3x3` invece di `LayoutGrid`.
   - **Correzione (Schermata)**: in [`materie.rs`](crates/kosmos/examples/anteprima/materie.rs#L33,L46) sostituire `.size_10()` con `.size(px(44.)).rounded(px(15.))` e `.justify_between()` con `.gap_2p5()`; in [`dati.rs`](crates/kosmos/examples/anteprima/dati.rs#L18) usare `IconName::Grid3x3`.

---

### 6. Schermata `profilo`
Confronto: [anteprima.html](docs/anteprima.html#L619-L628) vs [kosmos-profilo-scuro.png](docs/screenshots/k4/kosmos-profilo-scuro.png) · Codice: [profilo.rs](crates/kosmos/examples/anteprima/profilo.rs).

1. **[ALTA] La pillola `probabile` della prima card esce fuori dal bordo destro e viene tagliata/sovrapposta dalla seconda card (`probab`)**
   - **Dove**: **Schermata** — [`Profilo::render`](crates/kosmos/examples/anteprima/profilo.rs#L50).
   - **Problema**: in [kosmos-profilo-scuro.png](docs/screenshots/k4/kosmos-profilo-scuro.png) il titolo `"Capisci meglio partendo da un esempio"` è dentro un `div()` privo di `.flex_1().min_w_0()`. In Flexbox la sua `min-width` automatica resta pari all'intera frase su una riga, spingendo il fratello `Pill::new("probabile")` fuori dalla prima card e sotto la card `"Studi meglio la sera"`.
   - **Correzione (Schermata)**: in [`profilo.rs`](crates/kosmos/examples/anteprima/profilo.rs#L50) aggiungere `.flex_1().min_w_0()` al `div()` del testo del tratto:
     `div().flex_1().min_w_0().font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(text)`.

2. **[MEDIA] Indicatore sulla barra di incertezza (`.unc`) disegnato come stanghetta `4×12px` invece di pallino circolare `14×14px` con anello `surface`, e banda priva di contorno**
   - **Dove**: **Schermata** — [`Profilo::render`](crates/kosmos/examples/anteprima/profilo.rs#L42-L45).
   - **Problema**: in [kosmos-profilo-scuro.png](docs/screenshots/k4/kosmos-profilo-scuro.png) il punto di stima è un trattino verticale `w(px(4.)).h_3()`. Nel riferimento ([anteprima.html](docs/anteprima.html#L326-L328)) la traccia `.unc` è alta `10px` (`p.press`), la `.band` ha un bordo interno `1px` `color-mix(in oklab, var(--accent) 40%, transparent)` e il punto `.pt` è un cerchio `14×14px` con bordo `3px var(--surface)`.
   - **Correzione (Schermata)**: in [`profilo.rs`](crates/kosmos/examples/anteprima/profilo.rs#L42-L45) portare `track` a `.h(px(10.)).bg(p.press)`, aggiungere `.border_1().border_color(tone.color(&p).opacity(0.4))` alla banda e sostituire il cursore con `.top(px(-2.)).ml(px(-7.)).size(px(14.)).rounded_full().bg(tone.color(&p)).border(px(3.)).border_color(p.surface)`.

3. **[MEDIA] Azioni «Non è vero» e «Modifica» rese come `Button::ghost()` trasparente invece di chip su `p.raised`**
   - **Dove**: **Schermata** — [`Profilo::render`](crates/kosmos/examples/anteprima/profilo.rs#L62-L64).
   - **Problema**: usando `.ghost()` i pulsanti `"Non è vero"` e `"Modifica"` non hanno sfondo né bordo e si confondono con la riga metadati; nel riferimento ([anteprima.html](docs/anteprima.html#L624-L626)) sono pillole compatte con `background: var(--surface-2); color: var(--fg-2)`.
   - **Correzione (Schermata)**: in [`profilo.rs`](crates/kosmos/examples/anteprima/profilo.rs#L62-L64) rimuovere `.ghost()` (usando la variante `Secondary` su `p.raised`) con `.size(ButtonSize::Sm)`.

---

### Voti di fedeltà per schermata (1–10)

| Schermata | Voto | Motivazione sintetica |
| :--- | :---: | :--- |
| **Oggi** | **7,5 / 10** | Struttura e ritmo molto vicini al riferimento, ma penalizzata dal taglio in basso di «Le tue materie», dall'a-capo rotto nelle formule di «Dubbi sulla lettura» e dai valori stat/hero a `15px`. |
| **Studio** | **6,0 / 10** | Layout a due colonne ben impostato, ma il grafico taglia fuori slider `a/b`, badge di verifica e tutto il box «Prova tu», e il `Plot` mostra una legenda duplicata a 7 righe con stili serie non conformi. |
| **Ripasso** | **8,0 / 10** | Pulita e fedele nel layout; perde punti quasi solo per la scala tipografica della domanda (`15px` vs `21px`) e della risposta (`12px` vs `16px`). |
| **Strumenti** | **4,5 / 10** | La griglia 3+1 invece di 4 colonne e l'uso di `Workbench` impilato invece del doppio pannello affiancato (CAS + simulatore proiettile) alterano profondamente la schermata. |
| **Materie** | **7,0 / 10** | Molto buona la sezione fonti; penalizzata dalla griglia 3+1 (`Chimica generale` a capo da sola) e dalle `ProgressBar` tutte blu anziché colorate per materia. |
| **Profilo** | **6,5 / 10** | Struttura chiara, ma l'overflow della pill `probabile` sotto la card adiacente è un difetto visivo evidente, insieme al cursore a stanghetta anziché circolare. |

---

### I 5 interventi a maggior resa complessivi (con i Top 3 prioritari)

1. **[TOP 1 · Libreria] Portare `card_min_w` da `272px` a `220px` in [`athena.rs`](crates/kosmos/src/presets/athena.rs#L83) e ridurre gap/padding verticali di [`Page`](crates/kosmos/src/modules/page.rs#L126-L130)**: risolve in un colpo solo le griglie spezzate 3+1 in **Strumenti** e **Materie** e recupera lo spazio verticale che oggi taglia in basso «Le tue materie» in **Oggi** e la dropzone in **Materie**.
2. **[TOP 2 · Schermata + Libreria] Compattare il blocco grafico in [`studio.rs`](crates/kosmos/examples/anteprima/studio.rs#L152) (`h(px(210.))`), affiancare CAS + Simulatore in [`strumenti.rs`](crates/kosmos/examples/anteprima/strumenti.rs#L116-L127) e aggiungere colori/visibilità legenda a [`Plot`](crates/kosmos/src/plot/render.rs#L158-L189)**: riporta sopra la piega gli slider `a/b`, il badge «Calcolato dal motore», il box «Prova tu» e il banco «Moto del proiettile», eliminando la legenda duplicata a 7 voci.
3. **[TOP 3 · Libreria] Correggere il fondo di [`AppShell`](crates/kosmos/src/modules/shell.rs#L135-L182) (`p.bg` invece di `p.desk`, niente `border_b_1` con `card_shadow`) e completare Titlebar/Rail in [`main.rs`](crates/kosmos/examples/anteprima/main.rs#L53-L70) e [`dati.rs`](crates/kosmos/examples/anteprima/dati.rs#L22-L41)**: riallinea tutte e 6 le schermate (e soprattutto il tema chiaro [kosmos-oggi-chiaro.png](docs/screenshots/k4/kosmos-oggi-chiaro.png)) con il vero guscio di Athena (logo `.owl`, `Sincronizzato`, `Bell`, `Avatar`, icone rail corrette, eyebrow `MATERIE`, `Audio` e `Impostazioni`).
4. **[4 · Schermata] Correggere i due bug di layout Flexbox in [`profilo.rs`](crates/kosmos/examples/anteprima/profilo.rs#L50) (`.flex_1().min_w_0()` sul titolo per fermare l'overflow di `probabile`) e in [`oggi.rs`](crates/kosmos/examples/anteprima/oggi.rs#L194-L204) (testo e formule in «Dubbi sulla lettura»)**: elimina i due difetti di impaginazione del testo più vistosi.
5. **[5 · Libreria + Schermate] Aggiungere `.color(Hsla)` a [`ProgressBar`](crates/kosmos/src/components/progress.rs#L14-L66), ristabilire le scale tipografiche (`22px` hero e `26px` stat in `oggi.rs`, `21px`/`16px` in `ripasso.rs`) e usare `ButtonVariant::Secondary` (`p.raised` + `p.line`) al posto di `.ghost()`**: restituisce colore alle barre delle materie, gerarchia ai titoli/numeri e affordance ai bottoni secondari.

---

### Ciò che funziona già e va preservato
- **Architettura a token e commutazione di tema (`presets::athena` / `presets::riftgate_mono`)**: la separazione tra viste e token in [`tokens.rs`](crates/kosmos/src/tokens.rs) è pulitissima; [kosmos-oggi-mono.png](docs/screenshots/k4/kosmos-oggi-mono.png) dimostra che lo stesso codice passa da superfici morbide con ombra e controlli a pillola (Athena) a superfici dense con bordi `1px` e raggi ridotti (Riftgate Mono) senza una sola modifica nelle schermate.
- **Resa tipografica di `Geist` e `Geist Mono` e palette scura**: i toni `surface` (`#151922`), `raised` (`#1B202B`), `accent` (`#86B8FF`), `highlight` (`#E2BC63`), `ok` (`#5DD6A2`) e `warn` (`#F2B65A`) hanno esattamente il calore, la morbidezza e il contrasto del riferimento HTML.
- **Componenti [`Pill`](crates/kosmos/src/components/badge.rs#L35), [`Segmented`](crates/kosmos/src/components/segmented.rs#L13), [`Slider`](crates/kosmos/src/components/slider.rs#L13) e [`ProgressRing`](crates/kosmos/src/components/progress.rs#L94)**: l'anello disegnato via `canvas` con estremi arrotondati, i badge semantici con `p.soft(...)` e il controllo segmentato `Spiega / Esercizi / Socratico` sono già indistinguibili dal riferimento.
