//! Barra superiore compatta del banco: indietro, icona, titolo e categoria, guida, impostazioni, Esegui, menu ⋯.

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::plan::BarPlan;
use super::{Workbench, WorkbenchEvent};
use crate::labels::Labels;
use crate::{Align, Button, Card, IconButton, IconName, IconSource, IconTile, Ink, Kosmos, Pill, Placement, Popover, Text, menu_button, menu_item};

pub(super) type SettingsContent = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

impl Workbench {
    /// La barra compatta si usa appena si dà qualcosa che la riguarda (indietro, icona, categoria, guida, impostazioni).
    pub(super) fn compact_bar(&self) -> bool {
        self.back.is_some() || self.icon.is_some() || self.category.is_some() || self.guide.is_some() || self.settings.is_some()
    }

    /// `plan`: cosa mostrare (sotto `bp_lg` niente scorciatoia, descrizione e categoria; i comandi stanno nel menu ⋯).
    pub(super) fn bar(&self, plan: BarPlan, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let s = k.theme.shape;
        let this = cx.entity();
        let (wl, common, shell) = {
            let l = Labels::get(cx);
            (l.workbench.clone(), l.common.clone(), l.shell.clone())
        };
        let help = self.guide.is_some().then(|| {
            IconButton::new("wb-help", IconSource::lucide("circle-question-mark"), wl.guide.clone()).active(self.guide_open).on_click(cx.listener(|t, _, _, cx| { // componente: IconButton
                t.guide_open = !t.guide_open;
                cx.notify();
            }))
        });
        let settings = self.settings.clone().map(|content| {
            Popover::new("wb-settings")
                .trigger(IconButton::new("wb-settings-btn", IconSource::lucide("sliders-horizontal"), common.settings.clone()))
                .placement(Placement::Bottom)
                .align(Align::End)
                .content(move |w, cx| content(w, cx))
        });
        let more = (!self.actions.is_empty()).then(|| {
            let actions = self.actions.clone();
            menu_button("wb-more", (IconName::Ellipsis, Labels::get(cx).object_list.more.clone()), move |m, _, _| {
                actions.iter().fold(m, |m, (id, label)| {
                    let (this, id) = (this.clone(), id.clone());
                    m.item(menu_item(label.clone(), None, None, move |_, cx| {
                        let id = id.clone();
                        this.update(cx, |_, cx| cx.emit(WorkbenchEvent::Command(id)));
                    }))
                })
            })
        });
        let back = self.back.clone().map(|f| IconButton::new("wb-back", IconName::ArrowLeft, common.back.clone()).shortcut(shell.back_shortcut.clone()).on_click(move |_, w, cx| f(w, cx))); // componente: IconButton
        let run = Button::new("wb-run", self.run_label.clone().unwrap_or_else(|| wl.run.clone())).primary().icon(IconName::Play).when(plan.shortcut, |b| b.shortcut(wl.run_shortcut.clone())).on_click(cx.listener(|_, _, _, cx| cx.emit(WorkbenchEvent::Run))); // componente: Button
        Card::new().padding(s.r_sm).child(
            div()
                .flex()
                .items_center()
                .gap(sp.s3)
                .min_w_0()
                .children(back)
                .children(self.icon.clone().map(IconTile::new))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(sp.s2)
                                .min_w_0()
                                .child(div().truncate().min_w_0().child(Text::h2(self.title.clone())))
                                .children(self.category.clone().filter(|_| plan.category).map(|c| div().flex_none().child(Pill::new(c).tone(crate::Tone::Info)))),
                        )
                        .children(self.description.clone().filter(|_| plan.description).map(|d| Text::caption(d).ink(Ink::Fg2))),
                )
                .children(help)
                .children(settings)
                .child(div().flex_none().child(run))
                .children(more),
        )
    }
}

/// Ctrl+Invio (Cmd+Invio su macOS) lancia l'azione principale. Senza `Modifiers::secondary`, che da gpui-pre 0.3.11 vuole
/// `&App` (piattaforma a runtime): qui basta la piattaforma di compilazione e la funzione resta pura e testabile.
pub(super) fn is_run_shortcut(ks: &Keystroke) -> bool {
    ks.key == "enter" && (if cfg!(target_os = "macos") { ks.modifiers.platform } else { ks.modifiers.control }) && !ks.modifiers.alt && !ks.modifiers.shift
}

#[cfg(test)]
mod tests {
    use super::{Keystroke, is_run_shortcut};
    use gpui_kit::OperatingSystem;

    #[test]
    fn run_shortcut_is_ctrl_enter_only() {
        let os = if cfg!(target_os = "macos") { OperatingSystem::Mac } else { OperatingSystem::Linux };
        let ks = |s: &str| Keystroke::parse_with_os(s, os).unwrap();
        assert!(is_run_shortcut(&ks("secondary-enter")));
        assert!(!is_run_shortcut(&ks("enter")));
        assert!(!is_run_shortcut(&ks("secondary-shift-enter")));
        assert!(!is_run_shortcut(&ks("secondary-a")));
    }
}
