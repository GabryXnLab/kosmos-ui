//! Componenti nati dalle schermate Studio e Strumenti di Athena: segmented che va a capo, slider controllato.
use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Modifiers, Render, TestAppContext, VisualTestContext, Window, div, point, px, size};
use kosmos::{FlipCard, RatingOption, RatingRow, Callout, ChipGroup, ChatMessage, FigureCard, FigureControl, IconButton, IconName, ControlledSlider, Tone, Segmented, install, presets};

struct Vista {
    chips: Vec<gpui_kit::SharedString>,
    rilasci: usize,
    valore: f32,
    scelta: usize,
}

impl Render for Vista {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let opzioni = ["Uno", "Due", "Tre", "Quattro", "Cinque", "Sei", "Sette", "Otto"];
        div()
            .w(px(300.))
            .flex()
            .flex_col()
            .child(div().debug_selector(|| "seg-riga".into()).child(Segmented::new("s1", opzioni, 0)))
            .child(div().debug_selector(|| "seg-capo".into()).child(Segmented::new("s2", opzioni, self.scelta).wrap(true).on_select({
                let this = this.clone();
                move |i, _, cx| this.update(cx, |t, cx| {
                    t.scelta = i;
                    cx.notify();
                })
            })))
            .child(div().debug_selector(|| "callout".into()).child(Callout::new(Tone::Warn).title("Attenzione").text("Verifica il risultato").child(div().child("dettaglio")).mt_2()))
            .child(div().debug_selector(|| "figura".into()).child(
                FigureCard::new("f(x) = x²").note("sposta a").action(IconButton::new("ap", IconName::Maximize2, "Ingrandisci")).body_height(px(100.)).control(FigureControl::new("a", "1,50", div().h(px(10.)))).footer("ok").child(div().debug_selector(|| "corpo".into()).size_full()),
            ))
            .child(div().debug_selector(|| "chat-ai".into()).child(ChatMessage::assistant("m1").typing(true).action(IconButton::new("cp", IconName::Check, "Copia")).child(div().debug_selector(|| "ai-testo".into()).child("Risposta"))))
            .child(div().flex().child(ChatMessage::user("m2").child(div().debug_selector(|| "me-testo".into()).child("Domanda"))))
            .child(div().debug_selector(|| "chips".into()).child(ChipGroup::new("ch", ["Fisica", "Analisi", "Algebra", "Chimica", "Geometria", "Statistica"]).selected(self.chips.clone()).on_toggle({
                let this = this.clone();
                move |k, _, cx| this.update(cx, |t, cx| {
                    match t.chips.iter().position(|c| c == k) {
                        Some(i) => { t.chips.remove(i); }
                        None => t.chips.push(k.clone()),
                    }
                    cx.notify();
                })
            })))
            .child(div().w(px(300.)).debug_selector(|| "slider".into()).child(
                ControlledSlider::new("sl", self.valore).on_release({
                    let this = this.clone();
                    move |_, _, cx| this.update(cx, |t, _| t.rilasci += 1)
                }).on_change(move |v, _, cx| this.update(cx, |t, cx| {
                    t.valore = v;
                    cx.notify();
                })),
            ))
    }
}

fn finestra(cx: &mut TestAppContext) -> (gpui_kit::Entity<Vista>, VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|_, _| Vista { chips: vec!["Fisica".into()], rilasci: 0, valore: 0.2, scelta: 0 });
    let view = window.root(cx).unwrap();
    let vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(600.), px(900.)));
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui_kit::test]
fn segmented_va_a_capo_e_slider_controllato_segue_il_clic(cx: &mut TestAppContext) {
    let (view, mut vcx) = finestra(cx);
    let riga = vcx.debug_bounds("seg-riga").unwrap();
    let capo = vcx.debug_bounds("seg-capo").unwrap();
    assert!(capo.size.width <= px(300.), "il gruppo che va a capo resta nella larghezza: {:?}", capo.size);
    assert!(capo.size.height > riga.size.height * 1.5, "più righe: {:?} contro {:?}", capo.size, riga.size);
    let sl = vcx.debug_bounds("slider").unwrap();
    vcx.simulate_click(point(sl.left() + sl.size.width * 0.75, sl.center().y), Modifiers::none());
    vcx.run_until_parked();
    view.read_with(&vcx, |v, _| {
        assert!((v.valore - 0.75).abs() < 0.1, "valore {}", v.valore);
        assert_eq!(v.rilasci, 1, "on_release al rilascio");
    });
}

#[gpui_kit::test]
fn callout_mostra_titolo_testo_e_figli(cx: &mut TestAppContext) {
    let (_view, mut vcx) = finestra(cx);
    let c = vcx.debug_bounds("callout").unwrap();
    // titolo, testo e figlio: tre righe impilate più il margine .mt_2() fuori dal fondo
    assert!(c.size.height > px(60.), "callout troppo basso: {:?}", c.size);
    assert!(c.size.width <= px(300.));
}

