use gpui_kit::*;
use super::master_detail_columns::ListCell;
use crate::{IconName, Palette, Tone};

/// Colore scelto per l'icona di una cartella.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum IconInk {
    Tone(Tone),
    Color(Hsla),
}

/// Voce dell'elenco.
///
/// `id` è stabile e identifica la voce negli eventi.
#[derive(Clone, Debug)]
pub struct ListItem {
    pub id: SharedString,
    pub title: SharedString,
    pub subtitle: Option<SharedString>,
    pub trailing: Option<(SharedString, Tone)>,
    pub icon: Option<IconName>,
    /// Riga di gruppo (cartella, sezione): non si seleziona, non è un passo delle frecce, non apre il dettaglio.
    pub group: bool,
    /// Cartella che lo contiene (id di una voce `folder`); ordine fra fratelli = ordine del vettore. Ignorato dai `group`.
    pub parent: Option<SharedString>,
    /// Cartella: si apre e si chiude, non si seleziona, non apre il dettaglio.
    pub folder: bool,
    /// Colore dell'icona di una cartella (default `fg3`): un tono di `Palette` o un colore dato dall'utente.
    pub(crate) icon_ink: Option<IconInk>,
    /// Celle dell'elenco a colonne ([`MasterDetail::columns`]), una per colonna; senza, la prima è il titolo.
    pub cells: Vec<ListCell>,
}

impl ListItem {
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self { id: id.into(), title: title.into(), subtitle: None, trailing: None, icon: None, group: false, parent: None, folder: false, icon_ink: None, cells: Vec::new() }
    }

    /// Riga di gruppo: la disegna l'app (o, senza disegno proprio, un titolo di sezione). Con una ricerca attiva resta
    /// finché ne resta una voce che la soddisfa fra questa e il gruppo successivo.
    pub fn group(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self { group: true, ..Self::new(id, title) }
    }

    /// Cartella: clic = apri/chiudi, non si seleziona.
    pub fn folder(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self { folder: true, ..Self::new(id, title) }
    }

    pub fn parent(mut self, id: impl Into<SharedString>) -> Self {
        self.parent = Some(id.into());
        self
    }

    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
        self.subtitle = Some(s.into());
        self
    }

    pub fn trailing(mut self, label: impl Into<SharedString>, tone: Tone) -> Self {
        self.trailing = Some((label.into(), tone));
        self
    }

    pub fn icon(mut self, name: IconName) -> Self {
        self.icon = Some(name);
        self
    }

    /// Colore dell'icona della cartella: un tono di `Palette` (vale anche per le voci con icona, ma solo sulle cartelle
    /// sostituisce `fg3`).
    pub fn icon_tone(mut self, tone: Tone) -> Self {
        self.icon_ink = Some(IconInk::Tone(tone));
        self
    }

    /// Colore dell'icona della cartella scelto dall'utente: un dato dell'app (come l'etichetta di una cartella), non uno
    /// stile; per i colori del tema usa [`ListItem::icon_tone`].
    pub fn icon_color(mut self, color: Hsla) -> Self {
        self.icon_ink = Some(IconInk::Color(color));
        self
    }

    /// Colore dell'icona di una cartella: quello scelto, altrimenti `default`.
    pub(crate) fn folder_ink(&self, p: &Palette, default: Hsla) -> Hsla {
        match self.icon_ink {
            Some(IconInk::Tone(t)) if self.folder => t.color(p),
            Some(IconInk::Color(c)) if self.folder => c,
            _ => default,
        }
    }

    /// Celle per colonna dell'elenco a colonne; la prima colonna porta rientro, chevron e icona della voce.
    pub fn cells(mut self, cells: Vec<ListCell>) -> Self {
        self.cells = cells;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::ListItem;
    use crate::Tone;

    #[test]
    fn a_folder_icon_takes_the_tone_or_the_color_and_a_plain_item_ignores_them() {
        let p = *crate::presets::athena().palette(true);
        let folder = ListItem::folder("f", "Cartella");
        assert_eq!(folder.folder_ink(&p, p.fg3), p.fg3);
        assert_eq!(folder.clone().icon_tone(Tone::Ok).folder_ink(&p, p.fg3), p.ok);
        assert_eq!(folder.icon_color(p.err).folder_ink(&p, p.fg3), p.err);
        assert_eq!(ListItem::new("a", "A").icon_tone(Tone::Ok).folder_ink(&p, p.fg3), p.fg3);
    }
}
