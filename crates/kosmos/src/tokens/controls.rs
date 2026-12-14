//! Dettagli dei controlli che cambiano da app a app.

use gpui_kit::{FontWeight, Pixels};

use super::{BorderTone, Level, RadiusStep};
use crate::components::{IconName, Ink};

/// Stile dell'elenco delle conseguenze di una conferma.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsequencesStyle {
    /// Riquadro tinto con un'icona d'avviso per voce.
    Boxed,
    /// Intestazione («Cosa succede:») e voci con il puntino «·», senza riquadro.
    Bulleted,
}

/// Dettagli dei controlli che cambiano da app a app: varianti di stile e le poche misure che non derivano da `Space`,
/// `Shape` o `TypeScale`. Lo stile per app sta qui, nel preset, non in opzioni delle chiamate; spaziature, raggi e testi
/// li danno la scala del tema e i ruoli tipografici (P-15).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Controls {
    /// Peso del testo in evidenza: etichetta del bottone, titolo degli stati e del toast; le scelte di `Segmented` stanno
    /// un gradino (100) sotto.
    pub strong_weight: FontWeight,
    /// Tono delle note secondarie: dettaglio di `EmptyState`, nota di `LabeledField`, dettaglio del toast, etichetta di
    /// `MetricTile`, sottotitolo di `Page`.
    pub note_ink: Ink,
    /// Bordo marcato: bottone secondario e toast.
    pub edge: BorderTone,
    /// Contorno degli elementi neutri (`None` = nessuno): pill neutra, riquadro dell'icona degli stati.
    pub outline: Option<BorderTone>,
    /// Fondo incassato di campi di testo e `Segmented`.
    pub inset_bg: Level,
    /// Come un controllo neutro risponde all'hover oltre al velo del nucleo: testo verso `fg` o fondo `hover`.
    pub hover: HoverStyle,
    /// Altezza dell'interruttore: larghezza `switch_h + s3_5`, pollice `switch_h − 2·bar`.
    pub switch_h: Pixels,
    pub progress_h: Pixels,
    /// Riempimento della barra di avanzamento senza tono né colore esplicito.
    pub progress_fill: ProgressFill,
    /// Raggio dei campi di testo ([`Field`](crate::Field)): `Control` = come i bottoni (pillola nei temi a pillola).
    pub field_radius: RadiusStep,
    pub kbd_bg: Level,
    /// Spessore dell'anello di focus da tastiera (`components/interact`), fuori dal layout a distanza `stroke` dal bordo.
    pub focus_ring_w: Pixels,
    /// Bersaglio minimo di un controllo (WCAG 2.5.8): lato sotto cui un controllo deve avere attorno un cerchio di questo
    /// diametro libero da altri controlli. Lo controlla `scripts/albero.py` sul dump dell'ispettore.
    pub min_target: Pixels,
    /// Bottone `Danger` pieno o a contorno.
    pub danger: DangerStyle,
    /// Padding orizzontale del bottone come frazione della sua altezza.
    pub button_pad_x: f32,
    pub icon_button_radius: RadiusStep,
    pub pill_radius: RadiusStep,
    /// Aspetto e altezza delle scelte di `Segmented`.
    pub segmented: SegmentedStyle,
    pub state_tile_radius: RadiusStep,
    /// Riquadro dell'icona e dettaglio di `ErrorState`.
    pub error: ErrorStyle,
    /// Icona di `ErrorState` quando la chiamata non ne dà una.
    pub error_icon: IconName,
    /// Alone del pallino di `StatusDot` e `Dot`.
    pub dot_halo: DotHalo,
    /// Tono del testo delle voci del menu.
    pub menu_ink: Ink,
    /// Segno, margini e chiusura del toast.
    pub toast: ToastStyle,
    /// Valore, margini e larghezza di `MetricTile`.
    pub metric: MetricStyle,
    /// Disposizione di titolo e azioni dell'intestazione di `Page`.
    pub page_header: PageHeaderStyle,
    /// Margine esterno orizzontale della tabella a righe (intestazione e righe), 0 = a filo del contenitore.
    pub table_outer_pad_x: Pixels,
    /// Giro dell'ordinamento della tabella a righe.
    pub table_sort: SortCycle,
    /// Come `Confirm` mostra le conseguenze.
    pub confirm_consequences: ConsequencesStyle,
    /// Aspetto di `ListRow`.
    pub list_row: ListRowStyle,
    /// Margine interno predefinito di `Card`.
    pub card_pad: Pixels,
}

/// Bottone `Danger`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DangerStyle {
    /// Pieno `err`.
    Filled,
    /// Testo `err`, bordo e hover tenui.
    Outline,
}

/// Riempimento della barra di avanzamento senza tono né colore esplicito.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgressFill {
    Accent,
    /// `fg`, neutro.
    Fg,
}

/// Scelte di `Segmented`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentedStyle {
    /// Scelta attiva sul pannello `surface` con ombra, alta `control_h_sm`.
    Raised,
    /// Scelta attiva piena `primary`, alta `control_h_xs`.
    Primary,
}

/// Stato d'errore.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorStyle {
    /// Riquadro dell'icona tinto `err`, dettaglio libero.
    Tinted,
    /// Riquadro dell'icona neutro, dettaglio in un riquadro `surface` in mono.
    Boxed,
}

/// Toast.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastStyle {
    /// Glifo del tono a sinistra, margine `s3`, titolo e dettaglio a distanza `s1`.
    Glyph,
    /// Pallino centrato sulla prima riga del titolo, margine `s4`, dettaglio attaccato al titolo; la «x» compare al passaggio.
    Dot,
}

/// Tile di misura.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetricStyle {
    /// Valore `display` in mono, larghezza minima e a capo.
    Tile,
    /// Valore `heading` nel font del tema, la tile occupa la larghezza disponibile senza a capo, numero intero semplice.
    Compact,
}

/// Intestazione di `Page`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageHeaderStyle {
    /// Azioni in riga allineate in basso, margini `page_pad`, sottotitolo `lead`.
    Inline,
    /// Azioni che vanno a capo (centrate in verticale), titolo largo almeno `card_min_w`, margini (`page_pad`, `s5`, `s4`),
    /// sottotitolo `small`.
    Wrapping,
}

/// Giro dell'ordinamento della tabella a righe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortCycle {
    /// Crescente, decrescente, di nuovo l'ordine dell'app.
    ThreeState,
    /// Crescente, decrescente, di nuovo crescente.
    TwoState,
}

/// Righe di `ListRow`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListRowStyle {
    /// Riga a riquadro arrotondato, alta `row_h`, testi troncati in `small`.
    Card,
    /// Riga di registro: filetto sotto, raggio 0, alta `row_h − s1`, testi ereditati e non troncati.
    Ledger,
}

/// Risposta all'hover di un controllo neutro (bottone Ghost, scelta non attiva di `Segmented`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoverStyle {
    /// Il testo passa da `fg2` a `fg`.
    Lift,
    /// Il fondo va verso `hover`, il testo resta.
    Fill,
}

/// Alone del pallino di stato.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DotHalo {
    /// Anello tenue del colore (salvo `Unknown`), che entra nell'ingombro.
    Ring,
    /// Ombra esterna solo per `Ok`, che non cambia l'ingombro.
    OkShadow,
}
