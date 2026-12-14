# F1 — ciò che resta dell'handoff

La fase F1 (fondamenta passive) è chiusa il 2026-11-25 col tag `v2.0.0-alpha.4`; esito in `docs/PIANO.md` §Fasi e §F1.
L'handoff `handoff/f1-fondamenta/` è cancellato: qui stanno i documenti che servono ancora, com'erano alla chiusura.

| File | Cosa contiene | Chi lo legge |
|---|---|---|
| `CONTRATTI.md` | architettura delle quattro fondamenta (spaziatura, colori di stato, interazione, presenza), focus, accessibilità, movimento, regole di regressione | chi scrive o cambia un componente |
| `PIANO-SCALA.md` | scala `Space` a base fissa (decisione B), mappatura dei letterali, `Controls` da 103 a 31 campi, lotti del cricchetto | chi tocca `tokens/` o `tests/style_guard/ratchet.rs` |
| `ADOZIONE.md` | mappa di adozione delle app (AD-01) e collaudo d'adozione (AD-05) | chi fa un bump delle app (`docs/MIGRAZIONE-2.md`) |
| `rev-p17.md` | revisione `agy-ui` di gruppo del collaudo di fase, con l'ALTA 3 lasciata al proprietario | `docs/PIANO.md` §Residui |

I riferimenti interni a `MAPPA.md`, `voci.json`, `README`, `PROSSIMO.md` e `collaudo-p17.md` puntano all'handoff
cancellato: si leggono dalla storia, `git show 70593db:handoff/f1-fondamenta/<file>` (le note delle 47 voci sono in `voci.json`).
Le decisioni prese in corsa e le misure che stavano solo nel README dell'handoff sono in `docs/MISURE.md`
(§P-14, §OPT-3 e OPT-4).
