//! Tastiera di una colonna lunga di [`Board`](super::Board): attorno alla carta a fuoco la finestra di carte disegnate
//! si allarga a ciò che un tasto può raggiungere (vicine, prima e ultima), così ↑/↓, Home e Fine di `FocusGroup`
//! trovano sempre la carta giusta; quando il fuoco cambia carta da tastiera, la colonna scorre per mostrarla.
//! Una carta spostata con Alt+frecce tiene il fuoco anche se arriva fuori vista: la mossa chiesta si ricorda finché
//! l'app la applica, poi la carta si disegna dove è finita e la sua colonna scorre fino a lì. Negli stessi casi la
//! bacheca scorre di lato quanto basta a mostrare quella colonna. Una carta a fuoco che l'app porta in un'altra colonna
//! di sua iniziativa tiene il fuoco anche se arriva fuori vista, senza far scorrere nulla.

use gpui_kit::*;

use super::{BoardColumn, BoardPos, Cards, visible};

/// La mossa da tastiera che l'app non ha ancora applicato.
#[derive(Clone)]
pub(super) struct Moved {
    card: SharedString,
    from: BoardPos,
    to: BoardPos,
    focus: FocusHandle,
}

/// Ricorda la mossa della carta a fuoco, da `from` verso `to`.
pub(super) fn expect(moved: &Entity<Option<Moved>>, card: SharedString, from: BoardPos, to: BoardPos, window: &Window, cx: &mut App) {
    if let Some(focus) = window.focused(cx) {
        moved.update(cx, |m, _| *m = Some(Moved { card, from, to, focus }));
    }
}

/// Dove è finita la carta mossa, nel fotogramma in cui le colonne cambiano. Finché è ancora al suo posto si aspetta;
/// se intanto il fuoco è andato altrove la mossa si dimentica.
pub(super) fn arrived(moved: &Entity<Option<Moved>>, columns: &mut [BoardColumn], window: &Window, cx: &mut App) -> Option<BoardPos> {
    let m = moved.read(cx).clone()?;
    let mut is_at = |p: BoardPos| columns.get_mut(p.col).is_some_and(|c| p.idx < c.len && c.cards.is_at(p.idx, &m.card));
    let focused = m.focus.is_focused(window);
    if focused && is_at(m.from) {
        return None;
    }
    moved.update(cx, |st, _| *st = None);
    if !focused {
        return None;
    }
    if is_at(m.to) {
        return Some(m.to);
    }
    // L'app l'ha messa altrove (colonna ordinata, filtro): si cerca per chiave.
    let lens: Vec<usize> = columns.iter().map(|c| c.len).collect();
    let mut all = lens.iter().enumerate().flat_map(|(col, &n)| (0..n).map(move |idx| BoardPos { col, idx }));
    all.find(|&p| columns[p.col].cards.is_at(p.idx, &m.card))
}

/// La carta a fuoco all'ultimo fotogramma: dov'era (chiave della colonna e indice).
#[derive(Clone)]
pub(super) struct Held {
    pub col: SharedString,
    pub idx: usize,
    pub card: SharedString,
    pub focus: FocusHandle,
}

/// Dove l'app ha portato la carta a fuoco, se l'ha cambiata di colonna: senza disegnarla là il fuoco passerebbe a una
/// vicina della colonna di partenza. Dentro la stessa colonna ci pensa [`Drawn::follow`].
pub(super) fn carried(held: &Entity<Option<Held>>, columns: &mut [BoardColumn], window: &Window, cx: &mut App) -> Option<(BoardPos, Held)> {
    let h = held.read(cx).clone().filter(|h| h.focus.is_focused(window))?;
    if let Some(c) = columns.iter_mut().find(|c| c.key == h.col)
        && ((h.idx < c.len && c.cards.is_at(h.idx, &h.card)) || (0..c.len).any(|i| c.cards.is_at(i, &h.card)))
    {
        return None;
    }
    let found = columns.iter_mut().enumerate().find_map(|(col, c)| (0..c.len).find(|&i| c.cards.is_at(i, &h.card)).map(|idx| BoardPos { col, idx }));
    if found.is_none() {
        // Tolta dall'app: non si ricerca a ogni fotogramma, anche se nessuno ne eredita il fuoco.
        held.update(cx, |st, _| *st = None);
    }
    found.map(|p| (p, h))
}

