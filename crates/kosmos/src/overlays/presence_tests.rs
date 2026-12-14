//! Uscite animate (CONTRATTI §C6): dopo la chiusura l'overlay è ancora montato, dopo la durata d'uscita non c'è più;
//! con il movimento ridotto sparisce subito; il toast in hover non scade.
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, IntoElement, Render, TestAppContext, VisualTestContext, Window, div};

use super::{Command, OverlayRoot, Toast, open_palette, root, toast};
use crate::Kosmos;

struct Radice(Entity<OverlayRoot>);
impl Render for Radice {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0.clone()
    }
}

struct Vuota;
impl Render for Vuota {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full()
    }
}

fn setup(cx: &mut TestAppContext, reduce: bool) -> (VisualTestContext, Entity<OverlayRoot>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::install(crate::presets::athena(), true, cx);
        cx.set_reduce_motion(reduce);
    });
    let mut host = None;
    let window = cx.add_window(|window, cx| {
        let v = cx.new(|_| Vuota);
        let h = root(v, window, cx);
        host = Some(h.clone());
        Radice(h)
    });
    let vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.run_until_parked();
    (vcx, host.expect("host"))
}

fn passa(vcx: &mut VisualTestContext, d: std::time::Duration) {
    vcx.executor().advance_clock(d);
    // Nel test i fotogrammi richiesti dall'animazione non partono da soli: si ridisegna a mano.
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

fn motion(vcx: &mut VisualTestContext) -> crate::Motion {
    vcx.update(|_, cx| Kosmos::get(cx).theme.motion)
}

fn toasts(host: &Entity<OverlayRoot>, vcx: &VisualTestContext) -> usize {
    host.read_with(vcx, |h, _| h.toasts.len())
}

#[gpui_kit::test]
fn il_toast_chiuso_resta_montato_per_l_uscita(cx: &mut TestAppContext) {
    let (mut vcx, host) = setup(cx, false);
    let m = motion(&mut vcx);
    vcx.update(|w, cx| toast(Toast::new("ciao"), w, cx));
    passa(&mut vcx, m.slow + m.slow);
    assert_eq!(toasts(&host, &vcx), 1);
    host.update(&mut vcx, |h, cx| h.dismiss_toast(0, cx));
    vcx.run_until_parked();
    assert_eq!(toasts(&host, &vcx), 1, "montato durante l'uscita");
    passa(&mut vcx, m.fast + m.fast);
    assert_eq!(toasts(&host, &vcx), 0, "tolto dopo l'uscita");
}

#[gpui_kit::test]
fn con_movimento_ridotto_il_toast_sparisce_subito(cx: &mut TestAppContext) {
    let (mut vcx, host) = setup(cx, true);
    vcx.update(|w, cx| toast(Toast::new("ciao"), w, cx));
    vcx.run_until_parked();
    host.update(&mut vcx, |h, cx| h.dismiss_toast(0, cx));
    vcx.run_until_parked();
    assert_eq!(toasts(&host, &vcx), 0);
}

#[gpui_kit::test]
fn il_toast_in_hover_non_scade(cx: &mut TestAppContext) {
    let (mut vcx, host) = setup(cx, false);
    let m = motion(&mut vcx);
    vcx.update(|w, cx| toast(Toast::new("ciao"), w, cx));
    vcx.run_until_parked();
    host.update(&mut vcx, |h, cx| h.set_toast_hover(0, true, cx));
    passa(&mut vcx, m.toast + m.toast);
    assert_eq!(host.read_with(&vcx, |h, _| h.toasts.iter().filter(|t| t.is_present()).count()), 1, "in hover non scade");
    host.update(&mut vcx, |h, cx| h.set_toast_hover(0, false, cx));
    passa(&mut vcx, m.toast + m.toast);
    passa(&mut vcx, m.fast + m.fast);
    assert_eq!(toasts(&host, &vcx), 0, "uscito il puntatore scade e sparisce");
}

fn apri_palette(vcx: &mut VisualTestContext) {
    vcx.update(|w, cx| open_palette(w, cx, vec![Command::new("a", "Apri", "G")], |_, _, _| {}));
    vcx.run_until_parked();
}

#[gpui_kit::test]
fn la_palette_chiusa_resta_montata_per_l_uscita(cx: &mut TestAppContext) {
    let (mut vcx, host) = setup(cx, false);
    let m = motion(&mut vcx);
    apri_palette(&mut vcx);
    passa(&mut vcx, m.slow + m.slow);
    vcx.update(|w, cx| host.update(cx, |h, cx| h.close_palette(w, cx)));
    vcx.run_until_parked();
    assert!(host.read_with(&vcx, |h, _| h.palette_leaving.is_some()), "montata durante l'uscita");
    passa(&mut vcx, m.fast + m.fast);
    assert!(host.read_with(&vcx, |h, _| h.palette_leaving.is_none()), "tolta dopo l'uscita");
}

#[gpui_kit::test]
fn con_movimento_ridotto_la_palette_sparisce_subito(cx: &mut TestAppContext) {
    let (mut vcx, host) = setup(cx, true);
    apri_palette(&mut vcx);
    vcx.update(|w, cx| host.update(cx, |h, cx| h.close_palette(w, cx)));
    vcx.run_until_parked();
    assert!(host.read_with(&vcx, |h, _| h.palette_leaving.is_none()));
}

#[gpui_kit::test]
fn i_dialog_di_gpui_component_durano_come_i_token(cx: &mut TestAppContext) {
    let (mut vcx, _) = setup(cx, false);
    let m = motion(&mut vcx);
    let d = vcx.update(|_, cx| gpui_kit::component::theme::Theme::global(cx).motion.duration_normal);
    assert_eq!(d, m.slow);
}
