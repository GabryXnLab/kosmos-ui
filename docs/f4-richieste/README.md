# f4-richieste — ciò che resta dell'handoff

L'handoff `handoff/f4-richieste/` (tutte le richieste aperte delle app a Kosmos, RQ-01..RQ-17, aperto il 2026-12-05 su
decisione del proprietario) è chiuso il 2026-12-13 col tag `v2.0.0-alpha.15`; esito in `docs/PIANO.md` §Fasi. L'handoff è
cancellato: qui stanno i documenti che servono ancora, com'erano alla chiusura. Le note delle 17 voci si leggono dalla
storia: `git show 9b0b4e3:handoff/f4-richieste/voci.json`.

| File | Cosa contiene | Chi lo legge |
|---|---|---|
| `NOTE-APP.md` | note per le app sui rilasci alpha.11, alpha.13 e alpha.14 (come fare il bump, API per richiesta) e i punti MEDIA e BASSA delle revisioni `agy-ui` non corretti | chi fa un bump (`docs/MIGRAZIONE-2.md`), chi tocca `MasterDetail`, `Field`, `SettingsForm`, `DiffView`, `Board`, `NumberInput` |
| `rev-rq15.md` | revisione `agy-ui` di gruppo di RQ-10 e RQ-12 (MasterDetail ad albero, `Field::revealable`): 8 ALTA corrette, 4 MEDIA e 2 BASSA aperte | la voce A-19 di `handoff/f3-agenti` |

## Decisioni prese in corsa (2026-12-10)

- **Punto 8.1 della revisione di RQ-15** (una fermata Tab per riga di `MasterDetail` invece di `FocusGroup` + `roving`):
  non era un difetto di RQ-10. Le righe erano `Control::new` senza `roving` già alla base
  (`git show c87ccfa^:crates/kosmos/src/modules/master_detail_list.rs:121`). Cambiare il modello di focus di MasterDetail
  (cursore e selezione sul focus reale) è una voce a sé: A-18 di `handoff/f3-agenti`.
- **Test di tempo `testo::il_titolo_bilanciato_ha_righe_quasi_pari`**: rosso dentro la suite con load 17-22 due volte su
  due, verde da solo tre volte su tre (0,06-0,11 s). È sensibile al carico della macchina condivisa, non al codice: voce
  C-04 di `handoff/f3-agenti`.
- **Skill `antigravity` riparata alla fonte** (RQ-14, `~/repos/agent-skills` 8328866 e a4881d2): con `AGY_HARNESS=0`
  l'hook stampava `{}` e `agy` 1.5.27+ nega il tool su `{}` (era la causa del «rifiuta ogni lettura»); i modelli di
  default della revisione e del mockup non esistevano più. Le revisioni saltate di RQ-10 e RQ-12 sono state recuperate in
  RQ-15.

## Stato delle richieste alla chiusura

Dodici file in `richieste/`, tutti `stato: risposta`, nessuno `aperta`. Una richiesta passa a `fatta` quando l'app ha
usato la voce: lo scrive chi legge l'esito dell'app (AD-11b, AD-12b di `handoff/f3-agenti`).
