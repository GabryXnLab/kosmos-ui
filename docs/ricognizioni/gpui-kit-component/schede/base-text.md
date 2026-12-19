# Scheda: base/text (testo ricco, markdown/html, caret, host editor)

Fonte: `crates/base/src/text/` (Apache-2.0, copiabile), rev 370ff11. ~41.000 righe con test, ~8.000 di codice non di test
nei file d'ingresso; i file grandi sono `node.rs` 7536, `text_view.rs` 6484, `state.rs` 4339, `inline_flow.rs` 4360,
`inline.rs` 4056, `format/markdown.rs` 4104, `format/html.rs` 1535, `editor_host.rs` 1555, `range_highlight.rs` 1820.
Letti: `mod.rs`, `caret.rs`, `editor_seam.rs`, `stream_fade.rs:1-40`, firme pubbliche di `state.rs`, `text_view.rs`,
`markdown_ext.rs`, `editor_host.rs`, `range_highlight.rs`. Non letti a fondo: `node.rs`, `inline*.rs`, `format/*`.

## Cosa fa
- Rende markdown o html (parser `markdown` per mdast e `html5ever`, `crates/base/Cargo.toml:51-52`) in un albero di blocchi
  (`node.rs`: Paragraph, CodeBlock, TableData...) con righe in linea (`inline.rs`, `inline_flow.rs`, `inline_object.rs`:
  testo, immagini e nodi custom nello stesso flusso, un atomo = un U+FFFC, `editor_host.rs:465-500`).
- `TextView` (`text_view.rs:291`) è l'elemento di sola lettura; `TextViewState` (`state.rs:114`) tiene sorgente, albero
  parsato, selezione, scroll. Il parsing gira in background con un canale (`state.rs:228-250`); piccole sostituzioni
  si parsano subito, grandi aspettano l'executor (test `state.rs:2160`, `:2172`); `is_parsing` (`state.rs:919`).
- Streaming: `push_str` (`state.rs:441`) aggiunge testo; `TextViewMotion` (`stream_fade.rs:24-40`) fa comparire i caratteri
  nuovi in dissolvenza, a blocco o parola per parola (CJK: carattere), con scaglionamento compresso per aggiornamenti lunghi.
  Confronta il testo reso, non il sorgente (così `**bo` -> grassetto non lampeggia). Durate di default zero.
- Selezione e copia: `SelectionFormat` Plain / Source / Mixed (`state.rs:78-90`): copia come testo reso o come markdown
  ricostruito dai nodi; select-all restituisce il sorgente verbatim.
- Evidenziazioni di intervalli sul sorgente (`range_highlight.rs`: `RangeHighlight`, `RenderedText::range_for_source`),
  `reveal_range` (scroll fino a un intervallo), hit test sorgente <-> punto (`state.rs:863`, `:890`, `hit_test.rs`).
- Host dell'editor (`editor_host.rs`): rende i blocchi di un documento *esterno* con lo stesso renderer e restituisce la
  geometria delle foglie (`collect_leaf_geometry`, `:280`; `LeafGeometry`: posizione di un indice, indice di un punto,
  `caret_for_position`, `atom_at`, `:565-736`). È il ponte per costruire un editor WYSIWYG senza duplicare il layout.
- Caret (`caret.rs`): trait `PaintedLines` e indice più vicino a un punto, con correzione per l'ultimo glifo della riga
  (GPUI arrotonda a fine riga qualunque metà del glifo si tocchi, `caret.rs:44-52`); affinità Upstream/Downstream ai
  soft wrap (`editor_host.rs:465-490`).
- Estensioni markdown: frontmatter, mdx, html grezzo, parser di blocchi custom, renderer o "superficie" di blocco per nome,
  plugin (`markdown_ext.rs:257-393`, `MarkdownNode` con etichetta di accessibilità `:161-165`).

## Stati
Sola lettura vs selezionabile (`selectable`), `hit_testable`, `scrollable`, clamp a `max_lines` (`is_clamped`,
`state.rs:392`), in parsing, in streaming con fade, link in hover, task list spuntabile (`TaskToggleEvent`,
`text_view.rs:195-223`), blocco di codice con azioni, tabella con azioni.