#[gpui_kit::test]
fn figura_ha_corpo_di_altezza_fissa_e_controlli_sotto(cx: &mut TestAppContext) {
    let (_view, mut vcx) = finestra(cx);
    let corpo = vcx.debug_bounds("corpo").unwrap();
    let figura = vcx.debug_bounds("figura").unwrap();
    assert_eq!(corpo.size.height, px(100.));
    assert!(figura.bottom() > corpo.bottom() + px(20.), "controlli e piè sotto il corpo: {:?} {:?}", figura, corpo);
}

#[gpui_kit::test]
fn messaggio_utente_a_destra_assistente_a_sinistra_con_azioni(cx: &mut TestAppContext) {
    let (_view, mut vcx) = finestra(cx);
    let ai = vcx.debug_bounds("chat-ai").unwrap();
    let ai_t = vcx.debug_bounds("ai-testo").unwrap();
    let me_t = vcx.debug_bounds("me-testo").unwrap();
    assert!(me_t.right() >= px(270.), "l'utente sta a destra: {:?}", me_t);
    assert!(ai_t.left() >= px(40.), "avatar a sinistra del fumetto: {:?}", ai_t);
    assert!(ai.size.height > px(60.), "fumetto + azioni sotto: {:?}", ai.size);
}

struct Barra {
    stato: gpui_kit::Entity<kosmos::TextareaState>,
    inviati: usize,
    fermati: usize,
    streaming: bool,
    _sub: gpui_kit::Subscription,
}

impl Render for Barra {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (a, b) = (cx.entity(), cx.entity());
        div().w(px(400.)).p_2().child(div().debug_selector(|| "barra".into()).child(
            kosmos::Composer::new(&self.stato)
                .streaming(self.streaming)
                .above(kosmos::Pill::new("Fammi un controesempio"))
                .leading(IconButton::new("allega", IconName::Paperclip, "Allega"))
                .on_send(move |_, cx| a.update(cx, |t, _| t.inviati += 1))
                .on_stop(move |_, cx| b.update(cx, |t, _| t.fermati += 1)),
        ))
    }
}

#[gpui_kit::test]
fn composer_invia_con_enter_e_con_il_bottone_poi_ferma(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|window, cx| {
        let stato = cx.new(|cx| kosmos::Composer::state("Chiedi…", window, cx));
        let _sub = kosmos::Composer::subscribe_send(&stato, window, cx, |t: &mut Barra, _, _| t.inviati += 1);
        Barra { stato, inviati: 0, fermati: 0, streaming: false, _sub }
    });
    let view = window.root(cx).unwrap();
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(600.), px(400.)));
    vcx.run_until_parked();
    let stato = view.read_with(&vcx, |v, _| v.stato.clone());
    vcx.update(|window, cx| stato.update(cx, |s, cx| s.focus(window, cx)));
    vcx.simulate_input("ciao");
    vcx.simulate_keystrokes("shift-enter");
    vcx.simulate_input("a capo");
    assert_eq!(stato.read_with(&vcx, |s, _| s.value().to_string()), "ciao\na capo");
    vcx.simulate_keystrokes("enter");
    vcx.run_until_parked();
    view.read_with(&vcx, |v, _| assert_eq!(v.inviati, 1, "Enter invia, Shift+Enter no"));
    let barra = vcx.debug_bounds("barra").unwrap();
    let invio = point(barra.right() - px(8. + 22.), barra.bottom() - px(8. + 22.));
    vcx.simulate_click(invio, Modifiers::none());
    vcx.run_until_parked();
    view.read_with(&vcx, |v, _| assert_eq!(v.inviati, 2, "il bottone invia"));
    view.update(&mut vcx, |v, cx| {
        v.streaming = true;
        cx.notify();
    });
    vcx.run_until_parked();
    vcx.simulate_click(invio, Modifiers::none());
    vcx.run_until_parked();
    view.read_with(&vcx, |v, _| assert_eq!((v.inviati, v.fermati), (2, 1), "in streaming il bottone ferma"));
}

#[gpui_kit::test]
fn chip_multipli_vanno_a_capo_e_si_accendono_al_clic(cx: &mut TestAppContext) {
    let (view, mut vcx) = finestra(cx);
    let c = vcx.debug_bounds("chips").unwrap();
    assert!(c.size.width <= px(300.) && c.size.height > px(40.), "i chip vanno a capo: {:?}", c.size);
    vcx.simulate_click(point(c.left() + px(120.), c.top() + px(14.)), Modifiers::none());
    vcx.run_until_parked();
    view.read_with(&vcx, |v, _| assert_eq!(v.chips.len(), 2, "il secondo chip si accende: {:?}", v.chips));
    vcx.simulate_click(point(c.left() + px(20.), c.top() + px(14.)), Modifiers::none());
    vcx.run_until_parked();
    view.read_with(&vcx, |v, _| assert_eq!(v.chips.len(), 1, "il primo si spegne: {:?}", v.chips));
}

