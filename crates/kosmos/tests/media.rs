//! P-13d: `Picture` (immagine mancante = stato d'errore con etichetta nell'ispettore, alt come nodo) e `DropZone`
//! (rilascio di file dal sistema: i percorsi arrivano una volta sola; con `on_browse` è un bottone da tastiera).

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Context, ExternalPaths, FileDropEvent, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, point, px, size};
use kosmos::inspect::{self, Inspect, Probe, Role};
use kosmos::{DropZone, Picture, install, presets};

type Log = Rc<RefCell<Vec<Vec<PathBuf>>>>;

struct Vista {
    drops: Log,
    browses: Rc<RefCell<usize>>,
}

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (d, b) = (self.drops.clone(), self.browses.clone());
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(Picture::new("manca", "/non/esiste/niente.png", "Copertina").h(px(100.)))
            .child(Picture::new("attesa", |_: &mut Window, _: &mut gpui_kit::App| None, "In arrivo").h(px(100.)))
            .child(div().w(px(400.)).child(Picture::new("rapporto", |_: &mut Window, _: &mut gpui_kit::App| None, "Rapporto").aspect_ratio(2.0).overlay(div().size_full().probe(|| Probe::new(Role::Heading).text("sopra")))))
            .child(div().w(px(200.)).child(Picture::new("stretta", |_: &mut Window, _: &mut gpui_kit::App| None, "Stretta").w(px(320.)).aspect_ratio(2.0)))
            .child(div().flex_none().w(px(300.)).h(px(120.)).child(Picture::new("pieno", "/non/esiste/pieno.png", "Pieno").fill().fallback(|_, _| div().size_full().probe(|| Probe::new(Role::Heading).text("mio errore")).into_any_element())))
            .child(DropZone::new("zona").on_drop(move |p, _, _| d.borrow_mut().push(p.to_vec())))
            .child(DropZone::new("zona-tasto").on_browse(move |_, _| *b.borrow_mut() += 1))
    }
}

fn draw(vcx: &mut VisualTestContext) {
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

// Un solo test: l'ispettore è globale al processo.
#[gpui_kit::test]
fn immagine_e_zona_di_rilascio(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let (drops, browses): (Log, Rc<RefCell<usize>>) = (Rc::default(), Rc::default());
    let (d, b) = (drops.clone(), browses.clone());
    let window = cx.add_window(|window, cx| gpui_kit::base::Root::new(cx.new(|_| Vista { drops: d, browses: b }), window, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(700.), px(1000.)));
    vcx.update(|w, _| w.activate_window());
    inspect::set_active(true);
    for _ in 0..4 {
        draw(&mut vcx);
        vcx.executor().advance_clock(std::time::Duration::from_millis(400));
    }
    draw(&mut vcx);

    let nodes = inspect::nodes();
    let by = |t: &str| nodes.iter().filter(|n| n.probe.text.as_deref() == Some(t)).cloned().collect::<Vec<_>>();
    let alt = by("Copertina");
    assert!(alt.len() == 1 && alt[0].probe.role == Role::Image, "alt dell'immagine: {nodes:?}");
    let err = by("Immagine non disponibile");
    assert!(err.len() == 1 && err[0].probe.role == Role::Alert, "stato d'errore con etichetta: {nodes:?}");
    assert!(alt[0].bounds.contains(&err[0].bounds.center()), "l'errore sta dentro l'immagine");
    assert_eq!(by("In arrivo").len(), 1, "l'immagine in attesa ha il suo nodo");
    assert!(by("In arrivo")[0].probe.role == Role::Image);

    // aspect_ratio: 400 px di larghezza, rapporto 2 -> 200 px di altezza; l'overlay occupa lo stesso riquadro.
    let ratio = by("Rapporto");
    let b = ratio[0].bounds;
    assert!((b.size.width.as_f32() - 400.).abs() < 0.5 && (b.size.height.as_f32() - 200.).abs() < 0.5, "aspect_ratio 2.0: {b:?}");
    // w è un massimo: in un contenitore da 200 px il riquadro è 200x100.
    let b = by("Stretta")[0].bounds;
    assert!((b.size.width.as_f32() - 200.).abs() < 0.5 && (b.size.height.as_f32() - 100.).abs() < 0.5, "w(320) in 200 px: {b:?}");
    // fill: riempie il contenitore 300x120.
    let b = by("Pieno")[0].bounds;
    assert!((b.size.width.as_f32() - 300.).abs() < 0.5 && (b.size.height.as_f32() - 120.).abs() < 0.5, "fill: {b:?}");
    // fallback personalizzato: al posto di icona ed etichetta, il nodo resta.
    assert_eq!(by("mio errore").len(), 1, "fallback dell'app chiamato: {nodes:?}");
    assert_eq!(by("Immagine non disponibile").len(), 1, "solo l'altra immagine ha l'etichetta di default");
    let over = by("sopra");
    assert!(over.len() == 1 && (over[0].bounds.size.height.as_f32() - 198.).abs() < 0.5, "overlay sul riquadro (dentro il bordo da 1 px): {nodes:?}");

    let zone = by("Trascina qui i file");
    let plain = zone.iter().find(|n| n.probe.role == Role::DropZone).cloned().expect("zona senza bottone");
    let button = zone.iter().find(|n| n.probe.role == Role::Button).cloned().expect("zona con bottone");
    assert!(!plain.probe.focusable && button.probe.focusable && !button.probe.disabled);

    // Rilascio: entra, passa, si rilascia; i percorsi arrivano una volta sola.
    let at = plain.bounds.center();
    let files = ExternalPaths(["/tmp/a.png", "/tmp/b.pdf"].map(PathBuf::from).into_iter().collect());
    vcx.simulate_event(FileDropEvent::Entered { position: at, paths: files });
    vcx.simulate_event(FileDropEvent::Pending { position: at });
    draw(&mut vcx);
    assert!(drops.borrow().is_empty(), "niente prima del rilascio");
    vcx.simulate_event(FileDropEvent::Submit { position: at });
    vcx.simulate_event(FileDropEvent::Exited);
    draw(&mut vcx);
    assert_eq!(*drops.borrow(), [vec![PathBuf::from("/tmp/a.png"), PathBuf::from("/tmp/b.pdf")]]);

    // Fuori dalla zona non parte nulla.
    let away = ExternalPaths([PathBuf::from("/tmp/c.png")].into_iter().collect());
    vcx.simulate_event(FileDropEvent::Entered { position: point(px(5.), px(5.)), paths: away });
    vcx.simulate_event(FileDropEvent::Submit { position: point(px(5.), px(5.)) });
    vcx.simulate_event(FileDropEvent::Exited);
    draw(&mut vcx);
    assert_eq!(drops.borrow().len(), 1);

    // Alternativa da tastiera: il bottone si attiva con un clic una volta.
    inspect::set_active(false);
    vcx.simulate_click(button.bounds.center(), gpui_kit::Modifiers::default());
    draw(&mut vcx);
    assert_eq!(*browses.borrow(), 1);
}
