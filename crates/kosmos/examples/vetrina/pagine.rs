//! Le pagine della vetrina, condivise con l'esempio `galleria` (che le include con `#[path]`).

#[path = "agenda.rs"]
pub mod agenda;
#[path = "ancorati.rs"]
pub mod ancorati;
#[path = "assistente.rs"]
pub mod assistente;
#[path = "banco_v2.rs"]
pub mod banco_v2;
#[path = "banco.rs"]
pub mod banco;
#[path = "barra_strumenti.rs"]
pub mod barra_strumenti;
#[path = "base.rs"]
pub mod base;
#[path = "calendario.rs"]
pub mod calendario;
#[path = "campi.rs"]
pub mod campi;
#[path = "dashboard.rs"]
pub mod dashboard;
#[path = "dati.rs"]
pub mod dati;
#[path = "griglia.rs"]
pub mod griglia;
#[path = "elementi.rs"]
pub mod elementi;
#[path = "launcher.rs"]
pub mod launcher;
#[path = "layout.rs"]
pub mod layout;
#[path = "moduli.rs"]
pub mod moduli;
#[path = "navigazione.rs"]
pub mod navigazione;
#[path = "elenco_app.rs"]
pub mod elenco_app;
#[path = "elenco_cartelle.rs"]
pub mod elenco_cartelle;
#[path = "elenco_colonne.rs"]
pub mod elenco_colonne;
#[path = "inserimento.rs"]
pub mod inserimento;
#[path = "area_lavoro.rs"]
pub mod area_lavoro;
#[path = "oggetti.rs"]
pub mod oggetti;
#[path = "overlay.rs"]
pub mod overlay;
#[path = "strumenti.rs"]
pub mod strumenti;
#[path = "pannelli.rs"]
pub mod pannelli;
#[path = "grafici.rs"]
pub mod grafici;
#[path = "grafo.rs"]
pub mod grafo;
#[path = "grafo_rete.rs"]
pub mod grafo_rete;
#[path = "albero.rs"]
pub mod albero;
#[path = "albero_conoscenze.rs"]
pub mod albero_conoscenze;
#[path = "viste.rs"]
pub mod viste;
#[path = "tipografia.rs"]
pub mod tipografia;
#[path = "colore.rs"]
pub mod colore;
#[path = "movimento.rs"]
pub mod movimento;
#[path = "monitor.rs"]
pub mod monitor;
#[path = "novita.rs"]
pub mod novita;
#[path = "novita_114a.rs"]
pub mod novita_114a;
#[path = "novita_k23a.rs"]
pub mod novita_k23a;
#[path = "novita_k23b.rs"]
pub mod novita_k23b;
#[path = "carta.rs"]
pub mod carta;
#[path = "studio.rs"]
pub mod studio;
#[path = "tastiera.rs"]
pub mod tastiera;
#[path = "formule.rs"]
pub mod formule;
#[path = "vault.rs"]
pub mod vault;
#[path = "novita_k23c.rs"]
pub mod novita_k23c;
#[path = "stati.rs"]
pub mod stati;
#[path = "media.rs"]
pub mod media;
#[path = "focus.rs"]
pub mod focus;
#[path = "scorrimento.rs"]
pub mod scorrimento;
#[path = "home_mobile.rs"]
pub mod home_mobile;
#[path = "tocco.rs"]
pub mod tocco;
#[path = "layout_animato.rs"]
pub mod layout_animato;
#[path = "../scheletri/viste.rs"]
pub mod scheletri;

use kosmos::prelude::*;

pub struct Page {
    pub title: &'static str,
    #[allow(dead_code)] // la galleria non ha la rail
    pub icon: IconName,
    pub view: AnyView,
}

