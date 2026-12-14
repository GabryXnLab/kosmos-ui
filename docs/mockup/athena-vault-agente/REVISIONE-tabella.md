# Revisione agy di tabella.html (VA-03)

Modello `gemini-3.8-flash-high` (revisione, default del wrapper), conversazione `578dc721…`, 2 giri; piano con
`gemini-4-argon-high` (`piano-agy-tabella.md`). Catture in `catture/tabella-*` (19), rigenerabili con
`gen/tabella_build.py` + `gen/tabella_cattura.sh`. Esito: **C** corretto, **N** non accolto (motivo).

## Giro 1 (10 catture): 5 ALTA, 5 MEDIA, 4 BASSA
| Punto | Gravità | Esito |
|---|---|---|
| 760: ispettore nascosto senza modo di aprirlo | ALTA | C: in barra formula precedenti → dipendenti e pulsante «Ispettore» |
| C10 con «=» e «attende B10» | ALTA | N: C10 è `=se(B10, "gittata coerente", "rivedi")`, formula che dà testo; in errore attende davvero B10 |
| Nessun segno di verifica nelle celle calcolate | ALTA | C: spunta `--ok` in ogni cella calcolata (la barra formula dice esatta/numerica) |
| 760: righe derivate di tabula con colonna vuota | ALTA | C: due colonne a metà |
| In corso: conteggi incoerenti, scheletri al posto dei valori | ALTA | C: «9 dipendenti di B1: 7 ricalcolate, tabula e 1 lettura in corso»; valori precedenti attenuati (.42) |
| `R := =B4*T` ridondante | MEDIA | N: è la grammatica `nome := =expr` (FASE-1 §1) |
| Formulario: colonna A vuota nelle righe derivate | MEDIA | N: le righe derivate partono da B (vedi dubbio sotto) |
| Errori senza azioni nella cella | MEDIA | N: azioni nella striscia di spiegazione e nell'ispettore, una per errore selezionato |
| «45 °», «Intestazione» ×3 | BASSA | C |

## Giro 2 (8 catture): 1 ALTA, 3 MEDIA
| Punto | Gravità | Esito |
|---|---|---|
| 760: pulsante «Ispettore» non funzionante | ALTA | C: apre l'ispettore a fisarmonica sopra la barra formula (`#pieno,ispettore`, cattura `tabella-ispettore-scuro-760.png`); a 1440 si chiude con la × |
| 1440: ispettore non richiudibile | MEDIA | C (stesso intervento) |
| Non disponibile senza «—» | MEDIA | N: icona + «non disponibile» bastano e non sembrano un valore |
| Formulario a 760 senza micro-etichette | MEDIA | aperto, per il porting |

ALTA residue: nessuna dopo il giro 2 (correzione dell'ultima ALTA verificata sulla cattura, non rivista da agy).
