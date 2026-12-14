# Ricetta: guscio dell'app (AppShell)

**Parti da**: `scripts/nuova-schermata.sh guscio <app> <nome>` (lo scheletro compilato è più sotto, incluso dal file: non lo riscrivere).

**Quando**: radice di ogni finestra principale con più sezioni. Dà title bar, rail (dock sotto `dock_below`), ricerca/palette Ctrl K, toast.
Modello compilato: `examples/guscio.rs`; scheletro: `examples/catalogo.rs` (`Root`).

```rust
// main: gpui_kit::init → kosmos::register_fonts(cx) → install(preset, dark, cx) → overlays::bind_keys(cx) → on_open_palette(..)
open_window(options, cx, |window, cx| overlays::root(cx.new(|_| Root::new(window, cx)), window, cx))

struct Root { section: SharedString, oggi: Entity<Dashboard>, materie: Entity<MasterDetail> }

impl Render for Root {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let body: AnyView = match self.section.as_ref() {
            "materie" => self.materie.clone().into(),
            _ => self.oggi.clone().into(),
        };
        AppShell::new("Athena", self.section.clone())
            .sections([Section::new("oggi", "Oggi", IconName::LayoutDashboard).badge("3"),
                       Section::new("materie", "Materie", IconName::BookOpen)])
            .on_select(move |id, _, cx| this.update(cx, |t, cx| { t.section = id.clone(); cx.notify(); }))
            .action(IconButton::new("help", IconName::Settings).tooltip("Impostazioni"))
            .rail_footer(StatusDot::new("Sincronizzato", Tone::Ok))
            .content(body)
    }
}
```

- Le viste delle sezioni si creano **una volta** (in `Root::new`) e si tengono nei campi; `render` sceglie quale mostrare.
- La palette: `on_open_palette(cx, |_| vec![Command::new("oggi", "Vai a Oggi", "Vai")], |id, w, cx| ..)`; il gestore riceve l'`id` del comando; righe dipendenti da ciò che si scrive («Cerca «testo»»): `on_palette_query(cx, |q, cx| vec![..])`, stesso gestore
  (di solito aggiorna `Root::section` o apre un overlay).

**Navigazione** (K-11, modello: `examples/navigazione.rs`): l'app tiene `NavHistory<Route>` nel suo stato; il guscio riceve solo
`.navigation(h.can_back(), h.can_forward())` e `.breadcrumb(Breadcrumb::new(crumbs).on_click(|id, w, cx| ..))` (clic su un antenato = `push` della sua rotta).
All'avvio `bind_navigation_keys(cx)` e `on_navigate(cx, |w, cx| h.back(), |w, cx| h.forward())` (aggiornano la history e fanno `cx.notify()`): bottoni, Alt+←/→ e tasti 4/5 passano
tutti da lì. Cambiare sezione dalla rail è un `push`. Pagine di dettaglio: `PageHeader::back("Materie", ..)`.

**Scheletro** (`examples/scheletri/guscio.rs`, compilato a ogni `verify.sh`; `scripts/nuova-schermata.sh guscio <app> <nome>` lo copia in un'app: i dati finti sono le righe `// DATI:`).

<!-- scheletro: guscio -->
```rust
use kosmos::prelude::*;

// --- schermata
pub struct Scheletro {
    section: SharedString,
    panoramica: Entity<Panoramica>,
    elementi: Entity<MasterDetail>,
}

impl Scheletro {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // DATI: gli elementi dell'app; le viste con stato si creano qui, una volta, e si tengono nei campi
        let items = ["Alfa", "Beta", "Gamma"].map(|n| ListItem::new(n, n).subtitle("Gruppo principale"));
        let detail = |it: &ListItem, _: &mut Window, _: &mut App| SectionHeader::new(it.title.clone()).eyebrow("Elemento").into_any_element();
        let elementi = cx.new(|cx| MasterDetail::new("elementi", items.to_vec(), Some("Cerca un elemento"), detail, window, cx));
        Self { section: "panoramica".into(), panoramica: cx.new(|_| Panoramica), elementi }
    }
}

impl Render for Scheletro {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let body: AnyView = match self.section.as_ref() {
            "elementi" => self.elementi.clone().into(),
            _ => self.panoramica.clone().into(),
        };
        // DATI: le sezioni della rail (id, titolo, icona)
        AppShell::new("Applicazione", self.section.clone())
            .sections([Section::new("panoramica", "Panoramica", IconName::LayoutDashboard).badge("3"), Section::new("elementi", "Elementi", IconName::Layers)])
            .on_select(move |id, _, cx| this.update(cx, |t, cx| { t.section = id.clone(); cx.notify(); }))
            .action(IconButton::new("prefs", IconName::Settings, "Impostazioni"))
            .rail_footer(StatusDot::new("Sincronizzato", Tone::Ok))
            .content(body)
    }
}

struct Panoramica;

impl Render for Panoramica {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // DATI: nome e avanzamento di ogni scheda; `None` = non misurato
        let schede = [("Gruppo Alfa", Some(0.75)), ("Gruppo Beta", Some(0.4)), ("Gruppo Gamma", None)];
        Page::new("Panoramica").subtitle("Riepilogo degli elementi").action(Button::new("nuovo", "Nuovo elemento").primary().icon(IconName::Plus))
            .child(MetricRow::new().tiles([
                MetricTile::new("Elementi", Some(18.), "").into_any_element(),
                MetricTile::new("Da rivedere", Some(2.), "").into_any_element(),
                MetricTile::new("Latenza", None, "ms").into_any_element(),
            ]))
            .child(CardGrid::new().items(schede.map(|(nome, v)| Stack::new().child(SectionHeader::new(nome).eyebrow("Gruppo")).child(ProgressBar::new(v)))))
    }
}
// --- fine schermata
```
<!-- /scheletro -->

**Errori tipici**
- Ascoltare `Back`/`Forward` senza `bind_navigation_keys`: i bottoni funzionano, Alt+← no.
- Dimenticare `overlays::root(..)` come radice: Ctrl K, toast e dialog non compaiono (e non c'è errore).
- Dimenticare `overlays::bind_keys(cx)` o `install(..)` prima di aprire la finestra: panico su `Kosmos::get` o tasto morto.
- Costruire le viste dentro `render`: perdono lo stato a ogni ridisegno.
- Una seconda `AppShell` dentro la `content` o `Page` dentro `Page`: una sola shell per finestra, una `Page` per sezione.
- Da non fare: disegnare a mano title bar o rail con `div()` e colori: usa `Section`/`rail_footer`.
