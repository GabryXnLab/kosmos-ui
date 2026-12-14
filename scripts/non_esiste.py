"""Tabella «non esiste → usa» (voce A-10): i nomi inventati più spesso dagli agenti.

Fonte unica di docs/catalogo/non-esiste.md, della sezione dell'indice e di `scripts/api.sh <nome>` (che risponde con
la riga giusta se il nome non esiste). Frequenze: errori E0599/E0432/E0433 nei transcript di Athena, Riftgate e Kosmos
fino al 2026-11-24 (docs/MISURE.md §Nomi inventati). Un alias vero nel codice porta «alias» nella colonna Tipo.
Righe: (nome come lo scrive l'agente, frequenza, cosa usare, tipo).
"""
ROWS = [
    ("Text::display / body / caption / overline / body_strong su gpui_kit::Text", 13,
     "`kosmos::Text` (le varianti sono sue): `use kosmos::Text`, mai `gpui_kit::Text`", "importa"),
    ("div().text_dim(cx) / text_note(cx)", 12, "`use kosmos::TextTone;` (trait, non metodi di gpui)", "importa"),
    ("TextVariant::Eyebrow", 1, "`TextVariant::Overline` (ruolo `eyebrow`); `Eyebrow` è un alias", "alias"),
    ("Tone::Bad", 4, "`Tone::Err`", "alias"),
    ("IconName::Trash2", 4, "`IconName::Delete` (in `Assets`) o `IconName::Trash` (solo `AllAssets`)", "icona"),
    ("IconName::Waves", 3, "`IconName::WavesHorizontal` (solo `AllAssets`)", "icona"),
    ("Div::z_index(n)", 5, "non esiste in GPUI: `deferred(el).with_priority(n)` per l'ordine di sovrapposizione", "gpui"),
    ("Div::on_hover(..), on_click(..), overflow_y_scroll()", 6,
     "servono `.id(\"x\")` (diventa `Stateful<Div>`) e `use gpui_kit::prelude::*`; per lo stile al passaggio `.hover(|s| ..)`", "gpui"),
    ("Div::size / w / child / when / border_l_color / border_1p5", 12,
     "esistono: manca `use gpui_kit::prelude::*; use gpui_kit::*;` (Styled, ParentElement, FluentBuilder)", "importa"),
    ("MenuTrigger::dropdown_menu(..)", 2, "`menu_button(..)` o `menu_dropdown(..)`; `MenuTrigger::bare(..)` per un innesco proprio", "gpui-kit"),
    ("Theme::athena()", 2, "`Theme::athena()` esiste (alias di `presets::athena()`); `presets::riftgate_mono()` per Riftgate", "alias"),
    ("IconButton::enabled(bool)", 2, "`.disabled(!ok)`; `enabled` è un alias", "alias"),
    ("Callout::tone(Tone)", 2, "`Callout::new(tone)` o `Callout::info/success/warning/error`; `tone` esiste", "alias"),
    ("Tone::Error", 1, "`Tone::Err`", "alias"),
    ("IconName::CircleHelp", 2, "`IconName::CircleQuestionMark` (solo `AllAssets`)", "icona"),
    ("IconName::History", 1, "`IconName::RotateCcwClock` o `IconName::Clock`", "icona"),
    # Nomi di layout previsti (A-02b), non ancora misurati nei transcript: frequenza 0.
    ("Column / VStack", 0, "`Stack` (colonna di blocchi, `.gap(Spacing::S2)`, `Stack::hug()` senza larghezza piena); `Column` esiste solo come colonna di `DataTable`, `Col` è la cella di `Grid`", "layout"),
    ("HStack", 0, "`Row` (riga, `.gap(..)`, `.items(Items::Center)`); `Cluster` se deve andare a capo", "layout"),
    ("Flex", 0, "`Row`, `Stack` o `Cluster` secondo l'asse; `Scroll` e `Reel` se scorre", "layout"),
    ("Box", 0, "`Inset` (padding per passi di `Spacing`), `Frame` (misura, proporzione, ritaglio) o `Layer` (sovrapposizione)", "layout"),
    ("Padding", 0, "`Inset::new().pad(Spacing::S4)` (o `pad_x`, `pad_y`, `pad_top`, `pad_bottom`)", "layout"),
    ("gpui_kit::IconName", 2, "`kosmos::IconName` (ri-esportato, con `Assets`/`AllAssets`)", "importa"),
]
ALIAS_FLAG = {"alias"}


def key(s):
    return "".join(c for c in s.lower() if c.isalnum())


def lookup(name):
    """righe che citano `name` (nome intero o ultimo segmento di un percorso `A::b`)."""
    n = key(name)
    return [r for r in ROWS if n and n in key(r[0])]


def exact(name):
    """righe il cui nome (anche una di più alternative `A / B`) è proprio `name`: per un nome che esiste ma in altro senso."""
    n = key(name)
    return [r for r in ROWS if n in {key(x) for x in r[0].split(" / ")}]


def table(with_freq=True):
    out = ["| Non esiste | Volte | Usa | Tipo |", "|---|---|---|---|"]
    for r in sorted(ROWS, key=lambda r: -r[1]):
        out.append("| `%s` | %d | %s | %s |" % r)
    return out