struct Carte {
    girata: bool,
    eventi: Vec<bool>,
    voti: Vec<usize>,
    callout_marcato: bool,
}

impl Render for Carte {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let questo = this.clone();
        div()
            .w(px(700.))
            .flex()
            .flex_col()
            .items_start()
            .child(div().debug_selector(|| "carta".into()).child(
                FlipCard::new("c").flipped(self.girata).front("fronte").back("retro").on_flip(move |g, _, cx| questo.update(cx, |t, cx| {
                    t.eventi.push(g);
                    t.girata = g;
                    cx.notify();
                })),
            ))
            .child(div().w_full().debug_selector(|| "voti".into()).child(
                RatingRow::new("v", [RatingOption::new("No", "1", Tone::Err), RatingOption::new("Si", "2", Tone::Ok)]).enabled(self.girata).on_pick(move |i, _, cx| this.update(cx, |t, _| t.voti.push(i))),
            ))
            .child(div().w_full().debug_selector(|| "co-marcato".into()).child(Callout::new(Tone::Accent).title("Prova tu").marked(self.callout_marcato).child(div().debug_selector(|| "co-figlio".into()).child("formula"))))
            .child(div().w_full().debug_selector(|| "co-senza".into()).child(Callout::info("solo testo")))
    }
}

fn carte(cx: &mut TestAppContext) -> (gpui_kit::Entity<Carte>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    cx.add_window_view(|_, _| Carte { girata: false, eventi: vec![], voti: vec![], callout_marcato: true })
}

#[gpui_kit::test]
fn carta_ha_rapporto_16_10_e_clic_emette_il_ribaltamento(cx: &mut TestAppContext) {
    let (view, vcx) = carte(cx);
    let b = vcx.debug_bounds("carta").unwrap();
    assert_eq!(b.size.width, px(560.));
    assert_eq!(b.size.height, px(350.));
    vcx.simulate_click(b.center(), Modifiers::default());
    view.read_with(vcx, |v, _| assert_eq!(v.eventi, vec![true]));
    vcx.simulate_click(b.center(), Modifiers::default());
    view.read_with(vcx, |v, _| assert_eq!(v.eventi, vec![true, false]));
}

#[gpui_kit::test]
fn carta_risponde_alla_barra_spaziatrice_solo_con_il_focus(cx: &mut TestAppContext) {
    let (view, vcx) = carte(cx);
    vcx.simulate_keystrokes("space");
    view.read_with(vcx, |v, _| assert!(v.eventi.is_empty(), "senza focus Spazio non gira"));
    let b = vcx.debug_bounds("carta").unwrap();
    vcx.simulate_mouse_down(b.center(), gpui_kit::MouseButton::Left, Modifiers::default());
    vcx.simulate_mouse_up(b.center(), gpui_kit::MouseButton::Left, Modifiers::default());
    // Il nucleo attiva al rilascio del tasto (come un clic), non alla pressione.
    vcx.simulate_keystrokes("space");
    let spazio = gpui_kit::Keystroke::parse("space").expect("tasto");
    vcx.simulate_event(gpui_kit::KeyUpEvent { keystroke: spazio });
    view.read_with(vcx, |v, _| assert_eq!(v.eventi.len(), 2, "clic + Spazio"));
}

#[gpui_kit::test]
fn voti_inerti_finche_la_carta_non_e_girata(cx: &mut TestAppContext) {
    let (view, vcx) = carte(cx);
    let b = vcx.debug_bounds("voti").unwrap();
    vcx.simulate_click(point(b.left() + px(10.), b.center().y), Modifiers::default());
    view.read_with(vcx, |v, _| assert!(v.voti.is_empty()));
    view.update(vcx, |v, cx| {
        v.girata = true;
        cx.notify();
    });
    vcx.run_until_parked();
    vcx.simulate_click(point(b.right() - px(10.), b.center().y), Modifiers::default());
    view.read_with(vcx, |v, _| assert_eq!(v.voti, vec![1]));
}

#[gpui_kit::test]
fn callout_con_e_senza_slot_e_marcato(cx: &mut TestAppContext) {
    let (_view, vcx) = carte(cx);
    assert!(vcx.debug_bounds("co-figlio").is_some(), "il figlio è disegnato");
    let (m, s) = (vcx.debug_bounds("co-marcato").unwrap(), vcx.debug_bounds("co-senza").unwrap());
    assert!(m.size.height > s.size.height, "titolo + figlio più alti del solo testo");
}
