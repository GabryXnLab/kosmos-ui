# Ricetta: area di lavoro (CanvasWorkspace)

**Quando**: un editor a tutta finestra con un canvas al centro (grafici, scene, mappe): barra di strumenti sopra, elenco
di oggetti a sinistra, tastiera o altro in un dock in basso, barra di stato. Sotto 900 px il pannello diventa un cassetto.
Mockup: `docs/mockup/athena-grafici/area.html`; esempio completo: `examples/vetrina/area_lavoro.rs` (pagina «Area di lavoro»,
`KOSMOS_AREA=1` apre lo strato; `KOSMOS_AREA_DOCK=1`, `KOSMOS_AREA_PANEL=0`); catture: `docs/fedelta/athena-grafici/area-lavoro-*.png`.

Si compone così: **overlay → barra → pannello → canvas → dock → stato**.

```rust
// 1. overlay: la vista dell'area è un'Entity dell'app, aperta con open_fullscreen (serve overlays::root)
overlays::open_fullscreen(w, cx, Fullscreen::new(area_entity).on_close_request(|w, cx| /* true chiude */ true));

// 2. dentro Render dell'area: lo stato (panel_open, panel_width, dock_open) è dell'app
CanvasWorkspace::new("area")                       // id stabile: la maniglia vi tiene la misura
    .bar(bar)                                      // titolo, Salva, ✕ (request_close_fullscreen), interruttore del pannello, ToolBar
    .panel_title(Text::body("Algebra"))           // intestazione del pannello (+ ← da sé quando è cassetto)
    .panel_actions(IconButton::new("add", IconName::Plus))
    .panel(ObjectList::new("objects").rows(rows))  // corpo: di norma un ObjectList
    .panel_open(self.panel_open)
    .panel_width(self.panel_width)                 // PANEL_DEFAULT se mai ridimensionato
    .on_panel_resize(move |px, _, cx| /* salva px, rida con panel_width */)
    .on_panel_close(move |_, cx| /* panel_open = false: ← o clic sul velo del cassetto */)
    .canvas(canvas)                                // riempie il resto, ritaglia i figli
    .dock(SymbolKeyboard::new(..)).dock_open(self.dock_open)   // flottante in basso sul canvas; KeyAction::Close → dock_open = false
    .status(messaggio).status_end("x = … y = …")   // barra di stato: sinistra e destra (mono)
```

- **Cosa fa da sé**: sopra `DRAWER_BELOW` (900 px di finestra, cambiabile con `.drawer_below(px)`) il pannello è affiancato con la
  maniglia di `Split` (240–480 px, il canvas tiene almeno 320); sotto, un cassetto largo come il pannello con velo cliccabile sul
  canvas e pulsante ←. Il dock sta sopra il canvas (max 880 px) e non ruba altezza al pannello. La logica pura (`panel_mode`,
  `docked_width`, `drawer_width`) è esportata e testata.
- **Cosa resta all'app**: l'interruttore del pannello e quello del dock (stanno nella sua barra), il salvataggio della larghezza,
  la `ToolBar` (passale `.max_width` ricavato dalla larghezza della finestra), il contenuto del canvas e la tastiera.
- **Testi**: «Chiudi il pannello» (tooltip della ←) è in `Labels::canvas_workspace`.

**Errori tipici**
- Usarlo fuori da `open_fullscreen` (o in una finestra che non è a tutta larghezza): la soglia del cassetto guarda la finestra.
- Tenere la larghezza solo nella vista senza rimetterla con `panel_width`: al ridisegno la maniglia torna alla misura vecchia dopo una chiusura.
- Mettere il bottone «chiudi» della tastiera a mano: `KeyAction::Close` arriva da `on_key`, spegni `dock_open` lì.
- Un secondo `Split` per il dock: il dock è un livello flottante, non una divisione.
