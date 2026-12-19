# Misura — gpui-kit `crates/component` + `crates/base` (rev 370ff117f755)

Caso RC-04, 2026-12-19. Token = campo `usage` dei risultati degli Agent (totale per agente, senza divisione
entrata/uscita/cache): il costo è un tetto, contando tutto come uscita.

| Fase | Chi (modello) | Durata | Token | Esito |
|---|---|---|---|---|
| 0-1 estrai + confronta | script | ~30 s (clone in cache) | 0 | 668 elementi, 321.479 righe Rust, Apache-2.0; esiti dopo la correzione di `base_registro`: in-base 449, in-kosmos 96, mancante 32, solo-kosmos 317 |
| 2 raggruppamento | `famiglie.py` (haiku non ha potuto scrivere il file: agente in sola lettura) | < 1 s | 24.170 (haiku, risultato scartato) | 25 famiglie, 8 schedate |
| 2 schede | 8 ricognitori sonnet (text, input, plot, accordion, popover, table, dock, virtual_list+a11y) | 47-82 s ciascuno, in parallelo | 356.293 | 8 schede da 53 a 103 righe |
| 3 sintesi | subagente opus | 674 s | 176.754 | `PROPOSTE.md` (13 proposte + 3 «già coperto», 9 voci pronte, sezione «Salto 0.11 → 1.0»), `metodologie.md` |

Costo a listino, tutto contato come uscita (haiku 0,5, sonnet 10, opus 20 $/Mtok): **≤ 7,1 $** (0,01 + 3,56 + 3,53).
Stima del README: ~12 $.

## Difetti trovati dal caso (corretti)

- **`confronta.py` non metteva `gpui-base 0.11` fra le basi**: 180 dei 208 «mancanti» di `crates/base` esistevano già
  (DockArea, VirtualList, TextViewMotion, PlotAppear, OtpInput…). Trovato dalla sintesi opus, corretto con test:
  mancante 222 → 32. Le schede e `famiglie.json` sono nate dal confronto vecchio: la sintesi le ha riconciliate, ma
  `famiglie.json` resta quello del primo confronto (è l'input delle schede).
- Un agente `esploratore` non può scrivere file: l'ordine di raggruppamento è ora `famiglie.py`, senza modello.
- `estrai.py`: più percorsi, `tests`/`benches`/`*_tests.rs` e moduli `#[cfg(test)]` saltati (da 1.148 a 668 elementi).
- La «domanda delle app» per parola di modulo è rumorosa (`text`, `link`, `toggle`): non basta a ordinare.
