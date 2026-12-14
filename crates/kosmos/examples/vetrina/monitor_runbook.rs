//! Tab «Runbook» del monitor: `ToolGrid` come launcher di azioni operative (lessico d'istanza «azione») e un
//! `Workbench` senza console con una guida a sezioni libere e passaggi con badge propri.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::Text;
use kosmos::*;

use super::dati::{SERVICES, english, tr};

/// (id, categoria, icona, nome, descrizione, comando)
fn actions() -> Vec<(&'static str, &'static str, &'static str, &'static str, &'static str, &'static str)> {
    vec![
        ("restart", "rilascio", "rotate-cw", tr("Riavvio progressivo", "Rolling restart"), tr("Riavvia le repliche una alla volta aspettando che siano pronte.", "Restarts replicas one at a time, waiting for readiness."), "rollout restart deploy/checkout"),
        ("rollback", "rilascio", "undo-2", tr("Torna alla versione precedente", "Roll back"), tr("Rimette in linea l'ultima versione sana e ferma il rilascio.", "Puts the last healthy version back and halts the release."), "rollout undo deploy/checkout"),
        ("canary", "rilascio", "bird", tr("Rilascio canary", "Canary release"), tr("Manda il 5% del traffico alla versione nuova e misura gli errori.", "Sends 5% of traffic to the new version and measures errors."), "canary --weight 5"),
        ("freeze", "rilascio", "snowflake", tr("Congela i rilasci", "Freeze releases"), tr("Blocca nuovi deploy fino a una data.", "Blocks new deploys until a date."), "freeze --until 2026-11-16"),
        ("drain", "traffico", "arrow-down-to-line", tr("Svuota un nodo", "Drain a node"), tr("Sposta il carico e toglie il nodo dal bilanciatore.", "Moves the load and removes the node from the balancer."), "drain node-eu-3"),
        ("shift", "traffico", "split", tr("Sposta il traffico", "Shift traffic"), tr("Cambia la quota di traffico fra due regioni.", "Changes the traffic share between two regions."), "shift eu-west:70 us-east:30"),
        ("limit", "traffico", "gauge", tr("Limita le richieste", "Rate limit"), tr("Mette un tetto alle richieste al secondo per un client.", "Caps requests per second for a client."), "limit --rps 200"),
        ("snapshot", "dati", "database-backup", tr("Copia di sicurezza", "Snapshot"), tr("Salva un'istantanea del database prima di un intervento.", "Saves a database snapshot before a change."), "snapshot db-main"),
        ("restore", "dati", "history", tr("Ripristina da copia", "Restore"), tr("Riporta il database a un'istantanea, con prova a vuoto.", "Restores the database to a snapshot, with a dry run."), "restore --dry-run"),
        ("logs", "diagnostica", "scroll-text", tr("Raccogli i log", "Collect logs"), tr("Scarica gli ultimi 15 minuti di log di un servizio.", "Downloads the last 15 minutes of a service's logs."), "logs checkout --since 15m"),
        ("trace", "diagnostica", "route", tr("Traccia una richiesta", "Trace a request"), tr("Segue una richiesta attraverso i servizi con i tempi.", "Follows a request across services with timings."), "trace req-9f2c"),
    ]
}

fn categories() -> Vec<ToolCategory> {
    vec![
        ToolCategory::new("rilascio", tr("Rilascio", "Release"), IconSource::lucide("rocket")).description(tr("deploy, rollback, congelamento", "deploy, rollback, freeze")),
        ToolCategory::new("traffico", tr("Traffico", "Traffic"), IconSource::lucide("network")).description(tr("nodi, regioni, limiti", "nodes, regions, limits")),
        ToolCategory::new("dati", tr("Dati", "Data"), IconSource::lucide("database")).description(tr("copie e ripristini", "backups and restores")),
        ToolCategory::new("diagnostica", tr("Diagnostica", "Diagnostics"), IconSource::lucide("stethoscope")).description(tr("log e tracce", "logs and traces")),
    ]
}

/// Il lessico d'istanza: questo launcher parla di «azioni» anche se il resto dell'app (o `set_labels`) dice altro.
fn action_labels() -> ToolGridLabels {
    let mut l = if english() { ToolGridLabels::english() } else { ToolGridLabels::italian() };
    l.search = tr("Cerca un'azione", "Search an action").into();
    l.add_more = tr("Aggiungi un'altra azione", "Add another action").into();
    l.empty_category = tr("Nessuna azione in questa categoria", "No actions in this category").into();
    l.recent_hint = tr("eseguite nelle ultime ore", "run in the last hours").into();
    l
}

struct Impact;

impl Render for Impact {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let rows = [
            (IconName::Layers, 0, tr("3 repliche di 3", "3 replicas of 3"), tr("una alla volta, 40 s l'una", "one at a time, 40 s each")),
            (IconName::Timer, 1, tr("circa 2 minuti", "about 2 minutes"), tr("più 30 s di attesa fra le repliche", "plus a 30 s wait between replicas")),
            (IconName::Globe, 2, tr("us-east, 12 400 richieste/s", "us-east, 12,400 requests/s"), tr("nessun errore atteso con una replica spenta", "no errors expected with one replica down")),
        ];
        div().flex().flex_col().gap_3().children(rows.map(|(ic, i, t, d)| {
            div().flex().items_center().gap_3().child(IconTile::new(ic).series(i)).child(div().flex().flex_col().child(Text::body_strong(t)).child(Text::caption(d).ink(Ink::Fg3)))
        }))
    }
}

