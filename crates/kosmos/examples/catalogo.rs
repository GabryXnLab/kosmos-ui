//! Gli snippet di `docs/CATALOGO.md` e delle ricette in `docs/ricette/`, come funzioni che compilano: se questo esempio
//! non compila, il catalogo mente. Si lancia (`cargo run --features examples --example catalogo`) per vedere un guscio minimo.

#![allow(dead_code)]

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::overlays::{self, Command, Dialog, DialogAction, Sheet, Side, Toast};
use kosmos::*;
use kosmos::Text;

// --- come si parte: font, tema, tasti, radice con overlay
fn main() {
    application().with_assets(AllAssets).run(|cx| {
        gpui_kit::init(cx);
        register_fonts(cx);
        install(presets::athena(), true, cx);
        set_labels(tool_lexicon(), cx);
        overlays::bind_keys(cx);
        overlays::on_palette_query(cx, |q, _| vec![Command::new("cerca", format!("Cerca «{q}»"), "Ricerca").icon(IconName::Search), Command::new("chiedi", format!("Chiedi «{q}»"), "Ricerca").disabled(true)]);
        overlays::on_open_palette(cx, |_| commands(), |id, w, cx| overlays::toast(Toast::new(format!("Eseguito: {id}")), w, cx));
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, window_size(size(px(1180.), px(780.))), cx);
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        let opened = open_window(options, cx, |window, cx| overlays::root(cx.new(|_| Home), window, cx));
        cx.spawn(async move |cx| {
            if opened.await.is_err() {
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
}

struct Home;

impl Render for Home {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        AppShell::new("Catalogo", "home")
            .sections([Section::new("home", "Home", IconName::LayoutDashboard)])
            .content(Page::new("Home").subtitle("Guscio minimo").child(CardGrid::new().items(["A", "B"].map(tile))))
    }
}

fn tile(name: &'static str) -> impl IntoElement {
    div().flex().flex_col().gap_3().child(SectionHeader::new(name).eyebrow("Materia")).child(ProgressBar::new(Some(0.6)))
}

// --- token letti da un elemento proprio (solo quando un modulo non basta)
struct Custom;

impl Render for Custom {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s) = (*k.palette(), k.theme.shape);
        div().p_3().rounded(s.r_md).bg(p.raised).border_1().border_color(p.line).text_color(p.fg2).text_size(k.theme.type_scale.small.size).child("Testo")
    }
}

// --- componenti
fn buttons() -> impl IntoElement {
    div().flex().gap_2().children([
        Button::new("ok", "Salva").primary().icon(IconName::Check).into_any_element(),
        Button::new("no", "Annulla").ghost().into_any_element(),
        Button::new("del", "Elimina").danger().size(ButtonSize::Sm).on_click(|_, _, _| {}).into_any_element(),
        IconButton::new("bell", IconName::Bell, "Notifiche").into_any_element(),
    ])
}

fn badges() -> impl IntoElement {
    div().flex().gap_2().children([
        Pill::new("Pronto").tone(Tone::Ok).icon(IconName::Check).into_any_element(),
        Pill::new("3 dubbi").tone(Tone::Warn).into_any_element(),
        Pill::new("Analisi 1 68").dot(0).into_any_element(),
        StatusDot::new("Non misurato —", Tone::Unknown).into_any_element(),
        Avatar::new("Mario Rossi").into_any_element(),
        Kbd::new("Ctrl K").into_any_element(),
    ])
}

fn progress() -> impl IntoElement {
    div().flex().items_center().gap_4().child(ProgressBar::new(Some(0.4)).tone(Tone::Ok)).child(ProgressRing::new(0.72).tile_size(TileSize::Lg).tone(Tone::Highlight))
}

fn budget() -> impl IntoElement {
    div().flex().flex_col().gap_3().child(BudgetBar::new("Crediti", Some(1200.), Some(8000.))).child(BudgetBar::new("Energia", None, None).unit("kWh"))
}

fn card() -> impl IntoElement {
    Card::new().fill().child(SectionHeader::new("Titolo").eyebrow("Sezione").action(Pill::new("Nuovo"))).child(div().pt_3().child("Contenuto"))
}

fn clickable_card_and_margins() -> impl IntoElement {
    div().flex().items_center().child(Card::new().id("c1").ml_2().on_click(|_, _, _| {}).child("Cliccabile")).child(Pill::new("Filtro").id("p1").on_click(|_, _, _| {}).ml_2()).child(Button::new("b1", "Vai").ml_auto())
}

fn icon_tiles() -> impl IntoElement {
    div().flex().gap_3().child(IconTile::new(IconName::BookOpen).series(2)).child(IconTile::new(IconName::Check).tone(Tone::Ok).size(TileSize::Lg))
}

fn rows_and_forms(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let note = cx.new(|cx| TextareaState::new(window, cx).placeholder("Nota"));
    let title = cx.new(|cx| InputState::new(window, cx).placeholder("Titolo"));
    div().flex().flex_col().gap_2().children([
        ListRow::new(("materia", 0usize), "Analisi 1").detail("12 fonti").leading(IconTile::new(IconName::BookOpen).series(0)).trailing(Pill::new("82%").tone(Tone::Ok)).selected(true).on_click(|_, _, _| {}).into_any_element(),
        Checkbox::new("promemoria", true, "Ricordamelo").on_click(|_, _, _| {}).into_any_element(),
        TextArea::new(&note).height(px(96.)).invalid(false).into_any_element(),
        LabeledField::new("Titolo", Field::new(&title).full_width().invalid(true)).hint("Breve").error(Some("Obbligatorio".into())).warnings(vec!["Sembra un duplicato".into()]).into_any_element(),
        LabeledField::new("Codice", Field::new(&title).full_width().disabled(true)).disabled(Some("Si imposta alla creazione".into())).into_any_element(),
    ])
}

fn states() -> impl IntoElement {
    div().flex().flex_col().gap_4().children([
        EmptyState::new("Nessuna fonte").icon(IconName::Inbox).detail("Aggiungi un PDF").action(Button::new("add", "Aggiungi")).into_any_element(),
        ErrorState::new("Non riesco a caricare").detail("Riprova").action(Button::new("retry", "Riprova")).into_any_element(),
        Skeleton::new("sk").w(px(200.)).h(px(16.)).into_any_element(),
        Button::new("wait", "Salva").primary().loading(true).into_any_element(),
        Spinner::new("spin").into_any_element(),
    ])
}

fn controls(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let name = cx.new(|cx| InputState::new(window, cx).placeholder("Nome"));
    let hours = cx.new(|_| SliderState::new().min(0.).max(8.).step(0.5).default_value(2.));
    div().flex().flex_col().gap_3().children([
        Field::new(&name).icon(IconName::Search).invalid(false).into_any_element(),
        Slider::new(&hours).into_any_element(),
        Switch::new("sw", true, "Notifiche").on_click(|_, _, _| {}).into_any_element(),
        Segmented::new("seg", ["Giorno", "Settimana"], 0).on_select(|i, _, _| eprintln!("scelta {i}")).into_any_element(),
    ])
}

// --- pannelli
fn menu() -> impl IntoElement {
    menu_button("menu", IconName::Ellipsis, |m: PopupMenu, _: &mut Window, _: &mut Context<PopupMenu>| {
        m.item(menu_item("Rinomina", Some(IconName::Pencil), Some("F2"), |_, _| {}))
            .item(menu_separator())
            .item(menu_item_danger("Elimina", Some(IconName::Trash), |_, _| {}))
    })
}

// menu da elenco: la voce distruttiva va comunque per ultima; innesco dell'app con ancoraggio
fn menu_da_elenco() -> impl IntoElement {
    menu_dropdown(
        div().id("altre"),
        "Altre azioni",
        Anchor::TopRight,
        menu_from_entries(vec![
            MenuItemSpec::new("Elimina").icon(IconName::Trash).danger().on_click(|_, _| {}).into(),
            MenuItemSpec::new("Apri").icon(IconName::FolderOpen).shortcut("Enter").on_click(|_, _| {}).into(),
            MenuItemSpec::new("Incolla").disabled("Niente da incollare").into(),
        ]),
    )
}

fn popover() -> Popover {
    Popover::new("pop").trigger(Button::new("pop-t", "Dettagli")).content(|_, _| div().w(px(220.)).child(SectionHeader::new("Dettagli")))
}

fn tabs_and_split(selected: usize) -> impl IntoElement {
    let pane = |t: &'static str| div().size_full().p_3().child(t);
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(Tabs::new("tabs", ["Panoramica", "Attività"], selected).on_select(|i, _, _| eprintln!("scheda {i}")))
        .child(div().h(px(200.)).child(Split::horizontal("split").ratio(0.35).min(120., 160.).first(pane("Sinistra")).second(pane("Destra"))))
}

fn floating(cx: &mut App) -> Entity<FloatingPanel> {
    let body = cx.new(|_| Custom);
    cx.new(|_| FloatingPanel::new("Pannello", body, point(px(520.), px(180.)), size(px(320.), px(180.))))
}

// --- overlay
fn commands() -> Vec<Command> {
    vec![
        Command::new("open", "Apri quaderno", "Vai").icon(IconName::BookOpen).shortcut("Ctrl O"),
        Command::new("settings", "Impostazioni", "Vai").keywords(["preferenze"]),
    ]
}

fn overlay_buttons() -> impl IntoElement {
    div().flex().gap_2().children([
        Button::new("t", "Toast").on_click(|_, w, cx| overlays::toast(Toast::new("Salvato").detail("Nel quaderno").tone(Tone::Ok), w, cx)).into_any_element(),
        Button::new("d", "Dialog")
            .on_click(|_, w, cx| {
                overlays::open_dialog(w, cx, |_, _| Dialog::new("Esporta").detail("Il PDF include i grafici.").actions([DialogAction::new("Chiudi"), DialogAction::new("Esporta").primary()]))
            })
            .into_any_element(),
        Button::new("c", "Elimina").danger()
            .on_click(|_, w, cx| overlays::confirm(w, cx, "Eliminare?", "Non si può annullare.", "Elimina", true, |w, cx| overlays::toast(Toast::new("Eliminato"), w, cx)))
            .into_any_element(),
        Button::new("cc", "Elimina materia").danger()
            .on_click(|_, w, cx| {
                overlays::open_confirm(w, cx, overlays::Confirm::new("Eliminare la materia?").detail("Non si può annullare.").consequences(["12 fonti rimosse", "34 carte perse"]).confirm_label("Elimina").danger(), |_, _| {})
            })
            .into_any_element(),
        Button::new("s", "Sheet")
            .on_click(|_, w, cx| overlays::open_sheet(w, cx, Side::Right, |_, _| Sheet::new("Dettagli").body(div().child("Contenuto scorrevole"))))
            .into_any_element(),
        Button::new("p", "Comandi").on_click(|_, w, cx| overlays::open_palette(w, cx, commands(), |id, _, _| eprintln!("{id}"))).into_any_element(),
    ])
}

// --- dati e grafici
struct Fonti;

impl TableSource for Fonti {
    fn rows(&self) -> usize {
        2
    }

    fn cell(&self, row: usize, col: usize) -> Cell {
        match (row, col) {
            (_, 0) => Cell::text(["Dispense", "Appunti"][row]),
            (0, 1) => Cell::Number { value: Some(12.5), unit: Some("MB".into()) },
            (_, 1) => Cell::unknown(),
            _ => Cell::Status(if row == 0 { Tone::Ok } else { Tone::Warn }, ["letto", "da verificare"][row].into()),
        }
    }
}

fn table(window: &mut Window, cx: &mut App) -> Entity<DataTable> {
    let cols = vec![Column::text("Fonte"), Column::number("Peso", 1), Column::status("Stato")];
    cx.new(|cx| DataTable::new(cols, Fonti, window, cx))
}

fn variables(window: &mut Window, cx: &mut App) -> Entity<VariablesPanel> {
    let g = Variable { name: "g".into(), value: Cell::number(9.81), kind: "double".into(), shape: "1×1".into() };
    cx.new(|cx| VariablesPanel::new(vec![g], window, cx))
}

fn plot(cx: &mut App) -> impl IntoElement {
    let xs: Arc<[f64]> = (0..200).map(|i| i as f64 * 0.05).collect();
    let ys: Arc<[f64]> = xs.iter().map(|x| x.sin()).collect();
    let state = cx.new(|_| {
        let mut s = PlotState::new();
        s.labels("tempo", "x");
        s.units(Some("s".into()), Some("m".into()));
        s.set_series(vec![Series::new("sin", xs, ys)]);
        s
    });
    div().h(px(320.)).child(Plot::new(&state))
}

fn metrics() -> impl IntoElement {
    let trend: Arc<[f64]> = (0..40).map(|i| 20. + (i as f64 * 0.4).sin() * 6.).collect();
    div().flex().gap_3().children([
        MetricTile::new("Latenza", Some(42.), "ms").delta(Some(-3.2)).trend(trend.clone()).into_any_element(),
        MetricTile::new("Temperatura", None, "°C").into_any_element(),
        div().w(px(160.)).child(Sparkline::new(trend).tone(Tone::Ok)).into_any_element(),
    ])
}

fn transport() -> impl IntoElement {
    Transport::new("tr")
        .playing(true)
        .time(1.25)
        .duration(Some(5.))
        .unit("s")
        .speed(Some(1.))
        .on_toggle(|_, _| {})
        .on_step(|_dir, _, _| {})
        .on_reset(|_, _| {})
        .on_seek(|_t, _, _| {})
        .on_speed(|_v, _, _| {})
}

fn instruments(window: &mut Window, cx: &mut App) -> (Entity<ParamInspector>, Entity<Console>) {
    let inspector = cx.new(|_| ParamInspector::new());
    inspector.update(cx, |i, cx| {
        i.add_group("Sistema", vec![Param::new("m", "Massa", 0.1, 10., 1.).unit("kg").step(0.1), Param::new("k", "Rigidità", 1., 1e4, 100.).unit("N/m").log()], window, cx);
        // Testo, scelta e bool: `ParamSpec`; i numerici si mescolano con `Param::new(..).into()`.
        i.add_group("Opzioni", vec![
            ParamSpec::text("expr", "Espressione").mono().placeholder("x^2 - 2x").description("Usa x come variabile; potenze con ^.").required(),
            ParamSpec::choice("dom", "Dominio", ["reale", "complesso"]).default("reale"),
            ParamSpec::choice("metodo", "Metodo", ["Newton", "Bisezione", "Secanti", "Brent"]).default("Newton"),
            ParamSpec::bool("verifica", "Verifica numerica", true).description("Controlla il risultato con un calcolo indipendente."),
            Param::new("n", "Passi", 1., 100., 10.).integer().into(),
        ], window, cx);
    });
    let console = cx.new(|cx| Console::new(window, cx));
    console.update(cx, |c, cx| c.push(Line::info("Scrivi un comando"), cx));
    (inspector, console)
}

fn instrument_events(inspector: &Entity<ParamInspector>, console: &Entity<Console>, cx: &mut Context<Home>) -> Vec<Subscription> {
    vec![
        cx.subscribe(inspector, |_, _, ev: &ParamEvent, _| {
            match ev {
                ParamEvent::Changed { id, value } => eprintln!("{id} = {}", format_param(*value, None)),
                ParamEvent::Value { id, value } => eprintln!("{id} = {value:?}"),
            }
        }),
        cx.subscribe(console, |_, console, ev: &ConsoleEvent, cx| {
            let ConsoleEvent::Submit(cmd) = ev;
            console.update(cx, |c, cx| c.push(Line::output(format!("ans = {cmd}")), cx));
        }),
    ]
}

// --- moduli
fn page_states() -> [Page; 4] {
    [
        Page::new("Oggi").eyebrow("Lunedì").subtitle("Tre cose da fare").action(Button::new("new", "Nuova").primary().icon(IconName::Plus)).child(CardGrid::new().items(["A", "B"].map(tile))),
        Page::new("Studio").state(PageState::empty("Nessuna fonte").detail("Aggiungi un PDF").action(Button::new("add", "Aggiungi"))),
        Page::new("Ripasso").state(PageState::Loading),
        Page::new("Strumenti").state(PageState::error("Motore non raggiungibile").detail("Riprova").action(Button::new("retry", "Riprova"))),
    ]
}

fn page_header_alone() -> impl IntoElement {
    PageHeader::new("Fonti").eyebrow("Materia").subtitle("12 documenti").action(Button::new("add", "Aggiungi").primary())
}

fn dialog_check_dismiss() -> impl IntoElement {
    Button::new("d2", "Importa").on_click(|_, w, cx| {
        overlays::open_dialog(w, cx, |_, _| {
            Dialog::new("Anteprima")
                .body(div().flex().flex_col().children((1..=40).map(|i| div().child(format!("Fonte {i}")))))
                .on_dismiss(|_| {})
                .actions([DialogAction::new("Annulla"), DialogAction::new("Importa").primary().check(|_, _| false)])
        })
    })
}

fn page_fill() -> impl IntoElement {
    Page::new("Fonti").fill().child(div().flex().flex_1().min_h_0().gap_4().children(["Elenco", "Testo"].map(|t| Card::new().fill().child(div().id(t).overflow_y_scroll().child(t)))))
}

fn master_detail(window: &mut Window, cx: &mut App) -> Entity<MasterDetail> {
    let items = vec![
        ListItem::new("an1", "Analisi 1").subtitle("Limiti e derivate").trailing("82%", Tone::Ok).icon(IconName::BookOpen),
        ListItem::new("geo", "Geometria").trailing("—", Tone::Unknown),
    ];
    let detail = |it: &ListItem, _: &mut Window, _: &mut App| SectionHeader::new(it.title.clone()).eyebrow("Materia").into_any_element();
    cx.new(|cx| MasterDetail::new("materie", items, Some("Cerca una materia"), detail, window, cx))
}

/// RQ-10: elenco ad albero; l'app applica gli eventi al proprio vettore e lo rimette con `set_items`.
fn master_detail_folders(window: &mut Window, cx: &mut App) -> Entity<MasterDetail> {
    let items = vec![ListItem::folder("lab", "Laboratorio"), ListItem::new("alfa", "alfa.lab").parent("lab"), ListItem::new("beta", "beta.lab")];
    let md = cx.new(|cx| MasterDetail::new("host", items.clone(), None, |_, _, _| div().into_any_element(), window, cx).multi_select().reorder().collapsed(["lab"]));
    let model = std::rc::Rc::new(std::cell::RefCell::new(items));
    cx.subscribe(&md, move |md, mv: &MasterDetailMove, cx| {
        mv.apply(&mut model.borrow_mut());
        md.update(cx, |t, cx| t.set_items(model.borrow().clone(), cx));
    })
    .detach();
    cx.subscribe(&md, |_, t: &MasterDetailToggle, _| println!("{} {}", t.id, if t.open { "aperta" } else { "chiusa" })).detach();
    md
}

fn settings(window: &mut Window, cx: &mut App) -> Entity<SettingsForm> {
    let nome = cx.new(|cx| InputState::new(window, cx).default_value("Gabriele"));
    let sections = vec![SettingsSection::new("Profilo", vec![
        SettingRow::new("nome", "Nome", SettingControl::Text(nome)).description("Come ti chiama il tutor."),
        SettingRow::new("notifiche", "Promemoria", SettingControl::Switch(true)),
        SettingRow::new("densita", "Densità", SettingControl::Choice(vec!["Comoda".into(), "Compatta".into()], 0)),
        SettingRow::new("reset", "Ripristina", SettingControl::Action("Ripristina".into())),
    ])];
    cx.new(|cx| SettingsForm::new(sections, window, cx))
}

fn settings_events(form: &Entity<SettingsForm>, cx: &mut Context<Home>) -> Subscription {
    cx.subscribe(form, |_, _, ev: &SettingChanged, _| eprintln!("{} = {:?}", ev.id, ev.value))
}

fn data_view(window: &mut Window, cx: &mut App) -> Entity<DataView> {
    let cols = vec![Column::text("Fonte"), Column::number("Peso", 1), Column::status("Stato")];
    cx.new(|cx| {
        DataView::new("fonti", cols, Fonti, window, cx)
            .chips(vec![FilterChip::new("ok", "Lette"), FilterChip::new("dubbio", "Da verificare")])
            .filter(|row, query, chips| (query.is_empty() || row.to_string().contains(query)) && (chips.is_empty() || chips.contains(&row)))
            .detail(|row, _, _| SectionHeader::new(format!("Riga {row}")).into_any_element())
    })
}

fn workbench(window: &mut Window, cx: &mut App) -> Entity<Workbench> {
    let (inspector, console) = instruments(window, cx);
    let plot = cx.new(|_| PlotState::new());
    let wb = cx.new(|cx| Workbench::new("Oscillatore", inspector, console, cx).description("m·x'' + k·x = 0").command("export", "Esporta").explanation("ω₀ = √(k/m)"));
    wb.update(cx, |w, cx| {
        let tabella = ResultView::strings(["t", "x(t)"], vec![vec!["0", "1,00"], vec!["0,1", "0,95"]], window, cx);
        w.set_results([ResultView::Plot(plot).titled("x(t)"), tabella.titled("Valori"), ResultView::Steps(vec![Step::new("Equazione", "m·x'' + k·x = 0").verified(true)]).into()], cx);
        w.set_readouts(vec![Readout::new("Periodo", Some(0.63), "s"), Readout::new("Smorzamento", None, ""), Readout::text("Minimo", "min (−1, −1/e)", "m"), Readout::text("Esito", "verificato", "")], cx);
    });
    wb
}

fn workbench_events(wb: &Entity<Workbench>, cx: &mut Context<Home>) -> Subscription {
    cx.subscribe(wb, |_, _, ev: &WorkbenchEvent, _| match ev {
        WorkbenchEvent::Console(ConsoleEvent::Submit(cmd)) => eprintln!("comando {cmd}"),
        WorkbenchEvent::Command(a) => eprintln!("azione {a}"),
        _ => {}
    })
}

fn shell_with_footer(section: SharedString, cx: &mut Context<Home>) -> AppShell {
    let this = cx.entity();
    AppShell::new("Athena", section)
        .sections([Section::new("oggi", "Oggi", IconName::LayoutDashboard).badge("3"), Section::new("studio", "Studio", IconName::BookOpen), Section::new("profilo", "Profilo", IconName::User).separated()])
        .on_select(move |id, _, cx| this.update(cx, |_, cx| { eprintln!("sezione {id}"); cx.notify(); }))
        .search_hint("Cerca o digita un comando")
        .logo(IconTile::new(IconName::Sparkles).size(TileSize::Xs))
        .action(ThemeToggle::new(Kosmos::get(cx).palette().dark).on_click(|_, cx| install(Kosmos::get(cx).theme, !Kosmos::get(cx).palette().dark, cx)))
        .action(Avatar::new("Marco Rossi"))
        .action(IconButton::new("help", IconName::Settings, "Impostazioni"))
        .rail_footer(StatusDot::new("Sincronizzato", Tone::Ok))
}

// --- scheletri delle ricette (docs/ricette/*.md)

// ricetta guscio: radice della finestra, una vista per sezione
struct Root {
    section: SharedString,
    oggi: Entity<Dashboard>,
    materie: Entity<MasterDetail>,
}

impl Render for Root {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let body: AnyView = match self.section.as_ref() {
            "materie" => self.materie.clone().into(),
            _ => self.oggi.clone().into(),
        };
        AppShell::new("Athena", self.section.clone())
            .sections([Section::new("oggi", "Oggi", IconName::LayoutDashboard), Section::new("materie", "Materie", IconName::BookOpen)])
            .on_select(move |id, _, cx| this.update(cx, |t, cx| { t.section = id.clone(); cx.notify(); }))
            .content(body)
    }
}