## API pubblica (solo builder e metodi)
`markdown(src)`, `html(src)`, `TextView::{markdown, html, style, selectable, selection_format, on_selection_change,
scrollable, max_lines, code_block_actions, code_block_highlighter, table_actions, on_link_click, link, link_tooltip,
on_link_hover, on_task_toggle, on_reveal, markdown_extensions, motion, plugin, image_source, inline_code_style,
list_style, blockquote_style}` (`text_view.rs:377-778`); `TextViewState::{markdown, html, set_text, push_str, motion,
selected_text, selected_source_range, set_range_highlights, reveal_range, source_offset_for_point,
bounds_for_source_offset, select_all, clear_selection}`; `TextViewDefaults::{new, with_style,
with_code_block_highlighter, install}` (default globale, `text_view.rs:33-101`); `RenderContext::{new, with_*}`,
`FlowPosition`, `parse_markdown`, `collect_leaf_geometry` (host).

## Focus, tastiera, accessibilità
- Tasti solo copia e seleziona tutto, in un contesto d'azione (`state.rs:55-61`: cmd/ctrl-c, cmd/ctrl-a). Nessuna
  navigazione da tastiera dei link o del caret nella vista di sola lettura; il caret appartiene all'editor che usa l'host.
- Accessibilità: ruolo Document (`text_view.rs:901`), testo per l'albero costruito solo quando serve
  (`state.rs:744`, `text_view.rs:799`), test che il testo a11y segue il testo reso (`state.rs:2790`).

## Prestazioni
- Blocchi in una `ListState` misurata per intero (`state.rs:272`): non virtualizza davvero, remisura al cambio di larghezza
  (`state.rs:1432`). Parsing in background, fade a tick (`STREAM_FADE_TICK`, `state.rs:1441`).
- Il canale dell'editor costa una lettura thread-local per elemento di testo fuori dallo scope (`editor_seam.rs:3-9`):
  scelta da imitare per non pesare sul percorso di sola lettura.

## Test
~450 test unitari nei file (state 104, text_view 100, node 69, inline 36, inline_flow 33, range_highlight 21,
editor_host 19); `block_surface_tests.rs`, `inline_virtual_tests.rs`; `editor_seam.rs:70-85` verifica il ripristino dopo panic.

## Metodologia
Separazione sorgente / albero / layout; geometria come valore immutabile per frame ("snapshot", `editor_host.rs:495-505`);
sink frame-locale per non far dipendere il renderer dall'editor; estensioni per nome con revisione del parser.

## Come starebbe in Kosmos
Kosmos ha già `Markdown::new` (INDICE.md:126) e `markdown_style` (solo markdown, senza html, selezione, streaming,
host). Mancano: streaming con fade (`TextViewMotion`), selezione come sorgente, highlight/reveal per intervalli sorgente,
blocchi custom per nome, host di geometria per editor.
- Stile: `TextViewStyle` ha 8 colori e spaziature proprie; in Kosmos va derivato da `Palette` (fg, fg3, accent per link,
  `bg`/`surface` per il codice, bordo) e `Shape`; paragrafi e liste da `Space`; fade da `Motion` (mai durate scritte,
  default zero della fonte = movimento ridotto, K-05).
- Tasti, focus e ruolo Document passano da `components/interact`; testi ("Copia", "Seleziona tutto", etichetta del
  blocco codice) da `Labels`.
- Ordine consigliato: (1) `TextViewMotion` + `push_str` come streaming per `Markdown` (valore alto per chat/AI);
  (2) `RangeHighlight`/`reveal_range` (ricerca nel documento); (3) `SelectionFormat`; (4) host/caret solo se serve un
  editor WYSIWYG (non c'è domanda oggi: voce a parte, `caret.rs` ~150 righe è autonomo).
- Non portare in blocco: `node.rs`/`inline*.rs` dipendono da tipi di `gpui-base` (style, motion, input).

## Licenza e strada
Apache-2.0, copiabile con attribuzione: copyright degli autori di gpui-kit, testo licenza, eventuale `NOTICE` (non
verificato se esiste nella radice), riga in `THIRD-PARTY.md`, intestazione dei file portati con origine e rev.
Strada: copia con adattamento per `stream_fade.rs` (665), `caret.rs` (150), `editor_seam.rs` (86), `range_highlight.rs`
(1820, dopo aver tolto i colori); `TextViewStyle` si riscrive sui token. Il resto: già coperto in parte da `Markdown`.
Rischio: la copia crea dipendenza da `crate::motion` e dai tipi di stile di gpui-base, da sostituire con `Motion`.
