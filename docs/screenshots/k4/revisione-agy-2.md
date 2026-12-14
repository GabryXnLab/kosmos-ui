### Guscio comune (`AppShell`, `Titlebar`, `Rail` — trasversale a tutte le schermate e ai 3 temi)

- **Risolti dal 1° giro ([revisione-agy.md](docs/screenshots/k4/revisione-agy.md))**:
  - ✅ **Sfondo finestra e filetto titlebar**: [`AppShell::render`](crates/kosmos/src/modules/shell.rs#L134-L181) ora usa `.bg(p.bg)` al posto di `p.desk` e applica `.border_b_1()` solo quando `!s.card_shadow` (Mono). In [kosmos-oggi-chiaro.png](docs/screenshots/k4/kosmos-oggi-chiaro.png) la finestra ha finalmente un fondo continuo `#F6F7FA` senza stacchi.

- **Ancora aperti**:
  1. **[MEDIA] Titlebar incompleta a sinistra (manca il badge `.owl`) e a destra (mancano `Sincronizzato`, `Bell`, `Avatar`)**
     - **Dove**: **Libreria** ([`AppShell`](crates/kosmos/src/modules/shell.rs#L112-L138)) + **Schermata/Esempio** ([`Anteprima::render`](crates/kosmos/examples/anteprima/main.rs#L63-L70)).
     - **Problema**: a sinistra compare solo la scritta `"Athena"` senza il quadratino `.owl` (`28×28px`, raggio `10px`, gradiente `145°` `accent` → `highlight` con icona `Sparkles` `16px` color `on_accent`); al centro la ricerca ha `max_w(s.rail_w * 1.6)` (`377.6px`) invece di `520px`; a destra c'è solo l'ingranaggio invece di `StatusDot` `"Sincronizzato"`, `IconButton` `Bell` e `Avatar` `"G"` (`32px`).
     - **Correzione (Libreria + Esempio)**: aggiungere `.brand_icon(impl IntoElement)` a [`AppShell`](crates/kosmos/src/modules/shell.rs#L48-L65) e portare la `max_w` di `#kosmos-shell-search` (riga 112) a `px(520.)`; in [`main.rs`](crates/kosmos/examples/anteprima/main.rs#L68) passare `.action(StatusDot::new("Sincronizzato", Tone::Ok)).action(IconButton::new("bell", IconName::Bell)).action(Avatar::new("G").size(px(32.)))`.
  2. **[MEDIA] Icone della rail difformi, linea `.border_t_1()` al posto dell'eyebrow `MATERIE` e voci `Audio` / `Impostazioni` assenti in basso**
     - **Dove**: **Esempio** ([`Anteprima::render`](crates/kosmos/examples/anteprima/main.rs#L53-L60), [`rail_subjects`](crates/kosmos/examples/anteprima/dati.rs#L22-L41)) + **Libreria** ([`AppShell::render`](crates/kosmos/src/modules/shell.rs#L162)).
     - **Problema**: `Studio`, `Strumenti`, `Materie e fonti` usano `BookOpen`, `LayoutGrid`, `Folder` invece di `GraduationCap`, `Shapes`, `Library`; sopra le materie in [`shell.rs`](crates/kosmos/src/modules/shell.rs#L162) c'è un filetto `.border_t_1()` invece del titoletto `MATERIE` (`11px`, uppercase, `p.fg3`, semibold); i quadratini colore in [`dati.rs`](crates/kosmos/examples/anteprima/dati.rs#L37) sono cerchi `8×8px` invece di `9×9px` con `rounded(px(4.))`; mancano in fondo `Audio` (`Headphones`) e `Impostazioni` (`Settings2`).
     - **Correzione (Libreria + Esempio)**: in [`shell.rs`](crates/kosmos/src/modules/shell.rs#L162) rimuovere `.border_t_1()` dal `rail_footer` e aggiungere `.flex_1()`; in [`main.rs`](crates/kosmos/examples/anteprima/main.rs#L55-L58) usare `GraduationCap`, `Shapes`, `Library`; in [`dati.rs`](crates/kosmos/examples/anteprima/dati.rs#L25-L40) inserire l'eyebrow `"MATERIE"`, portare lo swatch a `.size(px(9.)).rounded(px(4.))` e aggiungere in coda `div().flex_1()` seguito dalle due [`NavItem`](crates/kosmos/src/components/nav.rs#L9) `Audio` e `Impostazioni`.

---

### 1. Schermata `oggi`
Confronto: [ref-oggi-scuro.png](docs/screenshots/k4/ref-oggi-scuro.png) vs [kosmos-oggi-scuro.png](docs/screenshots/k4/kosmos-oggi-scuro.png), [kosmos-oggi-chiaro.png](docs/screenshots/k4/kosmos-oggi-chiaro.png), [kosmos-oggi-mono.png](docs/screenshots/k4/kosmos-oggi-mono.png) · Codice: [oggi.rs](crates/kosmos/examples/anteprima/oggi.rs).

- **Risolti dal 1° giro**:
  - ✅ Titolo della hero card portato a `s.heading` (`22px`) con ombra `Elevation::Card` e bordo in Mono ([`oggi.rs`](crates/kosmos/examples/anteprima/oggi.rs#L99-L116)).
  - ✅ Stat card (`14`, `9`, `81%`) portate a `s.display` (`26px`), badge icona a `34×34px` e note (`≈ 22 min`, `record 12`, `7 giorni`) in font UI `Geist` ([`oggi.rs`](crates/kosmos/examples/anteprima/oggi.rs#L35-L44)).
  - ✅ Bottoni `"Correggi"`, `"È giusto così"` e `"Tutte"` ora usano `ButtonVariant::Secondary` (`p.raised` + `p.line`) e `"Inizia"` usa `ButtonSize::Sm` ([`oggi.rs`](crates/kosmos/examples/anteprima/oggi.rs#L166-L171,L246)).
  - ✅ Rapporto larghezze tra «Piano di oggi» e «Dubbi sulla lettura» portato a `0.555 : 0.445` (`1.25fr : 1fr`) ([`oggi.rs`](crates/kosmos/examples/anteprima/oggi.rs#L254)).
  - ✅ Ridotti `page_pad` (`20px`) e il gap di [`Page`](crates/kosmos/src/modules/page.rs#L126) (`16px`): in [kosmos-oggi-mono.png](docs/screenshots/k4/kosmos-oggi-mono.png) la card «Le tue materie» rientra ora interamente.

- **Scarti residui e regressioni**:
  1. **[ALTA · Regressione] La seconda formula `v = v₀ + a·t` in «Dubbi sulla lettura» sfonda la card ed esce tagliata fuori dal bordo destro della finestra (`v = `)**
     - **Dove**: **Schermata** — [`Oggi::render`](crates/kosmos/examples/anteprima/oggi.rs#L196-L203).
     - **Problema**: in [kosmos-oggi-scuro.png](docs/screenshots/k4/kosmos-oggi-scuro.png) e [kosmos-oggi-chiaro.png](docs/screenshots/k4/kosmos-oggi-chiaro.png) la seconda riga `.child(div().flex().items_center().gap_1().child("ma per un moto uniformemente accelerato dovrebbe essere").child(quote("v = v₀ + a·t", cx)).child("."))` è una riga flex non avvolgibile larga ~430px dentro una colonna che ora (col rapporto `0.555 / 0.445`) ha ~364px utili interni: il badge `v = v₀ + a·t` deborda fuori dalla card e viene troncato sul margine destro della finestra. Inoltre sulla prima riga `.gap_1()` lascia uno spazio tipografico errato prima della virgola (`v = v₀ + a·t² ,`).
     - **Correzione (Schermata)**: in [`oggi.rs`](crates/kosmos/examples/anteprima/oggi.rs#L201-L202) ripartire il testo sulle due righe come nel riferimento ([ref-oggi-scuro.png](docs/screenshots/k4/ref-oggi-scuro.png)) senza spazio prima di `,` e `.`:
       - Riga 1: `div().flex().items_center().child("Ho letto ").child(quote("v = v₀ + a·t²", cx)).child(", ma per un moto uniformemente")`
       - Riga 2: `div().flex().items_center().child("accelerato dovrebbe essere ").child(quote("v = v₀ + a·t", cx)).child(".")`
  2. **[ALTA · Parzialmente risolto] In tema Athena (`kosmos-oggi-scuro.png` e `kosmos-oggi-chiaro.png`) i 4 `ProgressRing` e le date d'esame in «Le tue materie» sono ancora tagliati a metà sul fondo**
     - **Dove**: **Schermata** ([`Oggi::render`](crates/kosmos/examples/anteprima/oggi.rs#L156,L170,L246)) + **Libreria** ([`Page::render`](crates/kosmos/src/modules/page.rs#L130)).
     - **Problema**: mancano ~38px verticali affinché gli anelli da `52px` (con le percentuali `68%`, `54%`, `71%`, `32%` e le scritte `Esame 14 gen`) siano interamente visibili come in [kosmos-oggi-mono.png](docs/screenshots/k4/kosmos-oggi-mono.png).
     - **Correzione (Schermata + Libreria)**: in [`oggi.rs`](crates/kosmos/examples/anteprima/oggi.rs#L170,L246) aggiungere `.size(ButtonSize::Sm)` ai bottoni `"Correggi"`, `"È giusto così"` e `"Tutte"` (risparmia `16px`) e portare il gap tra gli slot di `plan` (riga 156) da `.gap_3()` a `.gap_2()` (`8px`, come `.timeline { gap: 8px }` in [anteprima.html](docs/anteprima.html#L172), risparmia `12px`); in [`Page::render`](crates/kosmos/src/modules/page.rs#L130) usare `.pt_3().px(s.page_pad)` invece di `.p(s.page_pad)` (risparmia `8px`).
  3. **[BASSA] Raggio del badge icona nelle stat card `r_md` (`16px`) anziché `r_sm` (`12px`), e doppia alpha sull'anello `series[3]` in `kosmos-oggi-mono.png`**
     - **Dove**: **Schermata** ([`stat`](crates/kosmos/examples/anteprima/oggi.rs#L35)) + **Libreria** ([`mono.rs`](crates/kosmos/src/presets/mono.rs#L38), [`ProgressRing::render`](crates/kosmos/src/components/progress.rs#L187)).
     - **Problema**: in [`oggi.rs`](crates/kosmos/examples/anteprima/oggi.rs#L35) `.size(px(34.)).rounded(s.r_md)` rende il quadratino quasi tondo (`16px` su `34px`) invece di `12px` (`s.r_sm`); in [kosmos-oggi-mono.png](docs/screenshots/k4/kosmos-oggi-mono.png) l'anello `32%` ha ancora due pallini chiari agli estremi perché `series[3]` (`0x38D9FF8C`) è semitrasparente.
     - **Correzione (Schermata + Libreria)**: usare `.rounded(s.r_sm)` in [`oggi.rs`](crates/kosmos/examples/anteprima/oggi.rs#L35); usare un colore opaco per `series[3]` in [`mono.rs`](crates/kosmos/src/presets/mono.rs#L38,L64) (`hex(0x228BA3)` dark / `hex(0x4C95A4)` light).

---

### 2. Schermata `studio`
Confronto: [anteprima.html](docs/anteprima.html#L473-L538) vs [kosmos-studio-scuro.png](docs/screenshots/k4/kosmos-studio-scuro.png) · Codice: [studio.rs](crates/kosmos/examples/anteprima/studio.rs), [lato.rs](crates/kosmos/examples/anteprima/studio/lato.rs).

- **Risolti dal 1° giro**:
  - ✅ Formula `f′(c) = ( f(b) − f(a) ) / ( b − a )` racchiusa nel box `p.raised` ([`studio.rs`](crates/kosmos/examples/anteprima/studio.rs#L192)).
  - ✅ Slider `a` e `b` e badge `Calcolato dal motore · c ≈ −1,041   c ≈ 1,041` ora visibili sotto il grafico ([`studio.rs`](crates/kosmos/examples/anteprima/studio.rs#L158-L159)).
  - ✅ Aggiunti `.color()`, `.width()`, `.dashed()`, `.point_label()` e `.unlisted()` a [`Series`](crates/kosmos/src/plot/series.rs#L19-L68): curva `f(x)` blu, secante oro tratteggiata, tangenti verdi non duplicate in legenda ed etichette `a`, `b`, `c` sui punti.

- **Scarti residui e regressioni**:
  1. **[ALTA · Regressione] Il `Plot` sborda dal suo contenitore (`min_h(220)` contro `h(170)`) e gli slider `a` e `b` si sovrappongono ai numeri dell'asse X (`−2`, `−1`, `0`, `1`, `2`)**
     - **Dove**: **Libreria** ([`Plot::render`](crates/kosmos/src/plot/render.rs#L73)) + **Schermata** ([`Studio::render`](crates/kosmos/examples/anteprima/studio.rs#L157-L158)).
     - **Problema**: in [`studio.rs`](crates/kosmos/examples/anteprima/studio.rs#L157) il wrapper del grafico ha `.h(px(170.))`, ma [`Plot::render`](crates/kosmos/src/plot/render.rs#L73) impone `.min_h(px(220.))`. Il grafico deborda quindi di `50px` verso il basso e in [kosmos-studio-scuro.png](docs/screenshots/k4/kosmos-studio-scuro.png) le tracce degli slider `a` e `b` passano esattamente sopra le cifre `−2`, `−1`, `0`, `1`, `2` dell'asse X.
     - **Correzione (Libreria + Schermata)**: in [`Plot::render`](crates/kosmos/src/plot/render.rs#L73) rimuovere `.min_h(px(220.))` (o abbassarlo a `px(120.)`), così che il `Plot` rispetti l'altezza del contenitore padre.
  2. **[ALTA] Il box interattivo «Prova tu» (`Per f(x) = x² su [0, 2], quanto vale c?` + campo + bottone `Verifica`) resta tagliato fuori sotto la piega**
     - **Dove**: **Schermata** — [`Studio::render`](crates/kosmos/examples/anteprima/studio.rs#L157-L229).
     - **Problema**: in [kosmos-studio-scuro.png](docs/screenshots/k4/kosmos-studio-scuro.png) subito sotto `Calcolato dal motore` l'area `#chat` finisce e nasconde l'intero esercizio `try_box` (righe 160-188).
     - **Correzione (Schermata)**: una volta rimosso `min_h(px(220.))` da `Plot`, in [`studio.rs`](crates/kosmos/examples/anteprima/studio.rs#L157,L203,L229) impostare il wrapper del plot a `.h(px(155.))`, ridurre i gap di `#chat` da `.gap_4().pb_4()` a `.gap_2p5().pb_2()` e il padding esterno della vista (riga 229) da `.p(s.page_pad)` a `.px(s.page_pad).py_2p5()`, facendo rientrare per intero «Prova tu» sopra il composer.
  3. **[MEDIA] Nel grafico di Lagrange: tacca della secante arancione invece che oro nella legenda, fondo `p.desk` invece di `p.surface`, punti `a, b` bianchi anziché oro e raggio `2.5px` invece di `6px`**
     - **Dove**: **Libreria** ([`Plot::paint`](crates/kosmos/src/plot/render.rs#L133,L167-L193)) + **Schermata** ([`Studio::redraw`](crates/kosmos/examples/anteprima/studio.rs#L86-L94)).
     - **Problema**:
       - In [`plot/render.rs`](crates/kosmos/src/plot/render.rs#L193) la legenda usa `p.series(i)` invece di `s.color.unwrap_or_else(|| p.series(i))`, dipingendo la tacca di `secante` arancione (`series[1]`) mentre la linea è oro (`p.highlight`). Inoltre nel riferimento il grafico di Lagrange non ha legenda sovrapposta.
       - Alla riga 133 `w.paint_quad(fill(area, p.desk))` riempie l'area del grafico di nero `#0A0C11` invece di `p.surface` (`#151922`).
       - In [`studio.rs`](crates/kosmos/examples/anteprima/studio.rs#L92-L94) `a` e `b` usano `p.fg` invece di `p.highlight` e raggio default `2.5px` invece di `6px` con bordo `p.surface`.
     - **Correzione (Libreria + Schermata)**: in [`plot/render.rs`](crates/kosmos/src/plot/render.rs#L133,L168,L193) usare `p.surface` per il fondo di `area`, `s.color.unwrap_or_else(|| p.series(i))` nella legenda e `px(2.)` di bordo `p.surface` sui punti `Scatter`; in [`studio.rs`](crates/kosmos/examples/anteprima/studio.rs#L86-L94) aggiungere `.unlisted()` a `f(x)` e `secante`, `.width(11.)` a `dots` e usare `p.highlight` per `a` e `b`.
  4. **[MEDIA] Avatar del tutor AI (`"A"` su cerchio), bottone `"Vedi profilo"` (`ghost`) e input del composer con bordo/sfondo propri ancora invariati dal 1° giro**
     - **Dove**: **Schermata** ([`studio.rs`](crates/kosmos/examples/anteprima/studio.rs#L197,L217), [`lato.rs`](crates/kosmos/examples/anteprima/studio/lato.rs#L83)) + **Libreria** ([`Field`](crates/kosmos/src/components/field.rs#L18-L63)).
     - **Problema**: in [`studio.rs`](crates/kosmos/examples/anteprima/studio.rs#L197) `Avatar::new("AI")` mostra una `"A"` su cerchio invece del badge quadrato `30×30px` (`rounded(px(11.))`) con `Sparkles`; in [`lato.rs`](crates/kosmos/examples/anteprima/studio/lato.rs#L83) `Button::new("see-profile", "Vedi profilo").ghost()` è testo grigio su riga separata invece di una pillola `Tone::Accent`; nel composer (`studio.rs:217`) `Field::new(&self.ask)` disegna una «pillola dentro la pillola» con bordo e fondo `p.raised`.
     - **Correzione (Libreria + Schermata)**: aggiungere `.bare()` a [`Field`](crates/kosmos/src/components/field.rs#L18-L63) (senza `bg` né `border_1`) e usarlo in [`studio.rs`](crates/kosmos/examples/anteprima/studio.rs#L217); sostituire `Avatar::new("AI")` col badge `30×30px` `rounded(px(11.))` con `IconName::Sparkles`; in [`lato.rs`](crates/kosmos/examples/anteprima/studio/lato.rs#L83) usare `Pill::new("Vedi profilo").tone(Tone::Accent)`.

---

### 3. Schermata `ripasso`
Confronto: [anteprima.html](docs/anteprima.html#L540-L558) vs [kosmos-ripasso-scuro.png](docs/screenshots/k4/kosmos-ripasso-scuro.png) · Codice: [ripasso.rs](crates/kosmos/examples/anteprima/ripasso.rs).

- **Risolti dal 1° giro**:
  - ✅ Scala tipografica della domanda (`s.heading` = `22px`, `line_height(1.3)`) e della risposta (`s.text * 1.15` = `16.1px`, `line_height(1.55)`) ristabilita ([`ripasso.rs`](crates/kosmos/examples/anteprima/ripasso.rs#L54,L59)).
  - ✅ Bottoni di voto (`Di nuovo`, `Difficile`, `Bene`, `Facile`) allineati con `.gap_0p5()` e durata a `11.5px` `FontWeight::MEDIUM` ([`ripasso.rs`](crates/kosmos/examples/anteprima/ripasso.rs#L99-L114)).

- **Scarti residui**:
  1. **[BASSA] Eyebrow sulla flashcard a `12.5px` invece di `11.5px` e assenza del bordo `1px` in tema Mono sulla carta e sui 4 bottoni di voto**
     - **Dove**: **Schermata** — [`Ripasso::render`](crates/kosmos/examples/anteprima/ripasso.rs#L53,L58,L82,L104).
     - **Problema**: la carta `#flip` e i 4 pulsanti `rate` sono `div` manuali con `.shadow(...)` ma privi di `.when(!s.card_shadow, |d| d.border_1().border_color(p.line))`, risultando senza contorno in tema Mono; gli eyebrow `"ANALISI 1 · ENUNCIATO"` e `"RISPOSTA"` usano `s.text_sm` (`12.5px`) invece di `11.5px`.
     - **Correzione (Schermata)**: in [`ripasso.rs`](crates/kosmos/examples/anteprima/ripasso.rs#L53,L58,L82,L104) usare `.text_size(px(11.5))` sugli eyebrow e aggiungere `.when(!s.card_shadow, |d| d.border_1().border_color(p.line))` a `card` e a ciascun elemento di `rate`.

---

### 4. Schermata `strumenti`
Confronto: [anteprima.html](docs/anteprima.html#L560-L597) vs [kosmos-strumenti-scuro.png](docs/screenshots/k4/kosmos-strumenti-scuro.png), [kosmos-strumenti-mono.png](docs/screenshots/k4/kosmos-strumenti-mono.png) · Codice: [strumenti.rs](crates/kosmos/examples/anteprima/strumenti.rs).

- **Risolti dal 1° giro**:
  - ✅ Griglie «Calcolo e grafici» e «Fisica» disposte su **4 colonne** esatte grazie a `card_min_w: 230px` in [`athena.rs`](crates/kosmos/src/presets/athena.rs#L84) e `226px` in [`mono.rs`](crates/kosmos/src/presets/mono.rs#L84).
  - ✅ Rimosso `Workbench`: «Calcolo simbolico» e «Moto del proiettile» sono ora due `Card` affiancate con grafico traiettoria, slider e 3 readout ([`strumenti.rs`](crates/kosmos/examples/anteprima/strumenti.rs#L130-L160)).
  - ✅ Titoli di gruppo convertiti in eyebrow maiuscoli `CALCOLO E GRAFICI` e `FISICA` ([`strumenti.rs`](crates/kosmos/examples/anteprima/strumenti.rs#L116)).

- **Scarti residui e regressioni**:
  1. **[ALTA] Nella card «Moto del proiettile» lo slider `Angolo` (in scuro) e i 3 readout (`Gittata`, `Altezza max`, `Tempo di volo`) sono tagliati fuori dal bordo inferiore della finestra, e nel `Plot` l'etichetta `x (m)` è mozzata a metà**
     - **Dove**: **Schermata** ([`Strumenti::render`](crates/kosmos/examples/anteprima/strumenti.rs#L157-L159)) + **Libreria** ([`Plot::paint`](crates/kosmos/src/plot/render.rs#L154), [`MARGIN_BOTTOM`](crates/kosmos/src/plot/series.rs#L84)).
     - **Problema**:
       - In [kosmos-strumenti-scuro.png](docs/screenshots/k4/kosmos-strumenti-scuro.png) i due slider `Velocità iniziale` e `Angolo` sono impilati in colonna (`.flex_col()`) invece che affiancati sulla stessa riga come nel riferimento ([anteprima.html](docs/anteprima.html#L219,L590): `grid-template-columns: repeat(auto-fit, minmax(170px, 1fr))`), spingendo `Angolo` e i 3 box `Gittata` / `Altezza max` / `Tempo di volo` fuori dalla finestra 1280×820 (anche in [kosmos-strumenti-mono.png](docs/screenshots/k4/kosmos-strumenti-mono.png) i 3 readout sono invisibili).
       - In entrambi gli screenshot, sotto il tick `80` del grafico, l'etichetta `x (m)` è tagliata a metà perché [`Plot::paint`](crates/kosmos/src/plot/render.rs#L154) la disegna a `area.bottom() + px(5.) + ink.size * 1.5` (`+23.75px` + `16px` di altezza riga = `40px`), oltre i `30px` di [`MARGIN_BOTTOM`](crates/kosmos/src/plot/series.rs#L84).
     - **Correzione (Libreria + Schermata)**:
       - **Libreria**: in [`plot/series.rs`](crates/kosmos/src/plot/series.rs#L84) portare `MARGIN_BOTTOM` a `38.` (o in [`plot/render.rs`](crates/kosmos/src/plot/render.rs#L154) disegnare `x_label` a `point(area.right(), area.bottom() + px(16.))`).
       - **Schermata**: in [`strumenti.rs`](crates/kosmos/examples/anteprima/strumenti.rs#L141-L158) aggiungere `.flex_1()` alla closure `slider`, disporre i due slider affiancati in riga (`div().flex().gap_4().pt_2p5().child(slider(...)).child(slider(...))`) e ridurre l'altezza del `Plot` da `.h(px(220.))` a `.h(px(165.))`, rendendo immediatamente visibili `Gittata`, `Altezza max` e `Tempo di volo`.
  2. **[MEDIA] Card strumento selezionata priva del contorno `2px` in accento (`aria-pressed="true"`) e quadratino icona con colori invertiti**
     - **Dove**: **Libreria** ([`Card`](crates/kosmos/src/components/card.rs#L8-L65)) + **Schermata** ([`Strumenti::render`](crates/kosmos/examples/anteprima/strumenti.rs#L100-L115)).
     - **Problema**: in [kosmos-strumenti-scuro.png](docs/screenshots/k4/kosmos-strumenti-scuro.png) e [kosmos-strumenti-mono.png](docs/screenshots/k4/kosmos-strumenti-mono.png) le card attive (`Calcolo simbolico` e `Moto del proiettile`) non hanno il bordo `2px var(--accent)` del riferimento ([anteprima.html](docs/anteprima.html#L262)), ma invertono il colore del quadratino icona (`if on { c } else { p.soft(c) }`).
     - **Correzione (Libreria + Schermata)**: aggiungere `.selected(bool)` a [`Card`](crates/kosmos/src/components/card.rs#L8-L65) (che applica `.border_2().border_color(p.accent)`), oppure in [`strumenti.rs`](crates/kosmos/examples/anteprima/strumenti.rs#L112) lasciare il badge icona sempre con `.bg(p.soft(c))` / `.color(c)` e applicare il bordo `2px` `p.accent` alla card selezionata.
  3. **[MEDIA] Intestazioni di «Calcolo simbolico» e «Moto del proiettile» prive del badge `.ico` (`34×34px`), manca `60 fps`, bottone «Cerca uno strumento» ancora `.ghost()` e icona `Molle e oscillatori` ancora `Activity`**
     - **Dove**: **Schermata** — [`Strumenti::render`](crates/kosmos/examples/anteprima/strumenti.rs#L20,L97,L136,L154-L155).
     - **Problema**:
       - Nelle testate delle due card in basso (righe 136 e 154) le icone `Sigma` e `Target` non hanno il contenitore `.ico` (`34×34px`, `rounded(s.r_sm)`, `bg(p.soft(c))`), e a destra di «Moto del proiettile» manca la scritta `60 fps` (`fonts.mono`, `p.fg3`).
       - Alla riga 97 `Button::new("find-tool", "Cerca uno strumento").ghost()` non ha né sfondo `p.raised` né bordo `p.line` né azione `OpenPalette`; alla riga 20 «Molle e oscillatori» usa ancora `IconName::Activity` invece di `IconName::Waves`.
     - **Correzione (Schermata)**: in [`strumenti.rs`](crates/kosmos/examples/anteprima/strumenti.rs#L20,L97,L136,L154-L155) usare `IconName::Waves`, rimuovere `.ghost()` da `"find-tool"` collegandolo a `OpenPalette`, avvolgere `Sigma` e `Target` nel box `size(px(34.)).rounded(s.r_sm).bg(p.soft(...))` e aggiungere `div().font_family(k.theme.fonts.mono).text_size(s.text_sm).text_color(p.fg3).mr_1().child("60 fps")` prima di `"sim-pause"`.

---

### 5. Schermata `materie`
Confronto: [anteprima.html](docs/anteprima.html#L599-L617) vs [kosmos-materie-scuro.png](docs/screenshots/k4/kosmos-materie-scuro.png) · Codice: [materie.rs](crates/kosmos/examples/anteprima/materie.rs).

- **Risolti dal 1° giro**:
  - ✅ Le 4 card delle materie stanno ora tutte su una sola riga (4 colonne) e la dropzone in basso è interamente visibile.
  - ✅ Aggiunto `.color(Hsla)` a [`ProgressBar`](crates/kosmos/src/components/progress.rs#L33-L36): ogni materia ha ora la barra del proprio colore (`p.series(i)`).
  - ✅ Metadati `fonti` e `concetti` ravvicinati con `.gap_2p5()` ([`materie.rs`](crates/kosmos/examples/anteprima/materie.rs#L46)).

- **Scarti residui**:
  1. **[BASSA] Percentuale (`68%`, `54%`, `71%`, `32%`) spinta a destra con `.ml_auto()` anziché affiancata a `10px`, glyph `40×40px` invece di `44×44px` e icona di «Geometria e algebra» `LayoutGrid` invece di `Grid3x3`**
     - **Dove**: **Schermata** — [`Materie::render`](crates/kosmos/examples/anteprima/materie.rs#L33,L49) e [`SUBJECTS`](crates/kosmos/examples/anteprima/dati.rs#L18).
     - **Problema**: nel riferimento ([anteprima.html](docs/anteprima.html#L291,L603-L606)) `.scard .meta` allinea a sinistra tutti e 3 i metadati con `gap: 10px` (`9 fonti   142 concetti   68%`), mentre in [`materie.rs`](crates/kosmos/examples/anteprima/materie.rs#L49) `.ml_auto()` separa la percentuale sul bordo destro; il badge `.glyph` è `40×40px` (`.size_10()`) invece di `44×44px` (`rounded(px(15.))`) e in [`dati.rs`](crates/kosmos/examples/anteprima/dati.rs#L18) l'icona di Geometria è `LayoutGrid` anziché `Grid3x3`.
     - **Correzione (Schermata)**: in [`materie.rs`](crates/kosmos/examples/anteprima/materie.rs#L33,L49) sostituire `.size_10().rounded(s.r_md)` con `.size(px(44.)).rounded(px(15.))` e rimuovere `.ml_auto()`; in [`dati.rs`](crates/kosmos/examples/anteprima/dati.rs#L18) usare `IconName::Grid3x3`.

---

### 6. Schermata `profilo`
Confronto: [anteprima.html](docs/anteprima.html#L619-L628) vs [kosmos-profilo-scuro.png](docs/screenshots/k4/kosmos-profilo-scuro.png) · Codice: [profilo.rs](crates/kosmos/examples/anteprima/profilo.rs).

- **Risolti dal 1° giro**:
  - ✅ Risolto l'overflow della pill `probabile` grazie a `.flex_1().min_w_0()` sul titolo ([`profilo.rs`](crates/kosmos/examples/anteprima/profilo.rs#L50)).
  - ✅ Indicatore sulla barra di incertezza trasformato in pallino circolare `14×14px` con anello `p.surface` ([`profilo.rs`](crates/kosmos/examples/anteprima/profilo.rs#L45)).
  - ✅ Azioni `"Non è vero"` e `"Modifica"` portate a `ButtonVariant::Secondary` (`p.raised` + `p.line`) ([`profilo.rs`](crates/kosmos/examples/anteprima/profilo.rs#L62-L63)).

- **Scarti residui e regressioni**:
  1. **[ALTA · Regressione] Nella prima card («Capisci meglio partendo da un esempio») il bottone `"Non è vero"` deborda fuori dal margine destro della card**
     - **Dove**: **Schermata** — [`Profilo::render`](crates/kosmos/examples/anteprima/profilo.rs#L46-L69).
     - **Problema**: in [kosmos-profilo-scuro.png](docs/screenshots/k4/kosmos-profilo-scuro.png) la pillola del bottone `"Non è vero"` della prima card sporge di ~15px oltre il bordo destro della card! La larghezza interna della card è ~292px e la riga inferiore (`div().flex().items_center().justify_between().gap_2()`) non ha `.flex_wrap()`: la somma di icona + `"osservato in 14 sessioni"` (`~180px`) + `gap_2` (`8px`) + `Button` `ButtonSize::Sm` (`h = 30px`, `px = 15px`, `~110px`) supera i `292px` (e cliccando diventa `"Segnato come sbagliato"`, sfondando ancora di più). Inoltre, poiché il titolo della prima card va su 3 righe mentre gli altri due vanno su 2 righe, la barra di incertezza e il footer della prima card sono disallineati verticalmente rispetto alle altre due.
     - **Correzione (Schermata)**: in [`profilo.rs`](crates/kosmos/examples/anteprima/profilo.rs#L46-L69) aggiungere `.flex_1()` al `div` radice della card e `.mt_auto()` a `track` (così barre e righe inferiori si allineano sulle 3 card), e nella riga inferiore (riga 53) aggiungere `.flex_wrap()` (oppure rendere l'azione come chip compatto `px_2p5().py_1().rounded_full().bg(p.raised).border_1().border_color(p.line).text_size(px(12.)).text_color(p.fg2)` come `.cite` in [anteprima.html](docs/anteprima.html#L209,L624)).
  2. **[BASSA] Barra di incertezza alta `8px` (`h_2`) con pallino a `top(-4px)` decentrato di `1px` verso il basso e banda priva di filetto interno**
     - **Dove**: **Schermata** — [`Profilo::render`](crates/kosmos/examples/anteprima/profilo.rs#L42-L45).
     - **Problema**: con `h_2()` (`8px`) e pallino `14px` a `top(px(-4.))`, il pallino sporge di `4px` sopra e `2px` sotto (`14 - 8 - 4 = 2`). Nel riferimento ([anteprima.html](docs/anteprima.html#L326-L328)) `.unc` è alta `10px` (`p.press`), il pallino `14px` è centrato (`-2px` sopra e `-2px` sotto) e `.band` ha un bordo interno `1px` `tone.color(&p).opacity(0.4)`.
     - **Correzione (Schermata)**: in [`profilo.rs`](crates/kosmos/examples/anteprima/profilo.rs#L42-L45) cambiare `.h_2().bg(p.raised)` in `.h(px(10.)).bg(p.press)`, `.top(px(-4.))` in `.top(px(-2.))` e aggiungere `.border_1().border_color(tone.color(&p).opacity(0.4))` alla banda.

---

### Voti di fedeltà per schermata (1–10)

| Schermata | Voto (1° giro → 2° giro) | Motivazione sintetica |
| :--- | :---: | :--- |
| **Oggi** | 7,5 → **8,0 / 10** | Ottimi tema chiaro, gerarchia di hero/stat e bottoni; penalizzata dalla regressione di `v = v₀ + a·t` che esce tagliata dal bordo destro e dagli anelli in basso ancora mozzati in Athena. |
| **Studio** | 6,0 → **7,5 / 10** | Gran passo avanti su serie del grafico, formula e slider visibili; penalizzata dall'overflow di `Plot` (`min_h(220)` su `h(170)`) che sovrappone gli slider ai tick dell'asse X e lascia «Prova tu» fuori schermo. |
| **Ripasso** | 8,0 → **9,5 / 10** | Praticamente indistinguibile dal riferimento per proporzioni, tipografia e stati dei pulsanti di valutazione (manca solo il bordo in Mono e il guscio comune). |
| **Strumenti** | 4,5 → **8,0 / 10** | Risolti i due problemi strutturali maggiori (griglia a 4 colonne e doppio banco CAS + Proiettile affiancati); restano il taglio in basso dei 3 readout / `x (m)` e lo stato attivo `.selected` sulle card. |
| **Materie** | 7,0 → **9,2 / 10** | Tutte e 4 le materie su una riga, barre colorate per serie e sezione fonti + dropzone complete e ben spaziate. |
| **Profilo** | 6,5 → **7,8 / 10** | Risolti l'overflow di `probabile` e il cursore circolare, ma nella prima card il bottone `"Non è vero"` sporge oltre il bordo destro. |

---

### I 5 interventi a maggior resa complessivi (con i Top 3 prioritari)

1. **[TOP 1 · Libreria + Schermate `studio` e `strumenti`] Rimuovere `.min_h(px(220.))` da [`Plot::render`](crates/kosmos/src/plot/render.rs#L73), portare [`MARGIN_BOTTOM`](crates/kosmos/src/plot/series.rs#L84) a `38px` e affiancare i 2 slider in [`strumenti.rs`](crates/kosmos/examples/anteprima/strumenti.rs#L158)**: elimina la sovrapposizione tra gli slider `a/b` e i numeri dell'asse X in **Studio**, fa rientrare il box «Prova tu» in **Studio** e i 3 readout (`Gittata`, `Altezza max`, `Tempo di volo`) in **Strumenti**, e smette di tagliare a metà l'etichetta `x (m)`.
2. **[TOP 2 · Schermate `oggi` e `profilo`] Correggere i due debordamenti orizzontali in [`oggi.rs`](crates/kosmos/examples/anteprima/oggi.rs#L201-L202) (formula `v = v₀ + a·t` tagliata fuori finestra) e [`profilo.rs`](crates/kosmos/examples/anteprima/profilo.rs#L53-L68) (bottone `"Non è vero"` che esce dalla prima card)**: elimina gli unici due bug di testo/controlli che bucano il perimetro delle card.
3. **[TOP 3 · Schermata `oggi` + Libreria `Page`] Passare i 3 bottoni secondari a `ButtonSize::Sm` e `.gap_2()` nella timeline di [`oggi.rs`](crates/kosmos/examples/anteprima/oggi.rs#L156,L170,L246) + `.pt_3()` in [`Page::render`](crates/kosmos/src/modules/page.rs#L130)**: recupera i ~38px verticali necessari per mostrare interamente i 4 `ProgressRing` e le date d'esame in **Oggi** (scuro e chiaro) come già avviene in Mono.
4. **[4 · Libreria + Esempio] Completare Titlebar e Rail in [`shell.rs`](crates/kosmos/src/modules/shell.rs#L112-L163), [`main.rs`](crates/kosmos/examples/anteprima/main.rs#L53-L70) e [`dati.rs`](crates/kosmos/examples/anteprima/dati.rs#L22-L41)**: aggiunge il badge `.owl`, `Sincronizzato`, `Bell`, `Avatar("G")`, le icone rail `GraduationCap`/`Shapes`/`Library`, l'eyebrow `MATERIE` e le voci `Audio` e `Impostazioni` su tutte e 6 le schermate.
5. **[5 · Libreria + Schermata `strumenti`] Aggiungere `.selected(bool)` a [`Card`](crates/kosmos/src/components/card.rs#L8-L65) (bordo `2px` `p.accent`) e completare i dettagli di [`strumenti.rs`](crates/kosmos/examples/anteprima/strumenti.rs#L20,L97,L136,L154)** (badge `.ico` `34×34px` nelle testate CAS/Proiettile, `60 fps`, icona `Waves`, bottone `"Cerca uno strumento"` `Secondary`).

---

### Ciò che funziona già e va preservato
- **Griglia responsiva a 4 colonne e test di tenuta (`layout::tests::presets_give_four_columns_at_1280_with_rail`)**: la calibrazione di `card_min_w` e `page_pad` in [`athena.rs`](crates/kosmos/src/presets/athena.rs#L84-L85) e [`mono.rs`](crates/kosmos/src/presets/mono.rs#L84-L85) ha risolto in modo pulito e verificato le griglie di **Strumenti** e **Materie** su tutti i temi.
- **Continuità cromatica del guscio in tema chiaro, scuro e mono**: [kosmos-oggi-chiaro.png](docs/screenshots/k4/kosmos-oggi-chiaro.png) e [kosmos-strumenti-mono.png](docs/screenshots/k4/kosmos-strumenti-mono.png) mostrano una gerarchia di superfici (`bg` → `surface` → `raised`) nitida, coerente e priva di cuciture artificiali.
- **Estensione di [`Series`](crates/kosmos/src/plot/series.rs#L19-L68) e [`ProgressBar`](crates/kosmos/src/components/progress.rs#L14-L43)**: i builder `.color()`, `.width()`, `.dashed()`, `.point_label()` e `.unlisted()` hanno mantenuto l'API dichiarativa ed essenziale della libreria permettendo di riprodurre sia il grafico matematico di Lagrange sia le barre multicromatiche delle materie.