// ricetta pagina-dashboard
struct Dashboard;

impl Render for Dashboard {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let trend: Arc<[f64]> = (0..30).map(|i| (i as f64 * 0.3).sin() + 2.).collect();
        let subjects = [("Analisi 1", 0.72), ("Fisica 1", 0.35)].map(|(name, pct)| {
            div().flex().items_center().gap_3().child(ProgressRing::new(pct).size(px(52.))).child(SectionHeader::new(name).eyebrow("Materia"))
        });
        Page::new("Oggi").eyebrow("Lunedì 9 novembre").subtitle("Tre cose da fare")
            .action(Button::new("new", "Nuova sessione").primary().icon(IconName::Plus))
            .child(MetricRow::new().tiles([
                MetricTile::new("Ore di studio", Some(2.5), "h").delta(Some(0.5)).trend(trend).into_any_element(),
                MetricTile::new("Voto medio", None, "").into_any_element(),
            ]))
            .child(CardGrid::new().items(subjects))
    }
}

// ricetta master-detail: la vista possiede l'entità e ascolta l'evento
struct Materie {
    list: Entity<MasterDetail>,
    _sub: Subscription,
}

impl Materie {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let list = master_detail(window, cx);
        let sub = cx.subscribe(&list, |_, _, ev: &MasterDetailEvent, _| {
            let MasterDetailEvent::Selected(id) = ev else { return };
            eprintln!("scelta {id}");
        });
        Self { list, _sub: sub }
    }
}

