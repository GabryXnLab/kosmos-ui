# Ricetta: dalla cartella `ds/` di Athena a Kosmos (voce K5.10)

**Quando**: si cancella `apps/athena-desktop/src/ds/`. Ogni funzione ha un equivalente in Kosmos; i colori e i raggi
vengono dai token (`Kosmos::get(cx)`), per cui dove Athena chiamava `ds::x(..)` senza `cx` ora serve `cx` (`&App`: un
`&mut Context<T>` o `&mut App` vanno bene). Firme in `docs/CATALOGO.md`; esempi compilati in `examples/catalogo.rs`.

| Athena `ds::X` | Kosmos | Nota |
|---|---|---|
| `section_title(t)` | `Subhead::new(t)` | `.flex_1()`, `.mb_2()` ecc. sul componente; una riga con «…» |
| `Dim::get(cx).note(t)` | `Text::caption(t)` | `fg3` + `text_sm` |
| `Dim` come colore secondario (`theme::text_dim()`) | `.text_dim(cx)` (`fg2`) | trait `TextTone`, vale per ogni `div`/`Stateful<Div>` |
| testo terziario (`theme::text_faint`-simile) | `.text_faint(cx)` (`fg3`) | |
| `stroke`, `stroke_styled`, `fill_polygon`, `arrow`, `label`, `dot` | `kosmos::plot::paint::{stroke, stroke_styled, fill_polygon, arrow, label, dot}` | stesse firme; i colori restano dati del chiamante |
| `endpoint(side, filled)`, `span_bar(t)` | `plot::paint::endpoint(side, filled, cx)`, `plot::paint::span_bar(t, cx)` | accento dai token |
| `highlight(x0,y0,x1,y1)` | `RegionHighlight::new(x0,y0,x1,y1)` | |
| `marked_text(testo, marks)` | `MarkedText::new(testo, marks)` | `clean_marks` pubblico |
| `divider(id, on_grab)` + `Windowed`/drag a mano (`notebook_drag`, `drag.begin`) | `Split::horizontal(id).first_px(w)` / `.second_px(w)` `.min(a, b)` `.max(px)` `.on_resize_end(\|px, w, cx\| salva)` | il gesto, il clamp e la maniglia sono dentro `Split`; l'app salva solo `px` al rilascio. Pannello laterale a destra = `second_px`, a sinistra = `first_px` |
| `Toast`/`ShowToast`, `Tone` | `overlays::{Toast, toast}` e `kosmos::Tone` | già coperto: `Toast::new(msg).tone(Tone::Err).action(label, cb)`; `ShowToast` resta evento di Athena (dipende dal suo `Backend`), e `Tone::Error` → `Tone::Err` |
| `palette_overlay` (aiuto «?») | `overlays::open_dialog` con `Dialog::new(titolo).body(el)` (o `open_sheet`) | il pannello centrato in alto con sfondo che chiude al clic è la palette di Kosmos; per un elenco di scorciatoie basta un `Dialog` (chiude con Esc e clic fuori, gestisce focus). La palette comandi vera è `overlays::open_palette` |
| `Variant`, `button` | `Button` + `ButtonVariant` | già in K1 |
| `slider` | `ControlledSlider` | già in K5.x |
| `open_trash_confirm` | `overlays::open_confirm(.., Confirm::new(..).consequences([..]).danger(), cb)` | già in K5.x |
| `Hue`, `event_block` | resta nell'app (colori per tipo di blocco di Athena: dati, non stile) | `p.series(i)` per i colori |

**Errori tipici**: dimenticare `cx` (`text_dim(cx)`); usare `Split::ratio` quando serve la misura in px (non si salva
in px); chiamare `paint::*` fuori da `canvas(..., paint)`.
