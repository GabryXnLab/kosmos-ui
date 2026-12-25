//! Le dita sulla tastiera, senza GPUI: ognuna è indipendente e decide quale tasto esce e quando.
//! Un tasto esce al rilascio; se un altro dito tocca mentre il primo è giù, il primo esce subito. Un dito esce una volta
//! sola.

/// Cosa c'è sotto un dito: un tasto (indice nella vista) o una variante del popup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Key(usize),
    Alt(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Held,
    /// «Cancella» si sta ripetendo: il rilascio non aggiunge niente.
    Repeating,
    /// Popup delle varianti aperto da questo dito: al rilascio esce solo una variante.
    Popup,
    /// Ha già dato la sua uscita.
    Spent,
}

#[derive(Debug)]
struct Finger {
    id: u64,
    on: Option<Target>,
    mode: Mode,
}

impl Finger {
    fn output(&self) -> Option<Target> {
        match self.mode {
            Mode::Held => self.on,
            Mode::Popup => self.on.filter(|t| matches!(t, Target::Alt(_))),
            Mode::Repeating | Mode::Spent => None,
        }
    }
}

#[derive(Debug, Default)]
pub struct Fingers(Vec<Finger>);

impl Fingers {
    fn get(&mut self, id: u64) -> Option<&mut Finger> {
        self.0.iter_mut().find(|f| f.id == id)
    }

    pub fn knows(&self, id: u64) -> bool {
        self.0.iter().any(|f| f.id == id)
    }

    /// Un dito tocca. Ritorna ciò che esce subito dalle dita già giù. Chi parte fuori dai tasti non scrive mai.
    pub fn start(&mut self, id: u64, on: Option<Target>) -> Vec<Target> {
        self.0.retain(|f| f.id != id);
        if on.is_none() {
            return Vec::new();
        }
        let out = self
            .0
            .iter_mut()
            .filter_map(|f| {
                let out = f.output();
                f.mode = Mode::Spent;
                out
            })
            .collect();
        self.0.push(Finger { id, on, mode: Mode::Held });
        out
    }

    /// Il dito si sposta; `true` se ora è su un altro bersaglio. Uscire dal tasto ferma la ripetizione.
    pub fn moved(&mut self, id: u64, on: Option<Target>) -> bool {
        let Some(f) = self.get(id) else { return false };
        if f.mode == Mode::Spent || f.on == on {
            return false;
        }
        f.on = on;
        if f.mode == Mode::Repeating {
            f.mode = Mode::Held;
        }
        true
    }

    /// Il tasto sotto un dito che può ancora diventare una pressione lunga.
    pub fn held(&self, id: u64) -> Option<usize> {
        self.0.iter().find(|f| f.id == id && f.mode == Mode::Held).and_then(|f| match f.on {
            Some(Target::Key(i)) => Some(i),
            _ => None,
        })
    }

    pub fn start_repeat(&mut self, id: u64) {
        if let Some(f) = self.get(id) {
            f.mode = Mode::Repeating;
        }
    }

    pub fn repeating(&self, id: u64) -> bool {
        self.0.iter().any(|f| f.id == id && f.mode == Mode::Repeating)
    }

    pub fn open_popup(&mut self, id: u64) {
        if let Some(f) = self.get(id) {
            f.mode = Mode::Popup;
        }
    }

    /// Il dito si alza: ciò che esce, se qualcosa.
    pub fn end(&mut self, id: u64) -> Option<Target> {
        let out = self.0.iter().find(|f| f.id == id).and_then(Finger::output);
        self.0.retain(|f| f.id != id);
        out
    }

    /// Tocco preso dal sistema: non esce niente.
    pub fn cancel(&mut self, id: u64) {
        self.0.retain(|f| f.id != id);
    }

    /// Il tasto `i` è premuto da un dito che non ha ancora finito.
    pub fn presses(&self, i: usize) -> bool {
        self.0.iter().any(|f| f.mode != Mode::Spent && f.on == Some(Target::Key(i)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Target::{Alt, Key};

    #[test]
    fn overlapping_fingers_commit_the_first_on_the_second_touch() {
        let mut f = Fingers::default();
        assert!(f.start(1, Some(Key(0))).is_empty());
        assert_eq!(f.start(2, Some(Key(1))), [Key(0)]);
        assert!(!f.presses(0) && f.presses(1));
        assert_eq!(f.end(1), None, "il primo è già uscito");
        assert_eq!(f.end(2), Some(Key(1)));
        assert_eq!(f.end(2), None, "nessuna doppia uscita");
    }

    #[test]
    fn sliding_retargets_and_leaving_the_keys_writes_nothing() {
        let mut f = Fingers::default();
        f.start(1, Some(Key(0)));
        assert!(f.moved(1, Some(Key(3))));
        assert!(!f.moved(1, Some(Key(3))));
        assert_eq!(f.end(1), Some(Key(3)));
        f.start(1, Some(Key(0)));
        f.moved(1, None);
        assert_eq!(f.end(1), None);
        f.start(1, None);
        f.moved(1, Some(Key(0)));
        assert_eq!(f.end(1), None, "partito fuori");
    }

    #[test]
    fn cancel_writes_nothing_and_leaves_the_other_fingers() {
        let mut f = Fingers::default();
        f.start(1, Some(Key(0)));
        f.cancel(1);
        assert_eq!(f.end(1), None);
        assert!(f.start(2, Some(Key(1))).is_empty(), "l'annullato non esce al tocco seguente");
    }

    #[test]
    fn long_press_popup_and_repeat() {
        let mut f = Fingers::default();
        f.start(1, Some(Key(2)));
        assert_eq!(f.held(1), Some(2));
        f.open_popup(1);
        assert_eq!(f.held(1), None);
        assert_eq!(f.end(1), None, "rilascio sul tasto: la base non esce");
        f.start(1, Some(Key(2)));
        f.open_popup(1);
        f.moved(1, Some(Alt(1)));
        assert_eq!(f.end(1), Some(Alt(1)));
        f.start(1, Some(Key(9)));
        f.start_repeat(1);
        assert!(f.repeating(1));
        assert!(f.start(2, Some(Key(0))).is_empty(), "la ripetizione non aggiunge un colpo");
        assert!(!f.repeating(1));
        assert_eq!(f.end(1), None);
    }
}