impl Render for Materie {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Page::new("Materie").child(div().h(px(480.)).child(self.list.clone()))
    }
}

// ricetta vista-dati: filtro con stato dalla sorgente
fn sources_page(view: &Entity<DataView>, cx: &mut App) {
    view.update(cx, |v, cx| v.set_state(PageState::Loading, cx));
    view.update(cx, |v, cx| v.set_state(PageState::error("Non riesco a leggere").detail("Riprova"), cx));
    view.update(cx, |v, cx| {
        v.set_source(Fonti, cx);
        v.set_state(PageState::Ready, cx);
    });
}

// ricetta stati: il valore ignoto resta tale
fn unknown_value() -> impl IntoElement {
    div().flex().gap_3().children([
        MetricTile::new("Temperatura", None, "°C").into_any_element(),
        StatusDot::new("Non misurato", Tone::Unknown).into_any_element(),
        ProgressBar::new(None).into_any_element(),
    ])
}

// segmented che va a capo e slider controllato (valore nella vista, niente entità)
fn segmented_wrap(level: f32, on_level: impl Fn(f32, &mut Window, &mut App) + 'static) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(Segmented::new("materia", ["Fisica 1", "Analisi 1", "Algebra", "Chimica", "Geometria", "Statistica"], 1).wrap(true))
        .child(ControlledSlider::new("livello", level).range(0., 1.).step(0.05).on_change(on_level).on_release(|v, _, _| eprintln!("salva {v}")))
}