/// Una riga per pagina: (titolo, icona, vista).
pub fn all(window: &mut Window, cx: &mut App) -> Vec<Page> {
    overlay::open_from_env(window, cx);
    vec![
        Page { title: "Base", icon: IconName::LayoutDashboard, view: cx.new(|cx| base::BasePage::new(window, cx)).into() },
        Page { title: "Dati", icon: IconName::Database, view: cx.new(|cx| dati::DatiPage::new(window, cx)).into() },
        Page { title: "Overlay", icon: IconName::Layers, view: cx.new(|cx| overlay::OverlayPage { anchored: cx.new(|cx| ancorati::AnchoredDemo::new(window, cx)) }).into() },
        Page { title: "Navigazione", icon: IconName::ArrowLeft, view: cx.new(|cx| navigazione::NavigazionePage::new(window, cx)).into() },
        Page { title: "Barra strumenti", icon: IconName::Wrench, view: cx.new(|_| barra_strumenti::BarraStrumentiPage::new()).into() },
        Page { title: "Strumenti", icon: IconName::Terminal, view: cx.new(|cx| strumenti::StrumentiPage::new(window, cx)).into() },
        Page { title: "Pannelli", icon: IconName::PanelTop, view: cx.new(|cx| pannelli::PannelliPage::new(window, cx)).into() },
        Page { title: "Layout", icon: IconName::LayoutGrid, view: cx.new(|_| layout::LayoutPage).into() },
        Page { title: "Dashboard", icon: IconName::LayoutDashboard, view: cx.new(|cx| dashboard::DashboardPage::new(cx)).into() },
        Page { title: "Launcher", icon: IconName::LayoutGrid, view: cx.new(|cx| launcher::LauncherPage::new(window, cx)).into() },
        Page { title: "Calendario", icon: IconName::Calendar, view: cx.new(|cx| calendario::CalendarioPage::new(window, cx)).into() },
        Page { title: "Agenda", icon: IconName::ListChecks, view: cx.new(|cx| agenda::AgendaPage::new(window, cx)).into() },
        Page { title: "Moduli", icon: IconName::LayoutGrid, view: cx.new(|cx| moduli::ModuliPage::new(window, cx)).into() },
        Page { title: "Campi", icon: IconName::Pencil, view: cx.new(|cx| campi::CampiPage::new(window, cx)).into() },
        Page { title: "Banco", icon: IconName::Terminal, view: cx.new(|cx| banco::BancoPage::new(window, cx)).into() },
        Page { title: "Banco v2", icon: IconName::Terminal, view: cx.new(|cx| banco_v2::BancoV2Page::new(window, cx)).into() },
        Page { title: "Grafici", icon: IconName::ChartLine, view: cx.new(|cx| grafici::GraficiPage::new(window, cx)).into() },
        Page { title: "Area di lavoro", icon: IconName::PanelLeft, view: cx.new(|cx| area_lavoro::AreaLavoroPage::new(window, cx)).into() },
        Page { title: "Oggetti", icon: IconName::ListChecks, view: cx.new(|cx| oggetti::OggettiPage::new(window, cx)).into() },
        Page { title: "Grafo", icon: IconName::Network, view: cx.new(grafo::GrafoPage::new).into() },
        Page { title: "Grafo di rete", icon: IconName::Network, view: cx.new(grafo_rete::GrafoRetePage::new).into() },
        Page { title: "Albero", icon: IconName::Network, view: cx.new(|cx| albero::AlberoPage::new(window, cx)).into() },
        Page { title: "Albero conoscenze", icon: IconName::Network, view: cx.new(|cx| albero_conoscenze::AlberoConoscenzePage::new(window, cx)).into() },
        Page { title: "Elementi", icon: IconName::Layers, view: cx.new(|cx| elementi::ElementiPage::new(window, cx)).into() },
        Page { title: "Viste", icon: IconName::Layers, view: cx.new(|cx| viste::VistePage::new(window, cx)).into() },
        Page { title: "Tipografia", icon: IconName::Type, view: cx.new(|_| tipografia::TipografiaPage).into() },
        Page { title: "Colore", icon: IconName::Palette, view: cx.new(|_| colore::ColorePage).into() },
        Page { title: "Movimento", icon: IconName::Play, view: cx.new(movimento::MovimentoPage::new).into() },
        Page { title: "Novità", icon: IconName::Sparkles, view: cx.new(|_| novita::NovitaPage).into() },
        Page { title: "Novità 1.1.4 (a)", icon: IconName::Sparkles, view: cx.new(novita_114a::Novita114aPage::new).into() },
        Page { title: "Lotto K-23 (a)", icon: IconName::Sparkles, view: cx.new(novita_k23a::NovitaK23aPage::new).into() },
        Page { title: "Lotto K-23 (b)", icon: IconName::Sparkles, view: cx.new(novita_k23b::NovitaK23bPage::new).into() },
        Page { title: "Lotto K-23 (c)", icon: IconName::Sparkles, view: cx.new(|cx| novita_k23c::NovitaK23cPage::new(window, cx)).into() },
        Page { title: "Carta e voti", icon: IconName::Layers, view: cx.new(carta::CartaPage::new).into() },
        Page { title: "Studio", icon: IconName::GraduationCap, view: cx.new(|cx| studio::StudioPage::new(window, cx)).into() },
        Page { title: "Formule", icon: IconName::Keyboard, view: cx.new(|cx| formule::FormulePage::new(window, cx)).into() },
        Page { title: "Tastiera", icon: IconName::Keyboard, view: cx.new(|cx| tastiera::TastieraPage::new(window, cx)).into() },
        Page { title: "Vault", icon: IconName::Notebook, view: cx.new(|cx| vault::VaultPage::new(window, cx)).into() },
        Page { title: "Monitor", icon: IconName::Activity, view: cx.new(|cx| monitor::MonitorPage::new(window, cx)).into() },
        Page { title: "Stati", icon: IconName::MousePointerClick, view: cx.new(|_| stati::StatiPage::new()).into() },
        Page { title: "Media", icon: IconName::Image, view: cx.new(|_| media::MediaPage::new()).into() },
        Page { title: "Inserimento", icon: IconName::SquarePen, view: cx.new(|_| inserimento::InserimentoPage::new()).into() },
        Page { title: "Focus", icon: IconName::Keyboard, view: cx.new(|_| focus::FocusPage).into() },
        Page { title: "Scorrimento", icon: IconName::ChevronsUpDown, view: cx.new(|_| scorrimento::ScorrimentoPage::new()).into() },
        Page { title: "Layout animato", icon: IconName::ListTree, view: cx.new(layout_animato::LayoutAnimatoPage::new).into() },
        Page { title: "Assistente", icon: IconName::PanelRight, view: cx.new(|cx| assistente::AssistentePage::new(window, cx)).into() },
        Page { title: "Griglia", icon: IconName::Table, view: cx.new(|cx| griglia::GrigliaPage::new(window, cx)).into() },
        Page { title: "Scheletro guscio", icon: IconName::PanelLeft, view: scheletri::guscio(window, cx, true) },
        Page { title: "Scheletro dashboard", icon: IconName::LayoutDashboard, view: scheletri::pagina_dashboard(cx) },
        Page { title: "Scheletro master-detail", icon: IconName::Columns2, view: scheletri::master_detail(window, cx) },
        Page { title: "Scheletro banco", icon: IconName::Terminal, view: scheletri::banco_strumenti(window, cx) },
        Page { title: "Scheletro vista dati", icon: IconName::Database, view: scheletri::vista_dati(window, cx) },
        Page { title: "Scheletro impostazioni", icon: IconName::Settings, view: scheletri::impostazioni(window, cx) },
        Page { title: "Scheletro stati", icon: IconName::Inbox, view: scheletri::stati(cx) },
        Page { title: "Home mobile", icon: IconName::LayoutGrid, view: cx.new(|_| home_mobile::HomeMobilePage::new()).into() },
        Page { title: "Tocco", icon: IconName::MousePointerClick, view: cx.new(|_| tocco::ToccoPage::new()).into() },
    ]
}
