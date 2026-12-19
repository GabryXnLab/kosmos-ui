# Formato dell'esito di una ricognizione (contratto)

Una ricognizione = una cartella `docs/ricognizioni/<nome>/` (nome: `<fonte>-<parte>`, es. `gpui-kit-command`).

| File | Chi lo scrive | Contenuto |
|---|---|---|
| `FONTE.md` | `estrai.py` | url, rev (sha), data, percorso analizzato, licenza per crate con la classe, righe Rust |
| `catalogo.jsonl` | `estrai.py` | una riga per elemento (schema sotto) |
| `confronto.json`, `confronto.md` | `confronta.py` | per elemento: esito (`in-kosmos`/`in-base`/`mancante`/`solo-kosmos`), simbolo Kosmos o di gpui-kit 0.11 corrispondente, domanda delle app (righe con file) |
| `famiglie.json` | esploratore haiku | `[{famiglia, elementi[], file_riga[], righe, domanda}]`, ordinate per domanda |
| `schede/<famiglia>.md` | ricognitore sonnet | sezioni fisse: Cosa fa · Stati · API pubblica (solo nomi di metodi, per fonti `solo-idea` descritta a parole) · Focus, tastiera, accessibilità · Prestazioni (virtualizzazione, allocazioni per fotogramma) · Test · Metodologia · Come starebbe in Kosmos (token, `interact`, `Labels`, `Space`) · Licenza e strada |
| `metodologie.md` | ricognitore o sintesi | pattern trasversali osservati, con file:riga per fonti `copiabile` |
| `PROPOSTE.md` | sintesi opus | tabella ordinata (proposta, valore, domanda, genericità, costo in righe, strada, licenza, rischio) e in fondo un blocco JSON di voci pronte |
| `MISURA.md` | orchestratore | durata per fase, token per modello (entrata, uscita, cache) dai risultati degli Agent, costo a listino, elementi, proposte, precisione del confronto se controllata |

## `catalogo.jsonl`

```json
{"nome": "Command", "genere": "render_once|render|element|derive|trait|builder|azione",
 "crate": "gpui-component", "file": "crates/component/src/command/command.rs", "riga": 12,
 "righe": 304, "builder": ["placeholder", "on_select"], "trait": ["RenderOnce"],
 "licenza": "Apache-2.0", "classe": "copiabile|solo-idea", "doc": "prima riga della doc"}
```

`file` è relativo alla radice della fonte; nessun percorso assoluto. Per fonti `solo-idea` `builder` resta (sono nomi
dell'API pubblica, fatti), ma le schede non riportano corpi di funzione.

## Voci pronte (fondo di `PROPOSTE.md`)

Stesso schema di `handoff/*/voci.json`: `id` (`RCP-<nome>-NN`), `descrizione` (con strada e licenza), `prova` (test,
catture se UI, `somiglianza.py` se la fonte è `solo-idea`), `esecutore`, `dopo`, `passes: false`.