// avviso in linea con tono
fn callout() -> impl IntoElement {
    div().flex().flex_col().gap_2().child(Callout::warning("Non verificato numericamente.").title("Attenzione").action(Button::new("verifica", "Verifica"))).child(
        Callout::new(Tone::Ok).icon(IconName::BadgeCheck).child(Pill::new("Calcolato dal motore").tone(Tone::Ok)),
    )
}

// carta ribaltabile con riga dei voti (stato «girata» nella vista) e callout tipizzato con figli
fn carta(girata: bool, on_flip: impl Fn(bool, &mut Window, &mut App) + 'static) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(FlipCard::new("carta").flipped(girata).front("Domanda").back("Risposta").on_flip(on_flip))
        .child(RatingRow::new("voti", [RatingOption::new("Di nuovo", "1 min", Tone::Err), RatingOption::new("Bene", "1 g", Tone::Ok)]).enabled(girata).on_pick(|_, _, _| {}))
        .child(Callout::new(Tone::Accent).icon(IconSource::lucide("circle-question-mark")).title("Prova tu").marked(true).child("f(x) = x² è iniettiva su [0, +∞)?"))
}

// blocco grafico con azioni e controlli
fn figure(plot: &Entity<PlotState>, a: &Entity<SliderState>) -> impl IntoElement {
    FigureCard::new("f(x) = x³ − 3x + 1")
        .note("sposta a")
        .action(IconButton::new("stacca", IconName::PictureInPicture2, "Apri in una finestra"))
        .body_height(px(170.))
        .control(FigureControl::new("a", "−1,50", Slider::new(a)))
        .footer(Pill::new("Calcolato dal motore").tone(Tone::Ok).icon(IconName::BadgeCheck))
        .child(Plot::new(plot))
}

