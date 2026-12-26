//! Copie di un segreto in memoria. Il testo di un campo passa da molte allocazioni (rope, annullamenti, eventi, righe
//! disegnate) che né `InputState` né GPUI azzerano, e di cui dall'esterno non si ha l'indirizzo: l'unico punto comune è
//! la loro liberazione, cioè l'allocatore ([`WipeOnFree`]). [`wipe_input`] fa liberare quelle tenute dal campo.

use std::alloc::{GlobalAlloc, Layout, System};

use gpui_kit::component::input::InputState;
use gpui_kit::{App, Entity, Window};

/// Allocatore che azzera ogni blocco prima di restituirlo a `A`. Facoltativo, lo sceglie l'eseguibile che tratta segreti:
///
/// ```ignore
/// #[global_allocator]
/// static ALLOC: kosmos::WipeOnFree = kosmos::WipeOnFree::SYSTEM;
/// ```
///
/// Vale per tutto il processo. Il costo è una scrittura per blocco liberato, più una copia dove un `Vec` che cresce si
/// sarebbe esteso sul posto. Non copre la memoria che non passa dall'allocatore di Rust (librerie C, Wayland, GPU),
/// lo swap, né un segreto ancora in uso.
pub struct WipeOnFree<A = System>(pub A);

impl WipeOnFree {
    pub const SYSTEM: Self = Self(System);
}

// `realloc` resta quello di default (alloca, copia, `dealloc`): quello di `A` libererebbe il blocco vecchio senza azzerarlo.
//
// SAFETY: ogni chiamata passa ad `A` con gli stessi argomenti; `dealloc` in più scrive solo dentro il blocco.
unsafe impl<A: GlobalAlloc> GlobalAlloc for WipeOnFree<A> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: contratto del chiamante.
        unsafe { self.0.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: contratto del chiamante.
        unsafe { self.0.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr` è un blocco vivo di `layout.size()` byte (contratto del chiamante). Il blocco `asm` è vuoto: dice
        // al compilatore che la memoria viene letta, altrimenti toglierebbe la scrittura che precede una liberazione.
        unsafe {
            ptr.write_bytes(0, layout.size());
            std::arch::asm!("/* {0} */", in(reg) ptr, options(nostack, preserves_flags));
            self.0.dealloc(ptr, layout);
        }
    }
}

/// Svuota un campo segreto appena il valore è stato usato: prima lo sovrascrive, perché il testo tolto può restare nello
/// spazio libero del buffer, poi lo svuota con la sua storia di annullamento. Con [`WipeOnFree`] le copie liberate si
/// azzerano; senza, restano nella memoria libera del processo. Le righe già disegnate si liberano nei fotogrammi dopo.
/// Non emette `InputEvent::Change`.
pub fn wipe_input(state: &Entity<InputState>, window: &mut Window, cx: &mut App) {
    state.update(cx, |s, cx| {
        let filler = "0".repeat(s.text().len());
        s.set_value(filler, window, cx);
        s.set_value("", window, cx);
    });
}

#[cfg(test)]
mod tests {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::WipeOnFree;

    /// Guarda ogni blocco nel momento in cui viene liberato.
    #[derive(Default)]
    struct Witness {
        freed: AtomicUsize,
        dirty: AtomicUsize,
    }

    // SAFETY: passa tutto a `System`; `dealloc` legge solo il blocco che riceve.
    unsafe impl GlobalAlloc for Witness {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            unsafe { System.alloc_zeroed(layout) }
        }

        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            let dirty = unsafe { std::slice::from_raw_parts(ptr, layout.size()) }.iter().any(|b| *b != 0);
            self.freed.fetch_add(1, Ordering::Relaxed);
            self.dirty.fetch_add(usize::from(dirty), Ordering::Relaxed);
            unsafe { System.dealloc(ptr, layout) }
        }
    }

    #[test]
    fn a_block_is_zero_when_freed_even_after_growing() {
        let a = WipeOnFree(Witness::default());
        let secret = b"hunter2-hunter2!";
        let layout = Layout::array::<u8>(secret.len()).unwrap();
        // SAFETY: blocchi vivi, letti e scritti dentro la loro misura e liberati una volta sola.
        unsafe {
            let p = a.alloc(layout);
            p.copy_from_nonoverlapping(secret.as_ptr(), secret.len());
            let grown = a.realloc(p, layout, 64);
            assert_eq!(std::slice::from_raw_parts(grown, secret.len()), secret, "il contenuto segue il blocco");
            assert_eq!(a.0.freed.load(Ordering::Relaxed), 1, "il blocco vecchio passa da dealloc");
            a.dealloc(grown, Layout::from_size_align(64, layout.align()).unwrap());
        }
        assert_eq!((a.0.freed.load(Ordering::Relaxed), a.0.dirty.load(Ordering::Relaxed)), (2, 0));
    }
}
