# Note per le app: rilascio `v2.0.0-alpha.18` (K-RG-01, 02, 03a, 03b, 03c)

- **Athena e Riftgate**: `tag = "v2.0.0-alpha.18"`, `cargo update -p kosmos`. `Ink::color` restituisce `Option<Hsla>` (con `Ink::Inherit`); `Text::inherit`, `MasterDetail` rifinito, `Chart`/`Sparkline` con buchi, `Timeline::hour_lanes`, `Stages`, `PipelineFlow`, `LinkDiagram`, `LinkRate`. Dettagli: `docs/CATALOGO.md`.

# Note per le app: rilascio `v2.0.0-alpha.17` (RQ-18, RQ-19, A-09b)

- **Riftgate (MIG-03)**: `tag = "v2.0.0-alpha.17"`, solo `cargo update -p kosmos`. `MasterDetail::columns`, `ListCell`, `row_actions`, `ratio`/`min`/`on_ratio_change` (RQ-18); `Card::radius`, `Elevation::Flat`, `Text::micro`/`nano` (RQ-19). Scheletro pagina-dashboard e alias `TextVariant::Eyebrow` (A-09b). Nessuna rottura di firma. Dettagli: `docs/CATALOGO.md`.

# Note per le app: rilascio `v2.0.0-alpha.14` (RQ-12, campo segreto con «mostra»)

- **Riftgate (HL-20, `desktop-native/src/app/gate_password.rs`)**: `Field::new(&stato).revealable()` su un `InputState` già
  mascherato: occhio di Kosmos raggiungibile con Tab, testi `Labels::field.reveal`/`conceal`, torna mascherato quando il fuoco
  esce da campo e occhio o il campo si svuota. Contiene anche alpha.13 (sotto): un solo bump `tag = "v2.0.0-alpha.14"`.

# Note per le app: rilascio `v2.0.0-alpha.13` (RQ-10, MasterDetail ad albero)

- **Riftgate (MIG-03)**: `tag = "v2.0.0-alpha.13"`, solo `cargo update -p kosmos`; `gpui-kit` resta `=0.11.0`. Cartelle
  (`ListItem::folder` + `.parent`), `.reorder()` con `MasterDetailMove { ids, into, before }` (l'app aggiorna il modello, o
  `MasterDetailMove::apply`, e chiama `set_items`), `.collapsed`/`set_collapsed`/`MasterDetailToggle`, `MasterRowState { depth,
  open, count }` per colori e icone di cartella disegnati in `.row(..)`. Dettagli: `docs/CATALOGO.md` riga RQ-10, esempio
  `master_detail_folders()`. Rottura possibile: `ListItem` e `MasterRowState` hanno campi pubblici nuovi (chi li costruisce con
  un letterale di struct aggiunge `..` o passa ai costruttori).
- **Athena**: nessun cambio richiesto; il bump va col rilascio di gruppo.

# Note per le app: rilascio `v2.0.0-alpha.11` (RQ-01..RQ-08)

Tag annotato sul commit di rilascio (non pushato: lo fa il motore a fine sessione). Rotture di API in `docs/MIGRAZIONE-2.md` §alpha.11;
versioni in `CHANGELOG.md`. Tutte le richieste restano `stato: risposta`: passano a `fatta` quando l'app ha usato la voce.

## Come fare il bump

1. Nel `Cargo.toml` dell'app: `tag = "v2.0.0-alpha.11"` (oggi Athena è su `v2.0.0-alpha.10`). `gpui-kit` resta `=0.11.0`.
2. `cargo update -p kosmos` e solo quello (niente `cargo update` intero: sposterebbe gpui).
3. Riftgate con `CARGO_TARGET_DIR` proprio nel comando (target condivisa con altre app = lock che ferma le voci).
4. Compilare e correggere le rotture della tabella in MIGRAZIONE-2 (letterali `TypeScale {..}`, `ListItem {..}`, `SettingRow {..}`,
   `NetNode {..}`, `NetEdge {..}` scritti per intero; `match` esaustivi su `TypeRole`, `SettingControl`, `SettingValue`, `NetMode`).
5. `kosmos::guard::Guard` sulle viste toccate; `scripts/regressione.sh --app …` di Kosmos per le catture prima/dopo.

## Athena

- **RQ-05** `SettingsForm`: `SettingControl::Number(NumberSpec)`, `List`, `Task` (azione lunga con `TaskState`), `Custom`; `SettingRow` con
  `controlled`, `meta`, `below`; in più `SettingsSchema` (impostazioni da schema, cronologia, rischio, gesto) se serve generare la pagina.