// messaggi di chat: figli arbitrari, azioni sotto, «sta scrivendo»
fn chat() -> impl IntoElement {
    div().flex().flex_col().gap_3().child(ChatMessage::user("u1").child("Non capisco Lagrange.")).child(
        ChatMessage::assistant("a1")
            .child("La tangente è parallela alla secante.")
            .child(Pill::new("Bramanti, p. 212").tone(Tone::Highlight))
            .action(IconButton::new("copia", IconName::Copy, "Copia")),
    ).child(ChatMessage::assistant("a2").typing(true))
}

// barra di scrittura: stato e invio da tastiera nella vista, bottone e chip nel builder
struct Scrivi {
    ask: Entity<TextareaState>,
    _send: Subscription,
}

impl Scrivi {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let ask = cx.new(|cx| Composer::state("Chiedi…", window, cx));
        let _send = Composer::subscribe_send(&ask, window, cx, |t, window, cx| {
            let testo = t.ask.read(cx).value().to_string();
            eprintln!("invio {testo}");
            t.ask.update(cx, |s, cx| s.clean(window, cx));
        });
        Self { ask, _send }
    }
}

impl Render for Scrivi {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Composer::new(&self.ask).above(Pill::new("Collega a Rolle").id("s1")).leading(IconButton::new("allega", IconName::Paperclip, "Allega")).streaming(false).on_send(|_, _| {})
    }
}

