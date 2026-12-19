# Scheda: input (base/input + component/input)

Fonte: gpui-kit-component@370ff11, Apache-2.0, copyright 2024-2026 Longbridge (`LICENSE-APACHE:1`); nessun `NOTICE` nella radice. Percorsi relativi alla fonte.

## Cosa fa
Motore di editing di testo a strati. `crates/base/src/input/README.md:6-20` descrive il layout.
- `base/`: motore condiviso con stato, layout, cursore, selezione, movimento, selezione touch, maschere, integrazione nativa e pittura. `element.rs` ha 11720 righe e `state.rs` 16659.
- `input/`, `textarea/`, `editor/`: tre facciate (una riga, multiriga, editor di codice). Quella editor aggiunge display map, evidenziazione, ricerca, diagnostica, decorazioni, indentazione e LSP (`base/src/input/README.md:12-17`).
- `crates/component/src/input/`: gli elementi veri per l'app (`Input`, `Textarea`, `Editor`, `NumberInput`, `OtpInput`, `search`, `group`) e i popover (completamento, hover, `list_popup.rs`, `overlay.rs`). Rieseporta il motore da `component/src/input/mod.rs:1-60`; `InputBaseState` resta `pub(crate)`.
- Il motore interno è pensato per non uscire: i componenti lo usano tramite lo stato concreto, non l'API pubblica (`component/src/input/mod.rs:23-25`).

## Stati
- Disabilitato, sola lettura, mascherato, vuoto con pulsante «cancella», con bordo e bordo al focus (`component/src/input/input.rs:446-509`).
- Modalità tipizzate: una riga, multiriga, editor (`base/src/input/base/mode.rs`, `kind.rs`).
- Composizione IME e selezione touch (`base/.../touch.rs`, test `composition.rs`).
- Per l'editor: caret lampeggiante con politica globale `CursorBlink` (`base/.../blink_cursor.rs:11-50`, default 500 ms, ma `steady` e timeout di inattività), ripiegatura, diagnostica per riga, hover, suggerimento in linea.

## API pubblica (solo nomi)
- Builder di `Input`: `new`, `prefix`, `suffix`, `cleanable`, `mask_toggle`, `content_type`, `role`, `disabled`, `readonly`, `tab_index`, `context_menu`, `on_paste`, `token`, `on_token_click`, `on_token_hover`, `aria_label`, `accessibility_id`, `appearance`, `bordered`, `focus_bordered`, `list` (`component/src/input/input.rs:296-542`).
- Elementi gemelli: `Textarea`, `Editor`, `NumberInput`, `OtpInput` (`groups`), gruppo di input (`component/src/input/group.rs`).
- Stato: `InputState`, `TextareaState`, `EditorState`, evento `InputEvent`, `InputEdit`, `MaskPattern` (`mask_pattern.rs:5-20`, token Digit, Letter, LetterOrDigit, Sep, Any), `Selection`, `Rope`, azioni di tastiera (lista in `mod.rs:23-45`).
- Provider (trait da implementare): `CompletionProvider` (completamenti + completamento in linea con debounce predefinito 300 ms, `completions.rs:146-215`), `HoverProvider`, `DefinitionProvider`, `CodeActionProvider`, `InlayHintProvider`, `DocumentColorProvider`, `DocumentRangeSemanticTokensProvider`, `LineDecorationProvider`, `SpacerProvider`, `SyntaxContextProvider`, `LanguageProvider`, `SpellChecker`.
- Dati: `Diagnostic`, `AutoClosingPair`, `BracketPair`, `IndentationRules`, `FoldRange`, `GutterDecoration`, `OverviewRulerDecoration`, `InlineToken`; evidenziatori di completamento `highlight_prefix`/`highlight_contains`/`highlight_characters` (`completions.rs:28-75`).
- `InputContextMenuCapabilities`: builder `disabled`, `readonly`, `code_editor`, `selection`, `masked`, `go_to_definition`, `code_actions` (`base/src/input/base/mod.rs:25-80`): il menu legge cosa il campo sa fare invece di indovinarlo.