- **RQ-06/RQ-07** `DiffView` + `DiffHunk::new(id, old_start, removed, added)`: diff unificato di sola vista, scelta per blocco (accetta/rifiuta).
- **RQ-08** `NetGraph::wheel(NetWheel::CtrlZoom)` per l'albero delle conoscenze: senza Ctrl la rotella scorre la pagina. Il default resta `Zoom`
  (le altre quattro viste di Athena non cambiano). Per l'albero esistono anche `NetMode::Tiers`, frontiera, minimappa, distintivi.

## Riftgate

- **RQ-01** `Text::detail` (12 px; 11,5 in mono) e `Text::body_compact` (13,5; 12,5 in mono) al posto dei px scritti a mano.
- **RQ-02** `MasterDetail` con righe dell'app, selezione multipla, menu contestuale, barra di gruppo, compatto; `ListItem.group`; `MasterDetail::over`
  se l'elenco poggia su un livello diverso dal fondo.
- **RQ-03** `catene.py --riscrivi`: non tocca più funzioni che ritornano `Div`/`Stateful<Div>`/`Option<Div>`, né `match` con rami misti; `Scroll::new()` sempre con id.
- **RQ-04** `NetMode::Fixed` (coordinate dall'app), `NetEdge.flow` (impulsi animati, fermi con movimento ridotto), `NetNode.badge`/`NetBadge`;
  `Board::accepts` (drop e mossa da tastiera solo dove l'app ha un'azione); `SettingsSchema` per le impostazioni generate da schema.

## Punti agy-ui MEDIA/BASSA non corretti (da `revisione.md`, 2026-12-05; gli ALTA sono già corretti)

- MEDIA `NumberInput`: unità `%` staccata dal valore e incollata al `+`. `SettingsForm`: `mx_auto` non allineato ai titoli di pagina.
- MEDIA `SettingsSchema`: troppe pillole, `Cronologia (n)` simile a un badge, doppia richiesta durante `pending`.
- MEDIA `DiffView`: blocchi scelti/esclusi poco distinti, gronda stretta oltre 1000 righe, numeri duplicati con `old_start == 1`.
- MEDIA `Board::accepts`: nessun segnale sulle colonne rifiutate, tastiera muta al rifiuto, `Ghost` senza troncamento.
- MEDIA `MasterDetail`: 4 attriti di allineamento e stato (risolti in 6f8b81c; la revisione originale non li elenca, individuati dalla vetrina: figli senza chevron rientrati rispetto al titolo della cartella, `select` che nasconde l'elenco in compatto, «Elenco» rientrato, conteggi e Pill non tabulari). `Caption`/`BodyCompact`: nomi incrociati con `TextVariant`, ordine non decrescente in vetrina.
- MEDIA `PageHeader::back`: bersaglio di 18 px attaccato all'occhiello. `ListRow::date_tile`: giorno e mese stretti nel riquadro 44×44.
- BASSA `Pill` cliccabile 22 px in mono (sotto `min_target`); `Stepper` scuro con passi futuri tenui; `MasterDetail` in `Card` con doppio padding (risolto in 6f8b81c: l'elenco non aggiunge più il margine laterale);
  `Card cliccabile` e metadati di Tipografia.
- Da decidere (proprietario): `RadialBar` con etichetta sotto la soglia `centre_small_fits` (Novità 1.1.4 (a)), deriva precedente a RQ-01.

## RQ-15: punti MEDIA e BASSA della revisione agy-ui di gruppo (2026-12-10, `rev-rq15.md`)

Non corretti nella voce (si correggono solo gli ALTA); da valutare in una voce futura di MasterDetail o Field.
- (9, MEDIA, risolto in 6f8b81c) MasterDetail ad albero: i figli senza icona iniziano ~34 px a sinistra del titolo della cartella; colonna del chevron riservata o guide verticali come in TreeView.
- (10, MEDIA) Field::revealable: puntini del mascheramento bassi sulla linea di base; icona occhio a `s.icon` dentro un pulsante da 22-24 px, proposta `icon_sm`.
- (11, MEDIA, risolto in 6f8b81c: `select` non apre il dettaglio, nuovo `open_detail`) MasterDetail a 760 px: `select()` programmatico apre il dettaglio in compatto e nasconde l'elenco; «< Elenco» rientrato rispetto al contenuto.
- (13, BASSA, risolto in 6f8b81c) ricerca dell'albero senza `clearable`, titoli senza `truncate`, conteggi e Pill senza cifre tabulari.
- (14, BASSA) `div().flex_1()` attorno all'Input di Field senza `min_w_0`.
