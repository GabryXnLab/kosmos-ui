# Revisione UI/UX — Pagina Launcher (`ToolGrid`)

Confronto visivo e funzionale tra gli screenshot [launcher-s.png](file:///tmp/k18c/launcher-s.png) (tema scuro, 1280 px) e [launcher-c.png](file:///tmp/k18c/launcher-c.png) (tema chiaro, 1280 px), il mockup di riferimento [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html) e l'implementazione GPUI in Kosmos.

---

## Elenco dei difetti (ordinati per impatto sull'utente)

### 1. Palette categorica invertita su 6 categorie su 8 (Algebra, Analisi, Algebra lineare, Geometria, Fisica, Dati)
- **Gravità:** **ALTA**
- **Dove:**
  - Screenshot: [launcher-s.png](file:///tmp/k18c/launcher-s.png) e [launcher-c.png](file:///tmp/k18c/launcher-c.png) (chip di filtro, mini-card in *Recenti* e *Preferiti*, intestazioni e card di *Algebra*).
  - Mockup: [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L276-L285) (`CATS`).
  - Codice: [launcher.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/launcher.rs#L27-L36) e [launcher.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/launcher.rs#L78-L80).
- **Problema osservato:**
  Nel mockup ogni materia ha una tinta semantica fissa nella palette categorica (`t0`..`t7`): **Algebra** è viola (`t5`, `#A99BFF` scuro / `#6350DF` chiaro), **Analisi** è oro (`t4`), **Algebra lineare** è verde (`t7`), **Geometria** è acqua/teal (`t2`), **Fisica** è arancio (`t1`), **Dati** è rosa/malva (`t3`).
  In [launcher.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/launcher.rs#L79) le `ToolCategory` vengono istanziate senza `.tint(...)`, quindi [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L221-L223) assegna `Tint::Series(ci)` in base all'ordine posizionale `0..7`. Di conseguenza:
  - *Algebra* (`Disequazioni`, `Equazioni`, `Sistemi`, `Semplifica`) appare arancio (`s1`) invece che viola (`s5`);
  - in [launcher-c.png](file:///tmp/k18c/launcher-c.png) nei *Preferiti*, *Studio di funzione* (*Analisi*) è verde acqua anziché oro, *Formule fisiche* (*Fisica*) è viola anziché arancio, e *Sistema lineare* (*Algebra lineare*) è rosa anziché verde.
  Questo rompe la codifica cromatica per materia condivisa con il resto di Athena.
- **Correzione concreta:**
  In [launcher.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/launcher.rs#L27-L36) aggiungere l'indice di serie esplicito a ciascuna tupla di `CATEGORIE` secondo la mappa `[0, 5, 4, 7, 2, 1, 6, 3]` (Calcolo → `0`, Algebra → `5`, Analisi → `4`, Algebra lineare → `7`, Geometria → `2`, Fisica → `1`, Simulazioni → `6`, Dati → `3`) e invocare `.tint(serie)` in `catalogo()` ([launcher.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/launcher.rs#L79)).

---

### 2. Campo di ricerca: assenza totale di stato `:focus-within`, keycap `/` su sfondo sbagliato e visibile anche durante la digitazione
- **Gravità:** **ALTA**
- **Dove:**
  - Screenshot: barra `"Cerca uno strumento"` in [launcher-s.png](file:///tmp/k18c/launcher-s.png) e [launcher-c.png](file:///tmp/k18c/launcher-c.png).
  - Mockup: `.search`, `.search:focus-within`, `.kbd`, `.search.has` in [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L120-L128).
  - Codice: [field.rs](.claude/worktrees/k18b/crates/kosmos/src/components/field.rs#L113-L177), [kbd.rs](.claude/worktrees/k18b/crates/kosmos/src/components/kbd.rs#L23-L38), [athena.rs](.claude/worktrees/k18b/crates/kosmos/src/presets/athena.rs#L131), [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L357).
- **Problema osservato:**
  1. **Nessun anello o bordo di focus:** `Field::render` ([field.rs](.claude/worktrees/k18b/crates/kosmos/src/components/field.rs#L113)) ignora `window` (`_: &mut Window`), disattiva l'aspetto nativo dell'`Input` (`.appearance(false)` a riga 142) e fissa `.border_color(if self.invalid { p.err } else { p.line_strong })` (riga 132). Quando l'utente clicca nel campo o preme `/`, il bordo non diventa `p.accent` né compare l'alone di focus (`0 0 0 4px color-mix(in srgb, var(--accent) 18%, transparent)` nel mockup).
  2. **Keycap `/` piatto/invisibile in chiaro e incassato in scuro:** in [kbd.rs](.claude/worktrees/k18b/crates/kosmos/src/components/kbd.rs#L31) lo sfondo usa `c.kbd_bg.color(&p)`, che in [athena.rs](.claude/worktrees/k18b/crates/kosmos/src/presets/athena.rs#L131) è `Level::Surface` (`#FFFFFF` in chiaro, `#151922` in scuro). Nel mockup ([strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L125)) `.kbd` usa invece `var(--raised)` (`#EEF1F6` in chiaro, `#1C222E` in scuro). In [launcher-c.png](file:///tmp/k18c/launcher-c.png) il tasto `/` risulta bianco su fondo bianco (privo di corpo da keycap), mentre in [launcher-s.png](file:///tmp/k18c/launcher-s.png) è più scuro della parte alta del gradiente della barra (`#1D212A`), sembrando scavato anziché in rilievo.
  3. **Keycap `/` non nascosto quando c'è del testo:** in [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L128) `.search.has .kbd { display: none }` nasconde `/` non appena l'utente scrive, lasciando posto al solo pulsante `X` (`clear`). In [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L357) `.trailing(Kbd::new("/").keycap())` è passato incondizionatamente, quindi con testo inserito compaiono sia `X` sia `/`.
  4. **Dimensione del segnaposto in tema chiaro:** in [launcher-c.png](file:///tmp/k18c/launcher-c.png) la scritta `"Cerca uno strumento"` appare visibilmente più piccola (~`14 px`) rispetto a [launcher-s.png](file:///tmp/k18c/launcher-s.png) (`16.5 px` `lead`) e il testo è troncato a `"Cerca uno strumento"` invece dell'esempio esplicativo del mockup (`"Cerca uno strumento: derivata, matrice, pendolo…"` in [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L236)).
- **Correzione concreta:**
  - In [field.rs](.claude/worktrees/k18b/crates/kosmos/src/components/field.rs#L113-L133), leggere `let focused = !self.disabled && self.state.read(cx).focus_handle(cx).is_focused(window);`; quando `focused` è vero (e non `invalid`), impostare `.border_color(p.accent)` e aggiungere un `BoxShadow` esterno a raggio `0`, spread `px(4.)`, colore `p.accent.opacity(0.18)`.
  - In [kbd.rs](.claude/worktrees/k18b/crates/kosmos/src/components/kbd.rs#L31) (o in [athena.rs](.claude/worktrees/k18b/crates/kosmos/src/presets/athena.rs#L131)), usare `p.raised` (`Level::Raised`) quando `cap == true` (altezza `22 px`, padding orizzontale `7 px`, raggio `6 px`, bordo `1 px` `p.line_strong`, testo `11.5 px` mono `FontWeight::MEDIUM` in `p.fg3`).
  - In [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L357) (o dentro `Field` quando `clearable && !value.is_empty()`), mostrare `.trailing(Kbd::new("/").keycap())` solo quando `self.query.is_empty()`.

---

### 3. Navigazione da tastiera (`/` e frecce) inerte all'apertura della pagina e priva di `scroll_to` e di barra dei suggerimenti `.hint`
- **Gravità:** **ALTA**
- **Dove:**
  - Screenshot: fondo pagina di [launcher-s.png](file:///tmp/k18c/launcher-s.png) e [launcher-c.png](file:///tmp/k18c/launcher-c.png).
  - Mockup: `.hint` in [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L167), [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L249) e listener globale `keydown` in [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L387-L398).
  - Codice: [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L163-L184) e [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L347-L360).
- **Problema osservato:**
  1. **Tasto `/` e frecce non rispondono finché non si clicca dentro `ToolGrid`:** il gestore `.on_key_down(...)` in [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L351) è agganciato a `self.focus`, ma all'apertura della pagina né `self.focus` né `self.search` hanno il focus. L'utente vede il keycap `/` nella barra di ricerca, preme `/` (o `↓`), e non accade nulla.
  2. **Manca la riga `.hint` a piè di pagina:** nel mockup ([strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L249)) sotto le categorie c'è la legenda `<div class="hint"><span class="kbd">/</span> cerca <span class="kbd">↑ ↓ ← →</span> scorri le card <span class="kbd">Invio</span> apri <span class="kbd">Esc</span> azzera</div>`. In `ToolGrid` è stata omessa del tutto: senza il sottotitolo dimostrativo della vetrina, l'utente non ha modo di sapere che la griglia si comanda con frecce, `Invio` ed `Esc`.
  3. **Anello della card attiva (`ringed`) troppo debole:** in [cards.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/cards.rs#L21-L24) la card selezionata da tastiera cambia solo il bordo da `1 px` `p.line` a `1 px` `p.accent`, senza `outline` di `2 px` né alone, risultando poco visibile durante lo spostamento rapido con le frecce.
- **Correzione concreta:**
  - Portare il focus su `self.focus` (o intercettare `/` a livello di finestra/vista attiva quando nessun altro input ha il focus) e permettere a `↑` dalla prima riga di riportare il focus a `self.search`.
  - Aggiungere in fondo a `ToolGrid::render` ([mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L359)) la riga dei suggerimenti con `flex`, `items_center`, `gap(px(10.))`, `type_style(ty.small, None)`, `text_color(p.fg3)` e i quattro `Kbd::new(...).keycap()` (`/` cerca, `↑ ↓ ← →` scorri le card, `Invio` apri, `Esc` azzera, letti da `ToolGridLabels`).
  - In `ringed` ([cards.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/cards.rs#L21-L24)), quando `active == true`, applicare oltre a `.border_color(p.accent)` un `BoxShadow` di focus (`spread: px(2.)`, `blur: px(0.)`, colore `p.accent`) o `border_2()`.

---

### 4. Slot tratteggiato dei Preferiti: testo schiacciato sui bordi, raggio incoerente con le mini-card e falsa affordance di bottone
- **Gravità:** **ALTA**
- **Dove:**
  - Screenshot: sezione *Preferiti* in [launcher-s.png](file:///tmp/k18c/launcher-s.png) (`"Tocca una stella per aggiungere"`) e [launcher-c.png](file:///tmp/k18c/launcher-c.png) (`"Aggiungi un altro strumento"`).
  - Mockup: `.addslot` e `.rcard` in [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L161-L162) e [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L366-L367).
  - Codice: [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L288-L309), [cards.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/cards.rs#L109-L137), [launcher.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/launcher.rs#L13).
- **Problema osservato:**
  1. **Manca il padding orizzontale (`.px(...)`) nello slot:** in [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L292-L307) il `div` dello slot tratteggiato non ha alcun padding orizzontale. In entrambi gli screenshot ([launcher-s.png](file:///tmp/k18c/launcher-s.png) e [launcher-c.png](file:///tmp/k18c/launcher-c.png)) l'icona della stella e l'ultima lettera di `"Tocca una stella per aggiungere"` / `"Aggiungi un altro strumento"` arrivano a ~4–5 px dal bordo tratteggiato (e sotto i 1150 px, dove le colonne sono ancora 4, il testo tocca o sborda dal contenitore).
  2. **Falsa affordance (sembra un bottone cliccabile ma è inerte):** in [launcher-c.png](file:///tmp/k18c/launcher-c.png) il testo cambia in `"Aggiungi un altro strumento"` ([launcher.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/launcher.rs#L13)) composto in `FontWeight::SEMIBOLD` (`600`) e colore `p.fg2`. Un verbo imperativo `"Aggiungi..."` con icona e testo semibold ad alto contrasto comunica all'utente un pulsante d'azione cliccabile, ma il clic non fa nulla. Nel mockup ([strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L367)) il testo resta sempre un'istruzione passiva (`"Tocca una stella per aggiungere"`).
  3. **Disallineamento dei raggi d'angolo nella riga Preferiti:** in [launcher-c.png](file:///tmp/k18c/launcher-c.png) le 3 mini-card hanno raggio `s.r_lg` (`20 px`, [cards.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/cards.rs#L136)), mentre lo slot tratteggiato accanto ha raggio `s.r_md` (`16 px`, [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L298)). Nel mockup ([strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L161-L162)) sia `.rcard` sia `.addslot` hanno `border-radius: var(--r-md)` (`16 px`).
  4. **Stato iniziale incoerente tra scuro e chiaro:** nel mockup ([strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L326)) i preferiti predefiniti sono `['studio', 'formule', 'gauss']` (3 mini-card + 1 slot nella quarta colonna, come in [launcher-c.png](file:///tmp/k18c/launcher-c.png)), mentre [launcher.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/launcher.rs#L96) parte con `Vec::new()`, lasciando in [launcher-s.png](file:///tmp/k18c/launcher-s.png) un box isolato largo 1/4 di riga e 3/4 di riga vuoti.
- **Correzione concreta:**
  - In [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L292-L307) aggiungere `.px(px(12.))` (e `.py(px(10.))`) allo slot tratteggiato, con testo `.truncate()` (o `text_align(TextAlign::Center)`) e colore `p.fg3` (o `p.fg2` con peso `FontWeight::MEDIUM` `500` invece di `600`) mantenendo il testo istruttivo `"Tocca una stella per aggiungere"`.
  - Se `sec.items.len() >= 4` (riga piena da 4 colonne), nascondere lo slot tratteggiato (oppure mostrarlo solo quando `sec.items.len() < cols`) per evitare che il 4° preferito mandi a capo uno slot vuoto su una seconda riga dedicata.
  - In [cards.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/cards.rs#L136) passare `s.r_md` (`16 px`) anziché `s.r_lg` (`20 px`) a `ringed(...)` in `mini_card`.
  - In [launcher.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/launcher.rs#L96) inizializzare `g.set_favorites(ids(&["studio", "formule", "gauss"]), cx)` come nel mockup.

---

### 5. Stella dei preferiti (`.fav`): solo contorno quando attiva (non piena), nessun cambio colore in hover e collisione potenziale col titolo
- **Gravità:** **MEDIA**
- **Dove:**
  - Screenshot: angolo superiore destro di tutte le card di *Calcolo* e *Algebra* in [launcher-s.png](file:///tmp/k18c/launcher-s.png) e [launcher-c.png](file:///tmp/k18c/launcher-c.png).
  - Mockup: `.fav` in [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L156-L160).
  - Codice: [cards.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/cards.rs#L18), [cards.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/cards.rs#L27-L48) e [cards.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/cards.rs#L76).
- **Problema osservato:**
  1. **Stella attiva non piena (violazione WCAG 1.4.1 — Uso del colore):** nel mockup ([strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L159)) `.fav[aria-pressed=true] .i { fill: var(--gold) }` riempie l'interno della stella d'oro. In [cards.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/cards.rs#L42) cambia solo il colore del tratto (`if on { p.highlight } else { p.fg2 }`) lasciando la stella vuota dentro. In tema chiaro (`#A87A16` su bianco) la differenza tra stella attiva e inattiva è affidata solo al colore di un filetto di `1.75 px`.
  2. **Opacità a riposo e stato hover incompleti:** nel mockup `.fav` a riposo ha `opacity: 0.85` e in hover diventa `opacity: 1; background: var(--hover); color: var(--fg)`. In [cards.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/cards.rs#L30-L43) la stella è sempre a opacità `1.0` e in hover cambia solo `bg(p.hover)` senza portare l'icona a `p.fg` né mostrare una tinta tenue `p.soft(p.highlight)` quando è attiva.
  3. **Riserva orizzontale (`STAR_CLEAR`) insufficiente:** il bottone della stella (`30×30 px` a `right: 12 px`) occupa fino a `42 px` dal bordo destro della card (`26 px` dentro l'area con `padding: 16 px`), ma `STAR_CLEAR` in [cards.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/cards.rs#L18) è solo `20 px`, per cui titoli lunghi si sovrappongono all'area di hover `30×30 px` della stella.
- **Correzione concreta:**
  - Usare un'icona stella piena (`star-filled` / SVG con `fill="currentColor"`) quando `on == true` (oppure dare al pulsante `.fav` attivo `.bg(p.soft(p.highlight))` oltre a `.color(p.highlight)`).
  - Impostare `.opacity(if on { 1.0 } else { 0.85 })` a riposo e `.hover(|d| d.opacity(1.0).bg(p.hover).text_color(if on { p.highlight } else { p.fg }))`.
  - Portare `STAR_CLEAR` in [cards.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/cards.rs#L18) da `20.` a **`28.`** px.

---

### 6. Intestazioni di sezione (`.sh`): badge numerico deformato in verticale (ovale) e `IconTile` sovradimensionato (`32 px` invece di `28 px`)
- **Gravità:** **MEDIA**
- **Dove:**
  - Screenshot: intestazioni `Recenti`, `Preferiti`, `Calcolo 5`, `Algebra 4` in [launcher-s.png](file:///tmp/k18c/launcher-s.png) e [launcher-c.png](file:///tmp/k18c/launcher-c.png).
  - Mockup: `.sh`, `.sh .tile`, `.sh .cnt`, `.sh .desc`, `.sh .sp` in [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L138-L143).
  - Codice: [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L225-L251).
- **Problema osservato:**
  1. **Pillola del conteggio (`5`, `4`) più alta che larga:** in [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L247) il badge usa `.px(px(7.)).py(px(4.)).rounded_full()...type_style(k.theme.type_scale.eyebrow, None)`. Poiché `eyebrow` ha `line_height: 16 px` ([type_scale.rs](.claude/worktrees/k18b/crates/kosmos/src/tokens/type_scale.rs#L75)), l'altezza totale diventa `16 + 4 + 4 = 24 px` mentre la larghezza per una cifra è `~7 + 7 + 7 = 21 px`: il risultato in entrambi gli screenshot è un'ellisse verticale schiacciata anziché la pillola `21×20 px` del mockup (`font: 500 12px/1 var(--mono); padding: 4px 7px` in [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L141)).
  2. **`IconTile` di sezione troppo grande (`32×32 px` invece di `28×28 px`):** in [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L244) viene usato `TileSize::Sm` (`32×32 px`, icona `16 px`), mentre nel mockup ([strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L140)) `.sh .tile` è `28×28 px` con icona `15 px`. Accanto al titolo `19 px`, il riquadro da `32 px` ruba gerarchia alle `IconTile::Md` (`40 px`) delle card sottostanti.
  3. **Spaziature interne dell'intestazione:** nel mockup `.sh .desc` ha `margin-left: 4px` extra e il filetto `.sh .sp` ha `margin-left: 6px` extra ([strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L142-L143)); in [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L249-L250) manca questo stacco aggiuntivo, per cui la descrizione e la linea divisoria sono troppo addossate al badge numerico e al testo.
- **Correzione concreta:**
  - Nel badge del conteggio ([mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L247)), fissare `.h(px(20.)).min_w(px(20.)).px(px(7.)).flex().items_center().justify_center().rounded_full()` (senza `.py(px(4.))`), usando `FontWeight::MEDIUM` (`500`) e `.tabular()`.
  - Aggiungere `.ml(px(4.))` alla descrizione `hint` ([mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L249)) e `.ml(px(6.))` al filetto divisorio ([mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L250)).
  - Ridurre il tile dell'intestazione di sezione a `28×28 px` (icona `15 px`, raggio `tile_radius[1]` = `10 px`).

---

### 7. Card piene e compatte: difetti nel riflesso superiore (`top_highlight`), nel velo hover, nelle altezze del box formula (`.ex`) e nei margini di `mini_card`
- **Gravità:** **MEDIA**
- **Dove:**
  - Screenshot: card di *Recenti*, *Preferiti*, *Calcolo* e *Algebra* in [launcher-s.png](file:///tmp/k18c/launcher-s.png) e [launcher-c.png](file:///tmp/k18c/launcher-c.png).
  - Mockup: `.tcard`, `.ex`, `.rcard` in [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L145-L166).
  - Codice: [card.rs](.claude/worktrees/k18b/crates/kosmos/src/components/card.rs#L125-L154) e [cards.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/cards.rs#L52-L137).
- **Problema osservato:**
  1. **Riflesso superiore (`top_highlight`) e velo `hover` cablati su `s.r_xl` (`24 px`) in `Card`:** in [card.rs](.claude/worktrees/k18b/crates/kosmos/src/components/card.rs#L134) il filetto luminoso usa `.left(s.r_xl).right(s.r_xl)` (`24 px`) e il velo hover (riga 152) usa `.rounded(s.r_xl)` (`24 px`), anche quando la card viene sovrascritta a `s.r_lg` (`20 px` per `full_card`) o `s.r_md` (`16 px` per `mini_card`). Inoltre il velo hover è aggiunto *prima* di `.children(self.children)` ma in posizione `absolute`, e non colora il bordo con la tinta della categoria come nel mockup (`.tcard:hover { border-color: color-mix(in srgb, var(--c) 45%, var(--line2)) }` in [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L147)).
  2. **Riquadro dell'esempio matematico (`.ex`) troppo alto e non ancorato al fondo:** in [cards.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/cards.rs#L79-L94) `.ex` usa `ty.small` (`13 px / 18 px`) invece di `12 px / 1.2` (`14.4 px`) del mockup ([strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L153)), risultando alto `34 px` invece di `30 px`. Inoltre la descrizione (riga 101) ha `.min_h(px(36.))` ma non `.flex_1()`, quindi se una card nella riga ha il titolo su 2 righe o la descrizione su 3 righe, il box `.ex` non resta allineato sul bordo inferiore con le card adiacenti.
  3. **Interlinea eccessiva tra titolo e categoria in `full_card` e `mini_card`:** sia `full_card` ([cards.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/cards.rs#L76)) sia `mini_card` ([cards.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/cards.rs#L132)) usano `ty.body` (`14.5 px / 22 px`, rapporto `1.52`) invece di `15 px / 1.25` e `14 px / 1.25` del mockup ([strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L150) e `#L164`), allontanando verticalmente il nome dalla categoria sottostante.
  4. **Testo `"Calcolo con le matrici"` attaccato al bordo destro in `mini_card`:** in [cards.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/cards.rs#L122) `mini_card` ha `.padding(px(10.))` su tutti i lati anziché `padding: 10px 14px 10px 10px` del mockup ([strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L162)); nella 4ª card di *Recenti* (`Calcolo con le matrici`) la `"i"` finale arriva quasi a toccare il bordo destro.
- **Correzione concreta:**
  - In [cards.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/cards.rs#L101) aggiungere `.flex_1()` al contenitore di `t.summary` e `.h_full()` a `Card` in `full_card`, così che i box `.ex` siano sempre allineati sulla stessa linea di base in ogni riga della griglia.
  - Ridurre l'interlinea del titolo in `full_card` e `mini_card` a `relative(1.25)` e in `mini_card` usare `.pl(px(10.)).pr(px(14.)).py(px(10.))` e raggio `s.r_md` (`16 px`).
  - In [card.rs](.claude/worktrees/k18b/crates/kosmos/src/components/card.rs#L134) legare l'inset di `top_highlight` e il raggio del velo `veil` al raggio effettivo della card anziché al valore fisso `s.r_xl`.

---

### 8. Larghezza minima delle card (`card_min_w: 230 px` vs `272 px`) e doppio padding di pagina nella vetrina (`44 px` per lato)
- **Gravità:** **MEDIA**
- **Dove:**
  - Screenshot: margini esterni della pagina e griglia a 3 colonne in [launcher-s.png](file:///tmp/k18c/launcher-s.png) e [launcher-c.png](file:///tmp/k18c/launcher-c.png).
  - Mockup: `.main` (`padding: 24px`) e `.tg` (`minmax(272px, 1fr)`) in [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L68) e [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L144).
  - Codice: [athena.rs](.claude/worktrees/k18b/crates/kosmos/src/presets/athena.rs#L96), [main.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/main.rs#L62), [page.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/page.rs#L137).
- **Problema osservato:**
  1. **Doppio padding e doppio contenitore di scroll nella vetrina:** in [main.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/main.rs#L61-L62) `#scroll` applica `.overflow_y_scroll().p_6()` (`24 px`), e dentro di esso `Page` ([page.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/page.rs#L137-L143)) applica un secondo `.overflow_y_scroll()` e `.p(s.page_pad)` (`20 px`), sommando **44 px di margine per lato** (`88 px` orizzontali sprecati).
  2. **`card_min_w` impostato a `230 px` anziché `272 px`:** in [athena.rs](.claude/worktrees/k18b/crates/kosmos/src/presets/athena.rs#L96) `card_min_w` vale `px(230.)`, mentre il mockup ([strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L144)) usa `minmax(272px, 1fr)`. Negli screenshot a 1280 px appaiono 3 colonne solo perché il doppio padding (`88 px`) riduce la larghezza utile a `956 px` (sotto la soglia `968 px` per 4 colonne da `230 px`); in un `AppShell` reale senza doppio padding (`1004 px` utili a 1280 px), `card_min_w: 230 px` produrrebbe **4 colonne compresse da `239 px`**, troncando descrizioni e formule matematiche.
- **Correzione concreta:**
  - Portare `card_min_w` nel preset Athena ([athena.rs](.claude/worktrees/k18b/crates/kosmos/src/presets/athena.rs#L96)) a `px(272.)` come specificato in [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L144) (e aggiornarne il test in [layout.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/layout.rs#L99-L105)), e rimuovere il `.p_6()` duplicato da `#scroll` in [main.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/main.rs#L62) per le pagine che usano `Page`.

---

### 9. Stato vuoto «Nessun risultato» (`no_results`): privo del riquadro tratteggiato, tile non in tinta d'accento e bottone `ghost` senza icona
- **Gravità:** **MEDIA**
- **Dove:**
  - Mockup: `.empty` in [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L168-L173) e [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L246-L248).
  - Codice: [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L313-L320) e [states.rs](.claude/worktrees/k18b/crates/kosmos/src/components/states.rs#L75-L86).
- **Problema osservato:**
  Nel mockup lo stato vuoto della ricerca è racchiuso in una superficie dedicata (`padding: 56px 20px; border-radius: var(--r-xl); border: 1px dashed var(--line2); background: var(--surface)`), con un `IconTile` da `56 px` in tinta `--accent`, titolo in `t-title` (`19 px` semibold) e un bottone secondario bordato con icona `rotate-ccw` (`"Azzera ricerca e filtri"`).
  In [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L316-L319) `no_results` usa `EmptyState` standard (nessun contenitore con sfondo `surface` e bordo tratteggiato `line_strong`, icona grigia `fg3` su `raised`, titolo piccolo in `body` `14.5 px`) e un bottone `.ghost()` privo di bordo e di icona `RotateCcw`.
- **Correzione concreta:**
  - In [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L313-L320) avvolgere `EmptyState` in un `div().py(px(32.)).px(px(20.)).rounded(s.r_xl).border_1().border_dashed().border_color(p.line_strong).bg(p.surface)`, e sostituire `.ghost()` sul bottone `"tg-reset"` con la variante secondaria standard (`Button::new("tg-reset", l.clear.clone()).icon(IconName::RotateCcw)`).

---

### 10. Chip di filtro categoria (`.fchip`): padding simmetrico che sbilancia otticamente il pallino e contatori non `tabular`
- **Gravità:** **BASSA**
- **Dove:**
  - Screenshot: barra dei chip (`Tutti 32`, `● Calcolo 5`, …) in [launcher-s.png](file:///tmp/k18c/launcher-s.png) e [launcher-c.png](file:///tmp/k18c/launcher-c.png).
  - Mockup: `.fchip`, `.fchip.all`, `.fchip .n` in [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L130-L137).
  - Codice: [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L190-L215).
- **Problema osservato:**
  - Nel mockup i chip con pallino (`.fchip`) hanno padding asimmetrico `padding: 0 13px 0 10px` (`10 px` a sinistra del pallino da `8 px`, `13 px` a destra del numero), mentre solo `.fchip.all` (`Tutti`) ha `padding-left: 13px`. In [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L199) tutti i chip hanno `.px(px(13.))`, facendo apparire il pallino troppo distante dal bordo sinistro della capsula.
  - Il contatore numerico ([mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L209)) usa `eyebrow` (`FontWeight(600.)`) senza `.tabular()`, anziché `FontWeight::MEDIUM` (`500`) con cifre tabulari (evita micro-oscillazioni della larghezza del chip mentre i conteggi cambiano durante la digitazione nella ricerca).
- **Correzione concreta:**
  - In [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L199) sostituire `.px(px(13.))` con `.pl(if tint.is_some() { px(10.) } else { px(13.) }).pr(px(13.))`, e sul numero (riga 209) aggiungere `.font_weight(FontWeight::MEDIUM).tabular()`.

---

### 11. Testata della pagina (`PageHeader`) e incoerenze nei testi del catalogo di prova
- **Gravità:** **BASSA**
- **Dove:**
  - Screenshot: testata `"MODULO / Strumenti"` e bottone `"Aggiungi «Serie numeriche»"` in [launcher-s.png](file:///tmp/k18c/launcher-s.png) e [launcher-c.png](file:///tmp/k18c/launcher-c.png); descrizione sezione *Calcolo* e *Algebra*.
  - Mockup: [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L231-L234) e [strumenti.html](.claude/worktrees/k18b/docs/mockup/athena-v2/strumenti.html#L277-L285).
  - Codice: [launcher.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/launcher.rs#L28-L35) e [page_header.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/page_header.rs#L67).
- **Problema osservato:**
  - In [page_header.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/page_header.rs#L67) l'uso di `.items_end()` fa sì che quando il sottotitolo va a capo su due righe (`"…nessuno strumento / aperto"`), il bottone `"Aggiungi «Serie numeriche»"` scenda sul fondo lasciando un vuoto visivo sopra di sé a destra del titolo `"Strumenti"`.
  - L'intestazione della sezione *Calcolo* ([launcher.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/launcher.rs#L28)) elenca `"derivate, integrali, limiti, serie"` anche quando `"Serie numeriche"` non è ancora stata aggiunta al catalogo; la sezione *Algebra* ([launcher.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/launcher.rs#L29)) omette `"semplificare,"` rispetto a `"semplificare, equazioni e disequazioni"` del mockup; la categoria *Dati* ([launcher.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/launcher.rs#L35)) usa l'icona a barre orizzontali `"chart-bar"` anziché verticali `"bar-chart-3"` (`chart-column`).
- **Correzione concreta:**
  - In [launcher.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/launcher.rs#L29) ripristinare `"semplificare, equazioni e disequazioni"` per *Algebra* e l'icona a barre verticali per *Dati*; in [page_header.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/page_header.rs#L67) o sul sottotitolo evitare l'a-capo di una singola parola orfana (`"aperto"`).

---

## I 3 interventi che cambiano di più

1. **Ripristinare il feedback di focus e il keycap `/` nel campo di ricerca ([field.rs](.claude/worktrees/k18b/crates/kosmos/src/components/field.rs#L113-L133), [kbd.rs](.claude/worktrees/k18b/crates/kosmos/src/components/kbd.rs#L31), [mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L357)):**
   Aggiungere a `Field` lo stato `:focus-within` (bordo `p.accent` + alone `4 px` `p.accent.opacity(0.18)`), dare al keycap `/` sfondo `p.raised` (così che non sparisca bianco-su-bianco in tema chiaro né sembri incassato in scuro), nasconderlo quando il campo contiene testo e rendere attiva fin da subito la scorciatoia `/` con la barra `.hint` a piè di pagina.
2. **Assegnare le tinte categoriche corrette e riempire la stella dei preferiti attiva ([launcher.rs](.claude/worktrees/k18b/crates/kosmos/examples/vetrina/launcher.rs#L79), [cards.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/cards.rs#L27-L48)):**
   Mappare le 8 categorie su `[0, 5, 4, 7, 2, 1, 6, 3]` con `.tint(...)` per riallineare tutti i colori di materia al mockup, e disegnare la stella dei preferiti **piena** in oro (`p.highlight`) quando attiva.
3. **Sistemare lo slot tratteggiato dei Preferiti, le pillole di conteggio e le card ([mod.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/mod.rs#L244-L309), [cards.rs](.claude/worktrees/k18b/crates/kosmos/src/modules/tool_grid/cards.rs#L76-L136)):**
   Aggiungere `.px(px(12.))` allo slot tratteggiato e uniformare a `s.r_md` (`16 px`) il raggio delle mini-card; fissare a `20 px` l'altezza della pillola numerica nelle intestazioni di sezione (eliminando l'effetto ovale verticale su `5` e `4`) e a `28×28 px` l'`IconTile` di sezione; dare `.flex_1()` alla descrizione della `full_card` per allineare tutti i box formula `.ex` sulla stessa riga di base.

---

## Ciò che funziona già e va preservato

- **Architettura e separazione tra logica pura e vista (`plan.rs` / `mod.rs`):** la scomposizione tra `plan.rs` (punteggio sfocato sul nome + sottostringa su descrizione/esempio/categoria, ricalcolo dei conteggi sui chip indipendente dal filtro di categoria attivo, rimappatura del filtro su cambio catalogo `remap_category` e geometria di navigazione 2D `navigate`) e il rendering GPUI è pulita, testabile e ben progettata.
- **Gerarchia cromatica delle superfici in entrambi i temi:** la stratificazione `desk` → `bg` → `surface` (con gradiente verticale e filetto superiore `top_highlight`) → `raised` (nei box formula `.ex` e nei chip) funziona molto bene sia nel tema scuro ([launcher-s.png](file:///tmp/k18c/launcher-s.png)) sia nel tema chiaro ([launcher-c.png](file:///tmp/k18c/launcher-c.png)), dove i bordi `p.line` mantengono le card ben staccate dal fondo senza appesantirle.
- **Evidenziazione dei risultati di ricerca (`MarkedText`) e `IconTile`:** la resa dei riquadri icona colorati (`bg` al 14%/11% e bordo interno al 20% della tinta) e la distinzione nel punteggio/evidenziazione tra match sfocato sul titolo e sottostringa contigua sui testi lunghi evitano falsi positivi e preservano la leggibilità delle card.