/// Carte disegnate all'ultimo fotogramma, con il loro fuoco, e l'ultima vista a fuoco.
#[derive(Default)]
pub(super) struct Drawn {
    pub cards: Vec<(usize, SharedString, FocusHandle)>,
    seen: Option<usize>,
}

impl Drawn {
    /// Le carte possono essere cambiate dall'ultimo fotogramma: quella a fuoco si ritrova per chiave (con il suo indice
    /// si muove anche `seen`, così un aggiornamento dell'app non scorre la colonna). Se non c'è più vale il suo posto,
    /// dove il gruppo passa il fuoco. Da chiamare prima di [`Self::next`].
    pub fn follow(&mut self, n: usize, cards: &mut Cards, window: &Window) {
        let Some((i, key, _)) = self.cards.iter_mut().find(|(_, _, h)| h.is_focused(window)) else { return };
        if *i < n && cards.is_at(*i, key) {
            return;
        }
        let now = (0..n).find(|&j| cards.is_at(j, key)).unwrap_or_else(|| (*i).min(n.saturating_sub(1)));
        if self.seen == Some(*i) {
            self.seen = Some(now);
        }
        *i = now;
    }

    /// La carta a fuoco arrivata in questa colonna per mano dell'app: si disegna col suo fuoco, senza scorrere fino a lei.
    pub fn adopt(&mut self, idx: usize, card: SharedString, focus: FocusHandle) {
        self.cards.push((idx, card, focus));
        self.seen = Some(idx);
    }

    /// Indici, in ordine, delle carte da disegnare in una colonna di `n`; prima porta in vista la carta appena messa a
    /// fuoco da tastiera, o quella `arrived` qui con il suo fuoco. `gap`: margine sopra la prima carta e sotto l'ultima.
    /// Il secondo valore dice se la carta è appena stata raggiunta così (la bacheca scorre di lato fino alla colonna).
    pub fn next(&mut self, scroll: &ScrollHandle, n: usize, pitch: f32, gap: f32, arrived: Option<usize>, window: &Window) -> (Vec<usize>, bool) {
        let focus = arrived.or_else(|| self.cards.iter().find(|(i, _, h)| *i < n && h.is_focused(window)).map(|(i, ..)| *i));
        self.cards.clear();
        let view = f32::from(scroll.bounds().size.height);
        let fresh = arrived.is_some() || (focus != self.seen && window.last_input_was_keyboard());
        let reached = focus.filter(|_| fresh && view > 0.);
        if let Some(f) = reached {
            let offset = scroll.offset();
            scroll.set_offset(point(offset.x, px(-reveal(-f32::from(offset.y), view, f, pitch, gap))));
        }
        self.seen = focus;
        let range = visible(-f32::from(scroll.offset().y), if view > 0. { view } else { 1000. }, pitch, n, 1);
        (with_focus(range, focus, n), reached.is_some())
    }
}

/// La finestra `range` più le carte raggiungibili con un tasto da quella a fuoco.
pub(super) fn with_focus(range: std::ops::Range<usize>, focus: Option<usize>, n: usize) -> Vec<usize> {
    let mut v: Vec<usize> = range.collect();
    if let Some(f) = focus {
        v.extend([0, f.saturating_sub(1), f, (f + 1).min(n - 1), n - 1]);
        v.sort_unstable();
        v.dedup();
    }
    v
}

/// Scorrimento minimo che mostra intera la carta `i` in una colonna alta `view` (se non ci sta, il suo inizio).
pub(super) fn reveal(scroll: f32, view: f32, i: usize, pitch: f32, gap: f32) -> f32 {
    let top = i as f32 * pitch;
    scroll.max(top + pitch + gap - view).min(top)
}