// filtri a selezione multipla che vanno a capo: la vista possiede le chiavi accese
fn chips(accesi: Vec<SharedString>, toggle: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> impl IntoElement {
    ChipGroup::new("filtri", [("fis", "Fisica 1"), ("ana", "Analisi 1"), ("alg", "Algebra")]).selected(accesi).on_toggle(toggle)
}

// tendina con ricerca: lo stato lo possiede la vista; la scelta arriva da SelectEvent::Confirm(Some(etichetta))
fn tendina(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let stato = select_state(["Tutti i tipi", "Immagini", "Documenti"], Some(0), window, cx);
    div().w(px(200.)).child(select(&stato, "Tutti i tipi", true))
}

// guida a passi: i passi e l'avanzamento sono della vista
fn guida(passo: usize) -> impl IntoElement {
    TourCard::new("guida", "Guida all'inizio", "Cerca", "Scrivi nel campo per filtrare.").step(passo, 3).highlight(IconName::Search, "Campo di ricerca").overlay(true)
        .on_back(|_, _, _| {}).on_next(|_, _, _| {}).on_close(|_, _, _| {})
}

// QR già calcolato dall'app (cells[riga][colonna], vero = scuro); ricerca svuotabile; capacità assente
fn qr_e_stati(cells: Vec<Vec<bool>>, ricerca: &gpui_kit::Entity<InputState>) -> impl IntoElement {
    div()
        .child(QrCode::new(cells).module(px(5.)))
        .child(Field::new(ricerca).icon(IconName::Search).clearable(true))
        .child(EmptyState::new("Non disponibile").icon(IconName::Lock).detail("Manca il permesso.").hint("Concedilo dalle impostazioni."))
}

// --- pezzi nati dalla cartella ds/ di Athena
fn subhead_and_tone(cx: &App) -> impl IntoElement {
    div()
        .child(Subhead::new("Sottotitolo").flex_1())
        .child(div().text_dim(cx).child("Testo secondario"))
        .child(div().text_faint(cx).child("Testo terziario"))
        .child(div().text_note(cx).child("Nota piccola"))
        .child(div().text_faint(cx).child(MarkedText::new("derivata della funzione", &[(0, 8)])))
        .child(div().relative().w(px(200.)).h(px(100.)).child(RegionHighlight::new(0.1, 0.2, 0.6, 0.7)))
}

fn paint_primitives(w: &mut Window, cx: &mut App, p: Palette) {
    use kosmos::plot::paint;
    let (a, b) = (point(px(0.), px(0.)), point(px(60.), px(40.)));
    paint::stroke(w, &[a, b], p.series(0), 2.);
    paint::stroke_styled(w, &[a, b], p.series(1), 1.5, true);
    paint::fill_polygon(w, &[a, b, point(px(0.), px(40.))], p.series(2));
    paint::arrow(w, a, b, p.accent, 2.);
    paint::dot(w, b, 6., p.accent);
    paint::label(w, cx, "f(x)", a, px(12.), p.fg2, false);
}

fn number_line(cx: &App) -> impl IntoElement {
    div().flex().items_center().child(kosmos::plot::paint::endpoint(12., false, cx)).child(kosmos::plot::paint::span_bar(6., cx).w(px(80.)))
}

fn pixel_split() -> impl IntoElement {
    div().h(px(200.)).child(Split::horizontal("lato").second_px(280.).min(200., 240.).max(480.).on_resize_end(|larghezza, _, _| eprintln!("salva {larghezza}")).first(div().child("Contenuto")).second(div().child("Pannello")))
}

fn tool_launcher(window: &mut Window, cx: &mut App) -> Entity<ToolGrid> {
    let cats = vec![ToolCategory::new("calcolo", "Calcolo", IconSource::lucide("sigma")).description("derivate, integrali"), ToolCategory::new("fisica", "Fisica", IconName::Star)];
    let tools = vec![
        ToolEntry::new("derivata", "Derivate", "calcolo", IconSource::lucide("sigma")).summary("Deriva una funzione.").example("d/dx (x^2 · sin x)"),
        ToolEntry::new("moto", "Moto", "fisica", IconName::Star).summary("Simula un moto.").example("v₀ = 20 m/s"),
    ];
    let grid = cx.new(|cx| ToolGrid::new("launcher", tools, cats, window, cx));
    let weak = grid.downgrade();
    grid.update(cx, |g, cx| {
        g.set_recents(vec!["moto".into()], cx);
        g.on_open(|id, _, _| eprintln!("apri {id}"));
        // l'app possiede i preferiti: la stella chiede, l'app rimanda l'elenco nuovo
        g.on_toggle_favorite(move |id, _, cx| {
            weak.update(cx, |g, cx| g.set_favorites(vec![id.clone()], cx)).ok();
        });
    });
    grid
}

// contenitori da tocco: lo stato (aperto, pagina, in aggiornamento) è della vista
struct Tocco {
    aperto: bool,
    pagina: usize,
    aggiorna: bool,
    /// Un gesto riconosciuto altrove (il compositore) guida il foglio finché è `Some`.
    spinta: Option<f32>,
}

impl Render for Tocco {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let righe = PullToRefresh::new("posta", self.aggiorna)
            .title("Posta")
            .on_refresh({
                let vista = cx.entity();
                move |_, cx| {
                    vista.update(cx, |v, cx| {
                        v.aggiorna = true;
                        cx.notify();
                    })
                }
            })
            .child(
                SwipeRow::new("riga-1", ListRow::new("messaggio-1", "Messaggio"))
                    .leading([SwipeAction::new("Fissa", IconName::Pin).on_click(|_, _| {})])
                    .trailing([SwipeAction::new("Archivia", IconName::Archive).on_click(|_, _| {})]),
            );
        let foglio = BottomSheet::new("foglio", "Dettagli")
            .stops([0.5, 1.])
            .open(self.aperto)
            .progress(self.spinta)
            .on_open_change({
                let vista = cx.entity();
                move |aperto, _, cx| {
                    vista.update(cx, |v, cx| {
                        v.aperto = aperto;
                        cx.notify();
                    })
                }
            })
            .body(Text::body("Corpo del foglio"));
        div().relative().size_full().child(PageView::new("pagine", 2, self.pagina, |i, _, _| Text::body(format!("Pagina {}", i + 1))).on_change({
            let vista = cx.entity();
            move |i, _, cx| {
                vista.update(cx, |v, cx| {
                    v.pagina = i;
                    cx.notify();
                })
            }
        })).child(righe).child(foglio)
    }
}

