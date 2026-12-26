use std::sync::Arc;

use gpui_kit::{App, AppContext, Context, Entity, RenderImage, Task, Window};

/// Ciò che si calcola fuori dal thread della finestra, con le immagini che porta sulla GPU.
pub(super) trait Pictures: Send + 'static {
    fn pictures(&self) -> Vec<Arc<RenderImage>>;
}

/// Un valore calcolato in sottofondo per una chiave. Chi disegna non aspetta mai: legge l'ultimo pronto e chiede quello
/// nuovo; quando arriva la vista si ridisegna. Un calcolo alla volta: ciò che cambia intanto si rivede a fine corsa.
pub(super) struct Later<K, V> {
    pub done: Option<(K, V)>,
    pending: Option<Task<()>>,
}

impl<K: PartialEq + Send + 'static, V: Pictures> Later<K, V> {
    /// Lo stato di un elemento: alla sua uscita di scena libera la memoria della GPU.
    pub fn state(id: impl Into<gpui_kit::ElementId>, window: &mut Window, cx: &mut App) -> Entity<Self> {
        window.use_keyed_state(id, cx, |_, cx| {
            cx.on_release(|this: &mut Self, cx| this.replace(None, cx)).detach();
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
        let work = cx.background_spawn(async move { compute() });
        self.pending = Some(cx.spawn(async move |this, cx| {
            let value = work.await;
            this.update(cx, |s, cx| {
                s.pending = None;
                s.replace(Some((key, value)), cx);
                cx.notify();
            })
            .ok();
        }));
    }

    fn replace(&mut self, next: Option<(K, V)>, cx: &mut App) {
        let old = std::mem::replace(&mut self.done, next);
        let kept: Vec<_> = self.done.iter().flat_map(|(_, v)| v.pictures()).map(|i| i.id).collect();
        for image in old.iter().flat_map(|(_, v)| v.pictures()).filter(|i| !kept.contains(&i.id)) {
            cx.drop_image(image, None);
        }
    }
}
