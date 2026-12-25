//! Navigazione (K-11): guscio con indietro/avanti, breadcrumb a 3 livelli e `NavHistory` fra pagine finte.
//! Alt+←/→ e tasti 4/5 del mouse fanno lo stesso dei bottoni. `KOSMOS_THEME=mono`, `KOSMOS_LIGHT=1`,
//! `KOSMOS_SMOKE_SECS=n`; `KOSMOS_WINDOW=LxA` e `KOSMOS_NAV_STEPS=n` (quante pagine visitare all'avvio: 0..=3).
//! Tour sulle ancore del guscio (K-24, `AppShell::tour_anchors`): bottone «Avvia il tour» o `KOSMOS_NAV_TOUR=n` (passo 1..=3).

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::overlays::{self, Command};
use kosmos::*;

#[derive(Clone, PartialEq, Debug)]
enum Route {
    Oggi,
    Materie,
    Materia(&'static str),
    Concetto(&'static str, &'static str),
}

const MATERIE: [(&str, &str); 3] = [("Analisi 1", "Limiti"), ("Fisica 1", "Cinematica"), ("Chimica", "Legami")];

impl Route {
    fn section(&self) -> &'static str {
        if *self == Route::Oggi { "oggi" } else { "materie" }
    }

    /// Voci del breadcrumb, dalla radice alla pagina corrente; l'id è la rotta a cui si torna.
    fn crumbs(&self) -> Vec<Crumb> {
        let materie = Crumb::new("materie", "Materie");
        match self {
            Route::Oggi => vec![Crumb::new("oggi", "Oggi")],
            Route::Materie => vec![materie],
            Route::Materia(m) => vec![materie, Crumb::new(*m, *m).icon(IconName::BookOpen)],
            Route::Concetto(m, c) => vec![materie, Crumb::new(*m, *m).icon(IconName::BookOpen), Crumb::new(*c, *c)],
        }
    }
}

struct Demo {
    history: NavHistory<Route>,
    tour: Entity<Tour>,
}

impl Demo {
    fn go(&mut self, r: Route, cx: &mut Context<Self>) {
        self.history.push(r);
        cx.notify();
    }
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let route = self.history.current().clone();
        let open = |r: Route, id: &'static str, label: &'static str| {
            let this = this.clone();
            Button::new(id, label).on_click(move |_, _, cx| this.update(cx, |d, cx| d.go(r.clone(), cx)))
        };
        let page = match &route {
            Route::Oggi => Page::new("Oggi").subtitle("Prova i bottoni in alto, Alt+← / Alt+→ o i tasti 4/5 del mouse")
                .child({
                    let tour = self.tour.clone();
                    Button::new("tour", "Avvia il tour").on_click(move |_, w, cx| tour.update(cx, |t, cx| t.start(w, cx)))
                })
                .child(open(Route::Materie, "to-materie", "Vai alle materie")),
            Route::Materie => Page::new("Materie").child(CardGrid::new().items(MATERIE.map(|(m, _)| {
                div().flex().flex_col().gap_3().child(SectionHeader::new(m).eyebrow("Materia")).child(open(Route::Materia(m), m, "Apri"))
            }))),
            Route::Materia(m) => {
                let c = MATERIE.iter().find(|(x, _)| x == m).map_or("", |(_, c)| *c);
                let (back, label) = (this.clone(), "Materie");
                Page::new(*m).eyebrow("Materia").subtitle("Pagina di dettaglio: la freccia in testa torna all'elenco")
                    .child(PageHeader::new("Concetti").back(label, move |_, cx| back.update(cx, |d, cx| { d.history.back(); cx.notify(); }))
                        .action(open(Route::Concetto(m, c), "to-concetto", c)))
            }
            Route::Concetto(m, c) => Page::new(*c).eyebrow(*m).subtitle("Terzo livello: il breadcrumb porta a qualsiasi antenato"),
        };
        let go = this.clone();
        let (back, fwd) = (self.history.can_back(), self.history.can_forward());
        let shell = AppShell::new("Athena", route.section())
            .tour_anchors()
            .sections([Section::new("oggi", "Oggi", IconName::LayoutDashboard), Section::new("materie", "Materie", IconName::BookOpen)])
            .on_select(move |id, _, cx| go.update(cx, |d, cx| d.go(if id.as_ref() == "oggi" { Route::Oggi } else { Route::Materie }, cx)))
            .navigation(back, fwd)
            .breadcrumb(Breadcrumb::new(route.crumbs()).on_click(move |id, _, cx| this.update(cx, |d, cx| {
                let r = match id.as_ref() {
                    "oggi" => Route::Oggi,
                    "materie" => Route::Materie,
                    m => Route::Materia(MATERIE.iter().map(|(x, _)| *x).find(|x| *x == m).unwrap_or("Analisi 1")),
                };
                d.go(r, cx);
            })))
            .action(IconButton::new("help", IconName::Settings, "Impostazioni"))
            .content(page);
        div().size_full().child(shell).child(self.tour.clone())
    }
}

