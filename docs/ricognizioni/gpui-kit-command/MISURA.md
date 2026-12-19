# Misura — gpui-kit `crates/component/src/command/` (rev 370ff117f755)

Caso RC-03, 2026-12-19. Durate dall'orologio; token dal campo `usage` dei risultati degli Agent (totale per agente: la
divisione entrata/uscita/cache **non è disponibile**, quindi il costo è un tetto superiore).

| Fase | Chi (modello) | Durata | Token (totale) | Esito |
|---|---|---|---|---|
| 0-1 estrai + confronta | script, nessun modello | 16 s (clone incluso, storia intera per la rev abbreviata) | 0 | 4 elementi (Command, CommandItem, CommandGroup, CommandState), 4.010 righe Rust, 1 crate usato, Apache-2.0 |
| 2 famiglie | esploratore haiku | 21 s | 17.062 | 2 famiglie (stato-palette, voci-gruppi) |
| 2 schede | 2 ricognitori sonnet in parallelo | 45 s e 78 s | 38.802 + 50.438 | schede di 54 e 69 righe |
| 3 sintesi | subagente opus | 451 s | 94.399 | `PROPOSTE.md` (127 righe), `metodologie.md` |
| orchestratore | sonnet | non misurato | non misurato | |

Costo a listino (haiku 0,50 $/Mtok uscita, sonnet 10, opus 20), tutti i token contati come uscita = **tetto di
~2,8 $** (0,01 + 0,89 + 1,89); il costo vero è sotto, di quanto pesa l'entrata. Stima del README: ~2 $. Stesso ordine
di grandezza. In abbonamento: quota.

Elementi 4, famiglie 2, proposte 10 (7 in voci pronte `RCP-gpui-kit-command-01..07`, 3 rinviate), più 3 righe «già
coperto». Barriera: pulita (fonte copiabile, controlla solo i percorsi assoluti).

## Precisione del confronto

Le righe di `confronto.md` sono 4, non 10 (la parte analizzata ha solo 4 elementi con genere confrontabile): controllate
tutte a mano contro `gpui-component-0.11.0` nel registry di cargo.

| Elemento | Esito dello script | Giusto? |
|---|---|---|
| CommandItem | in-base | sì, `command/item.rs:9` in 0.11 |
| CommandGroup | in-base | sì, `item.rs:179` |
| CommandState | in-base | sì, `state.rs:120` |
| Command | in-kosmos (nome) ~ CommandPalette | **ambiguo**: Kosmos ha `Command` ma è la *voce* della palette, mentre quello di gpui-kit è il widget (= `CommandPalette`); esiste anche in 0.11. L'elenco «~» ha dato il simbolo giusto |

3 su 4 corretti, 1 da leggere con la nota. Difetto emerso: l'abbinamento per nome esatto prevale su quello per
sinonimi anche quando i due simboli sono cose diverse; il confronto non dice che la differenza 0.11 → 1.0 sta nel
*contenuto* (regole di selezione, caricamento), che solo le schede mostrano. La «domanda delle app» è 0 per tutti: le
righe «manca:» non nominano i tipi di gpui-kit; la domanda vera (palette disabilitati, azioni) l'ha trovata la sintesi
leggendo gli handoff, non lo script.

## Correzioni della ricognizione emerse

- `estrai.py` contava harness e azioni dei moduli `#[cfg(test)]` (19 elementi invece di 4): corretto, con test.
- Rev abbreviata: il fetch superficiale non la risolve; ripiega sulla storia intera (97 MB in cache per gpui-kit).
- Limite da correggere in RC-01 se pesa: il confronto non separa «stesso nome, cosa diversa».