pub struct Runbook {
    grid: Entity<ToolGrid>,
    wb: Entity<Workbench>,
    open: bool,
}

impl Runbook {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let cats = categories();
        let tools = actions().into_iter().map(|(id, cat, ico, nome, sum, cmd)| ToolEntry::new(id, nome, cat, IconSource::lucide(ico)).summary(sum).example(cmd)).collect();
        let grid = cx.new(|cx| ToolGrid::new("monitor-runbook", tools, cats, window, cx));
        let this = cx.entity().downgrade();
        grid.update(cx, |g, cx| {
            g.set_labels(action_labels(), window, cx);
            g.set_recents(vec!["restart".into(), "logs".into(), "shift".into()], cx);
            g.set_favorites(vec!["rollback".into(), "snapshot".into()], cx);
            g.on_open(move |_, _, cx| {
                this.update(cx, |t, cx| {
                    t.open = true;
                    cx.notify();
                })
                .ok();
            });
        });
        let back = cx.entity().downgrade();
        let inspector = cx.new(|_| ParamInspector::new());
        inspector.update(cx, |i, cx| {
            i.add_group(
                tr("Riavvio", "Restart"),
                vec![
                    ParamSpec::choice("service", tr("Servizio", "Service"), SERVICES.iter().map(|s| s.id)).default("checkout"),
                    ParamSpec::choice("strategy", tr("Strategia", "Strategy"), [tr("Una replica alla volta", "One replica at a time"), tr("A metà", "Half at once")]).default(tr("Una replica alla volta", "One replica at a time")),
                    ParamSpec::bool("dry", tr("Prova a vuoto", "Dry run"), true).description(tr("Mostra il piano senza toccare niente.", "Shows the plan without touching anything.")),
                ],
                window,
                cx,
            );
        });
        let console = cx.new(|cx| Console::new(window, cx).prompt("$"));
        let guide = Guide::new(tr("Come si usa", "How to use it"))
            .what(tr("Riavvia un servizio senza interromperlo: spegne e riaccende le repliche a gruppi, aspettando che siano pronte.", "Restarts a service without downtime: stops and starts replicas in groups, waiting for readiness."))
            .section(tr("Prima di iniziare", "Before you start"), [tr("Controlla che il servizio non abbia un rilascio in corso.", "Check the service has no release in progress."), tr("Avvisa chi è reperibile se tocchi più di una regione.", "Tell the on-call person if you touch more than one region.")])
            .section(tr("Se qualcosa va storto", "If something goes wrong"), [tr("Il riavvio si ferma da solo se una replica non torna pronta entro 90 s.", "The restart halts by itself if a replica is not ready within 90 s."), tr("Usa «Torna alla versione precedente» dal launcher.", "Use “Roll back” from the launcher.")]);
        let wb = cx.new(|cx| {
            Workbench::new(tr("Riavvio progressivo", "Rolling restart"), inspector, console, cx)
                .description(tr("Riavvia un servizio una replica alla volta", "Restarts a service one replica at a time"))
                .icon(IconSource::lucide("rotate-cw"))
                .category(tr("Rilascio", "Release"))
                .run_label(tr("Avvia", "Start"))
                .back(move |_, cx| {
                    back.update(cx, |t, cx| {
                        t.open = false;
                        cx.notify();
                    })
                    .ok();
                })
                .guide(guide)
                .console(false)
        });
        wb.update(cx, |w, cx| {
            let steps = vec![
                Step::new(tr("Controlla lo stato", "Check the state"), tr("3 repliche pronte, nessun rilascio in corso", "3 replicas ready, no release in progress")).badge(tr("pronto", "ready"), Tone::Ok),
                Step::new(tr("Svuota la replica 1", "Drain replica 1"), tr("il traffico passa alle altre due", "traffic moves to the other two")).badge(tr("in coda", "queued"), Tone::Neutral),
                Step::new(tr("Riavvia e aspetta", "Restart and wait"), tr("pronta entro 90 s, altrimenti ci si ferma", "ready within 90 s, otherwise stop")).badge(tr("da approvare", "needs approval"), Tone::Warn),
                Step::new(tr("Ripeti per le altre", "Repeat for the others"), tr("repliche 2 e 3, stessa attesa", "replicas 2 and 3, same wait")).badge(tr("bloccato dal passo 3", "blocked by step 3"), Tone::Err),
            ];
            w.set_panels(
                [
                    Panel::new(tr("Piano", "Plan"), ResultView::Steps(steps)).icon(IconName::FileText).span(Span::new(12).lg(7)),
                    Panel::new(tr("Impatto atteso", "Expected impact"), ResultView::Custom(cx.new(|_| Impact).into())).icon(IconName::Info).span(Span::new(12).lg(5)),
                ],
                cx,
            );
        });
        Self { grid, wb, open: std::env::var("KOSMOS_OPEN").is_ok() }
    }
}

impl Render for Runbook {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        if self.open { div().h(px(760.)).child(self.wb.clone()).into_any_element() } else { self.grid.clone().into_any_element() }
    }
}