fn main() {
    let smoke = std::env::var("KOSMOS_SMOKE_SECS").ok().and_then(|v| v.parse::<u64>().ok());
    let tour_step = std::env::var("KOSMOS_NAV_TOUR").ok().and_then(|v| v.parse::<usize>().ok()).filter(|n| (1..=3).contains(n));
    let steps = std::env::var("KOSMOS_NAV_STEPS").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
    let theme = if std::env::var("KOSMOS_THEME").is_ok_and(|v| v == "mono") { presets::riftgate_mono() } else { presets::athena() };
    let dark = std::env::var("KOSMOS_LIGHT").is_err();
    application().with_assets(AllAssets).run(move |cx| {
        gpui_kit::init(cx);
        register_fonts(cx);
        install(theme, dark, cx);
        overlays::bind_keys(cx);
        bind_navigation_keys(cx);
        overlays::on_open_palette(cx, |_| vec![Command::new("oggi", "Vai a Oggi", "Vai")], |_, _, _| {});
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, window_size(size(px(1180.), px(780.))), cx);
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        let opened = open_window(options, cx, move |window, cx| {
            let d = cx.new(|cx| {
                let tour = cx.new(|cx| {
                    let steps = vec![
                        TourStep::new(AppShell::ANCHOR_SEARCH, "La ricerca", "Il guscio registra il campo di ricerca: nessun riquadro stimato dall'app."),
                        TourStep::new(AppShell::ANCHOR_HISTORY, "La cronologia", "I bottoni indietro e avanti, misurati dove sono disegnati."),
                        TourStep::new(AppShell::section_anchor("materie"), "Una voce di navigazione", "Ogni sezione ha la sua ancora, nella rail e nel dock.").placement(Placement::Right),
                    ];
                    let mut tour = Tour::new(steps, window, cx);
                    if let Some(n) = tour_step {
                        tour.start(window, cx);
                        for _ in 1..n {
                            tour.next(window, cx);
                        }
                    }
                    tour
                });
                let mut history = NavHistory::new(Route::Oggi);
                for r in [Route::Materie, Route::Materia("Analisi 1"), Route::Concetto("Analisi 1", "Limiti")].into_iter().take(steps) {
                    history.push(r);
                }
                Demo { history, tour }
            });
            let (back, fwd) = (d.clone(), d.clone());
            on_navigate(
                cx,
                move |_, cx| back.update(cx, |d, cx| { d.history.back(); cx.notify(); }),
                move |_, cx| fwd.update(cx, |d, cx| { d.history.forward(); cx.notify(); }),
            );
            overlays::root(d, window, cx)
        });
        cx.spawn(async move |cx| {
            if opened.await.is_err() {
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        if let Some(n) = smoke {
            cx.spawn(async move |cx| {
                cx.background_executor().timer(Duration::from_secs(n)).await;
                cx.update(|cx| cx.quit());
            })
            .detach();
        }
    });
}
