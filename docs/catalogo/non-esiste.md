# Non esiste → usa

Generato da `scripts/catalogo.py` da `scripts/non_esiste.py`: i nomi inventati più spesso dagli agenti (errori di compilazione nei transcript), con cosa usare. `scripts/api.sh <nome>` risponde con la stessa riga. Tipo: alias = esiste ora in Kosmos (le deprecate dicono cosa usare), importa = il nome c'è, manca un `use`, icona = variante di `IconName` con altro nome, gpui = manca in GPUI.

| Non esiste | Volte | Usa | Tipo |
|---|---|---|---|
| `Text::display / body / caption / overline / body_strong su gpui_kit::Text` | 13 | `kosmos::Text` (le varianti sono sue): `use kosmos::Text`, mai `gpui_kit::Text` | importa |
| `div().text_dim(cx) / text_note(cx)` | 12 | `use kosmos::TextTone;` (trait, non metodi di gpui) | importa |
| `Div::size / w / child / when / border_l_color / border_1p5` | 12 | esistono: manca `use gpui_kit::prelude::*; use gpui_kit::*;` (Styled, ParentElement, FluentBuilder) | importa |
| `Div::on_hover(..), on_click(..), overflow_y_scroll()` | 6 | servono `.id("x")` (diventa `Stateful<Div>`) e `use gpui_kit::prelude::*`; per lo stile al passaggio `.hover(|s| ..)` | gpui |
| `Div::z_index(n)` | 5 | non esiste in GPUI: `deferred(el).with_priority(n)` per l'ordine di sovrapposizione | gpui |
| `Tone::Bad` | 4 | `Tone::Err` | alias |
| `IconName::Trash2` | 4 | `IconName::Delete` (in `Assets`) o `IconName::Trash` (solo `AllAssets`) | icona |
| `IconName::Waves` | 3 | `IconName::WavesHorizontal` (solo `AllAssets`) | icona |
| `MenuTrigger::dropdown_menu(..)` | 2 | `menu_button(..)` o `menu_dropdown(..)`; `MenuTrigger::bare(..)` per un innesco proprio | gpui-kit |
| `Theme::athena()` | 2 | `Theme::athena()` esiste (alias di `presets::athena()`); `presets::riftgate_mono()` per Riftgate | alias |
| `IconButton::enabled(bool)` | 2 | `.disabled(!ok)`; `enabled` è un alias | alias |
| `Callout::tone(Tone)` | 2 | `Callout::new(tone)` o `Callout::info/success/warning/error`; `tone` esiste | alias |
| `IconName::CircleHelp` | 2 | `IconName::CircleQuestionMark` (solo `AllAssets`) | icona |
| `gpui_kit::IconName` | 2 | `kosmos::IconName` (ri-esportato, con `Assets`/`AllAssets`) | importa |
| `TextVariant::Eyebrow` | 1 | `TextVariant::Overline` (ruolo `eyebrow`); `Eyebrow` è un alias | alias |
| `Tone::Error` | 1 | `Tone::Err` | alias |
| `IconName::History` | 1 | `IconName::RotateCcwClock` o `IconName::Clock` | icona |
| `Column / VStack` | 0 | `Stack` (colonna di blocchi, `.gap(Spacing::S2)`, `Stack::hug()` senza larghezza piena); `Column` esiste solo come colonna di `DataTable`, `Col` è la cella di `Grid` | layout |
| `HStack` | 0 | `Row` (riga, `.gap(..)`, `.items(Items::Center)`); `Cluster` se deve andare a capo | layout |
| `Flex` | 0 | `Row`, `Stack` o `Cluster` secondo l'asse; `Scroll` e `Reel` se scorre | layout |
| `Box` | 0 | `Inset` (padding per passi di `Spacing`), `Frame` (misura, proporzione, ritaglio) o `Layer` (sovrapposizione) | layout |
| `Padding` | 0 | `Inset::new().pad(Spacing::S4)` (o `pad_x`, `pad_y`, `pad_top`, `pad_bottom`) | layout |
