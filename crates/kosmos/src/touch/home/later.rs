use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::{App, AppContext, Context, Entity, EntityId, Global, RenderImage, Task, Window};

/// Ciò che si calcola fuori dal thread della finestra, con le immagini che porta sulla GPU.
pub(super) trait Pictures: Send + 'static {
    fn pictures(&self) -> Vec<Arc<RenderImage>>;

    /// Qualcun altro lo sta ancora mostrando: chi lo lascia non tocca la GPU, ci pensa l'ultimo.
    fn shared(&self) -> bool {
        false
    }

    /// Al posto di `old` si vede qualcosa di diverso: altrimenti niente ridisegno.
    fn seen(&self, _old: Option<&Self>) -> bool
    where
        Self: Sized,
    {
        true
    }
}

/// I calcoli chiesti nello stesso disegno: la vista si ridisegna una volta, quando è pronto l'ultimo, non a ognuno.
#[derive(Default)]
struct Round {
    left: Cell<usize>,
    ready: RefCell<Vec<EntityId>>,
}

impl Round {
    /// Quella del disegno in corso; si chiude con lui, così chi chiede sempre non fa aspettare gli altri per sempre.
    fn current(cx: &mut App) -> Rc<Self> {
        if let Some(round) = cx.default_global::<Open>().0.clone() {
            return round;
        }
        let round = Rc::<Self>::default();
        cx.default_global::<Open>().0 = Some(round.clone());
        cx.defer(|cx| cx.default_global::<Open>().0 = None);
        round
    }

    fn leave(&self, ready: Option<EntityId>, cx: &mut App) {
        self.ready.borrow_mut().extend(ready);
        self.left.set(self.left.get() - 1);
        if self.left.get() == 0 {
            self.ready.take().into_iter().for_each(|id| cx.notify(id));
        }
    }
}

#[derive(Default)]
struct Open(Option<Rc<Round>>);

impl Global for Open {}

/// Un valore calcolato in sottofondo per una chiave. Chi disegna non aspetta mai: legge l'ultimo pronto e chiede quello
/// nuovo; quando è arrivato tutto ciò che quel disegno ha chiesto la vista si ridisegna. Un calcolo alla volta: ciò che cambia intanto si rivede a fine corsa.
pub(super) struct Later<K, V> {
    pub done: Option<(K, V)>,
    pending: Option<(Task<()>, Rc<Round>)>,
}

impl<K: PartialEq + Send + 'static, V: Pictures> Later<K, V> {
    /// Lo stato di un elemento: alla sua uscita di scena libera la memoria della GPU.
    pub fn state(id: impl Into<gpui_kit::ElementId>, window: &mut Window, cx: &mut App) -> Entity<Self> {
        window.use_keyed_state(id, cx, |_, cx| {
            cx.on_release(|this: &mut Self, cx| {
                this.replace(None, cx);
                if let Some((_, round)) = this.pending.take() {
                    round.leave(None, cx);
                }
            })
            .detach();
            Self { done: None, pending: None }
        })
    }

    pub fn ready(&self, key: &K) -> bool {
        self.done.as_ref().is_some_and(|(k, _)| k == key)
    }

    /// Mette da subito un valore già pronto altrove.
    pub fn put(&mut self, key: K, value: V, cx: &mut App) {
        self.replace(Some((key, value)), cx);
    }

    /// Avvia il calcolo per `key`, se non è già pronto e nessun altro è in corso.
    pub fn ask(&mut self, key: K, compute: impl FnOnce() -> V + Send + 'static, cx: &mut Context<Self>) {
        if self.pending.is_some() || self.ready(&key) {
            return;
        }
        let round = Round::current(cx);
        round.left.set(round.left.get() + 1);
        let work = cx.background_spawn(async move { compute() });
        let task = cx.spawn(async move |this, cx| {
            let value = work.await;
            this.update(cx, |s, cx| {
                let seen = value.seen(s.done.as_ref().map(|(_, v)| v));
                s.replace(Some((key, value)), cx);
                if let Some((_, round)) = s.pending.take() {
                    round.leave(seen.then(|| cx.entity_id()), cx);
                }
            })
            .ok();
        });
        self.pending = Some((task, round));
    }

    fn replace(&mut self, next: Option<(K, V)>, cx: &mut App) {
        let old = std::mem::replace(&mut self.done, next);
        let kept: Vec<_> = self.done.iter().flat_map(|(_, v)| v.pictures()).map(|i| i.id).collect();
        for image in old.iter().filter(|(_, v)| !v.shared()).flat_map(|(_, v)| v.pictures()).filter(|i| !kept.contains(&i.id)) {
            cx.drop_image(image, None);
        }
    }
}
