//! Attriti d'API di K-16 / AD-04: la forma corta compila e si comporta.

use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, ParentElement, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{install, presets, Button, CalDate, CalendarHeatmap, DashSection, DatePicker, NumberInput, Stepper, Timeline, row_id};

#[test]
fn le_date_della_heatmap_sono_caldate_o_tuple() {
    let d = CalDate::new(2026, 11, 3);
    let _ = CalendarHeatmap::new().days([(d, 5.), (d.add_days(1), 7.)]).range(d, d.add_days(13));
    let _ = CalendarHeatmap::new().days(vec![((2026, 11, 3), 5.)]).range((2026, 11, 1), (2026, 11, 14));
    assert_eq!(<(i32, u32, u32)>::from(d), (2026, 11, 3));
}

#[test]
fn timeline_vuota_senza_azione_non_chiede_il_tipo() {
    let _ = Timeline::new(Vec::new()).empty("Niente");
    let _ = Timeline::new(Vec::new()).empty_action("Niente", Button::new("nuovo", "Aggiungi"));
}

#[test]
fn dash_section_prende_ogni_elemento() {
    let _ = DashSection::new("Titolo").child(Button::new("a", "A")).child("testo").child(gpui_kit::div());
}

#[test]
fn id_di_riga_senza_tipo_dell_indice() {
    let _ = Button::new(row_id("voce", 0), "A");
    assert_eq!(row_id("voce", 2), gpui_kit::ElementId::NamedInteger("voce".into(), 2));
}

#[test]
fn campo_numerico_vuoto_e_con_valore() {
    let _ = NumberInput::new("n", None).on_clear(|_, _| {}).on_change(|_, _, _| {});
    let _ = NumberInput::new("n", 3.).range(0., 9.);
    let _ = NumberInput::new("n", Some(3.));
}

#[test]
fn stepper_con_i_nomi_dei_passi() {
    let _ = Stepper::new("s", ["Rete", "Chiavi", "Fine"], 1);
    let _ = Stepper::new("s", vec![String::from("Uno")], 0);
}

#[test]
fn oggi_senza_orologio_dell_app() {
    let t = CalDate::today();
    assert!(t.y >= 2026 && (1..=12).contains(&t.m) && (1..=31).contains(&t.d));
    let _ = DatePicker::new("d", None).today_now();
}

struct Vuoto;

impl Render for Vuoto {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(NumberInput::new("vuoto", None)).child(NumberInput::new("pieno", 5.))
    }
}

#[gpui_kit::test]
fn il_campo_vuoto_mostra_testo_vuoto(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let vista = cx.new(|_| Vuoto);
    let window = cx.add_window(|window, cx| gpui_kit::base::Root::new(vista.clone(), window, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(600.), px(300.)));
    inspect::set_active(true);
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    let testi: Vec<String> = inspect::nodes().into_iter().filter(|n| n.probe.role == Role::SpinButton).map(|n| n.probe.text.map(|t| t.to_string()).unwrap_or_default()).collect();
    inspect::set_active(false);
    assert_eq!(testi, ["", "5"]);
}

/// Uno script del repo lanciato dalla radice: (codice d'uscita, stdout + stderr).
fn script(cmd: &str, args: &[&str]) -> (Option<i32>, String) {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = std::process::Command::new(cmd).args(args).current_dir(repo).output().unwrap();
    (out.status.code(), [out.stdout, out.stderr].map(|b| String::from_utf8_lossy(&b).into_owned()).concat())
}

#[test]
fn api_sh_table_porta_alla_tabella_dati() {
    let (code, t) = script(if cfg!(windows) { "python" } else { "python3" }, &["-I", "scripts/api.py", "Table"]);
    assert_eq!(code, Some(0), "{t}");
    for nome in ["DataTable S ", "TableSource T ", "Cell E "] {
        assert!(t.lines().any(|l| l.starts_with(nome)), "manca {nome}: {t}");
    }
}

#[test]
fn scatta_app_senza_cargo_toml_lo_dice() {
    let (code, t) = script("bash", &["scripts/scatta.sh", "--app", "docs:kosmos", "-o", "non_scritto.png"]);
    assert_eq!(code, Some(2), "{t}");
    assert!(t.contains("non c'è un Cargo.toml") && !t.contains("Traceback"), "{t}");
}