/// Il lessico «strumento» del launcher di Athena sopra i testi neutri di `ToolGridLabels` (l'app lo mette con `set_labels`).
pub fn tool_lexicon() -> Labels {
    let mut l = Labels::italian();
    l.tool_grid = ToolGridLabels {
        search: "Cerca uno strumento".into(),
        add_more: "Aggiungi un altro strumento".into(),
        empty_category: "Nessuno strumento in questa categoria".into(),
        ..l.tool_grid
    };
    l
}

// --- tocco: notifica, controllo rapido, cursore grande; la tastiera è un'entità che emette `KeyboardEvent`
fn tocco(volume: &Entity<SliderState>) -> impl IntoElement {
    use kosmos::touch::{Notification, NotificationAction, QuickToggle, ToggleState, TouchSlider};
    div()
        .child(Notification::new("n", "Copia in corso").app("File").time("Adesso").progress(Some(0.3)).action(NotificationAction::new("Annulla", |_, _, _| {})).on_dismiss(|_, _, _| {}))
        .child(QuickToggle::new("wifi", IconName::Wifi, "Wi-Fi", ToggleState::On).state_text("Casa").wide(true).on_toggle(|_, _, _| {}).on_details(|_, _, _| {}))
        .child(TouchSlider::new(volume).icon(IconName::Volume2).label("Volume"))
}

fn tastiera_da_tocco(cx: &mut App) -> Entity<kosmos::touch::TouchKeyboard> {
    use kosmos::touch::keyboard::{ENGLISH, ITALIAN, KeyboardEvent, TouchKeyboard};
    let kb = cx.new(|cx| TouchKeyboard::new([&ITALIAN, &ENGLISH], cx));
    cx.subscribe(&kb, |_, ev: &KeyboardEvent, _| eprintln!("{ev:?}")).detach();
    kb
}