## Focus, tastiera, accessibilità
- Azioni GPUI per ogni movimento e cancellazione (parola, riga, pagina, inizio/fine, undo/redo).
- Accessibilità seria: `a11y_text.rs:1-30` pubblica il testo come `TextRun` per grafema, con posizioni dei caratteri solo se il layout del frame precedente coincide col testo; sotto `window.is_a11y_active()` (`a11y_text.rs:52`), mai con il campo mascherato. Oltre una soglia il multiriga espone solo un estratto di 4 KiB attorno al caret (`a11y_text.rs:29`).
- `Input::role`, `aria_label`, `accessibility_id` e `a11y_disabled` per il nome e il ruolo; tab index esplicito.

## Prestazioni
- Testo in `Rope` (ropey) con `sum_tree`; layout solo delle righe visibili.
- Righe lunghe: cache per editor di `CellIndex` con tetto 8 MB, finestra di 128 colonne di margine e quantizzata a 256 per riusare la cache di layout di GPUI durante lo scroll (`base/.../long_lines.rs:1-30`); riuso per confronto di testo dopo la modifica.
- Display map a tre proiezioni: ritorno a capo, ripiegatura, spaziatori (`display_map/display_map.rs:1-30`).
- Undo con transazioni a tetto (1000 transazioni, 1000 cambi) e fusione dei tasti consecutivi per intenzione (`undo_manager.rs:7-20`).
- Non verificato: allocazioni per fotogramma in `element.rs`.

## Test
`crates/kit/tests/integration/input/`: completions (~2050 righe), textarea, editor, constraints, history (undo), lifecycle, composition (IME), inlay_hints, hover, editing; più `input.rs`, `input_focus.rs` e test unitari accanto al codice (es. `a11y_text.rs:612` per il limite dell'estratto, `char_widths/tests.rs`, `group/tests.rs`). I test sono di comportamento su GPUI di test: riutilizzabili come specifica.

## Metodologia
- Facciata esterna unica (`mod.rs` come «seam») con riorganizzazione interna invisibile ai chiamanti (`README.md:6-8`).
- Capacità passate come valore immutabile, non come flag sparsi (`InputContextMenuCapabilities`).
- Provider come trait opzionali sull'editor: l'app porta il dominio (LSP o altro), il motore porta la UI.
- Accessibilità progettata per le tecnologie assistive (AccessKit) con limiti dichiarati nel commento.

## Come starebbe in Kosmos
Kosmos ha già `Field` (`crates/kosmos/src/components/field.rs:20`, involucro dell'`InputState` di gpui-component con `label`, `invalid`, `clearable`, `revealable`, `unit`, `trailing`, `disabled`), `TextArea`, `NumberInput`, `TagField`, `LabeledField`. Il motore non va riscritto: è la base che la 0.11 di gpui-kit già fornisce (tipo `InputState`), quindi l'esito del confronto per i nomi grezzi è «in-base».
Cosa può mancare e valere una voce:
1. Campo OTP (`OtpInput`) con gruppi, divisione equa delle celle (`otp_input.rs:52-56`): nuovo componente `Otp` con celle da `Shape::inner`, colori da `Palette`, focus ed etichetta da `components/interact`, testi da `Labels`, spazi da `Space`.
2. Lista di completamento con evidenziazione (`highlight_*`, `completion_menu.rs`) per un campo comando/ricerca: riusare `Presence` per l'uscita animata e l'interazione di `interact`.
3. Politica globale del caret (`CursorBlink`) come token in `Motion` (durata da tokens, mai scritta nel componente) e rispetto di `KOSMOS_REDUCED_MOTION`.
4. Maschera di input (`MaskPattern`, es. telefono, data) come builder di `Field`.
5. Testo accessibile per grafema e soglia dell'estratto: da confrontare con `kosmos::inspect`; interessa solo se Kosmos adotterà AccessKit.
6. Editor di codice, LSP, ripiegatura, hint in linea: nessuna delle app lo chiede; non portare.

## Licenza e strada
Copiabile con attribuzione (Apache-2.0): per ogni file portato conservare l'avviso di copyright Longbridge e indicare le modifiche, aggiungere riga in `THIRD-PARTY.md` con licenza e rev 370ff11; testo della licenza in repo; `NOTICE` della fonte assente, quindi nulla da riportare. Strada consigliata: già coperto per `Field`/`TextArea`/`NumberInput`; copia con attribuzione per `otp_input.rs` (635 righe, verificare la dipendenza da `OtpState`) e `mask_pattern.rs` (904 righe, quasi autonomo, porta anche i test); il resto non portare.
