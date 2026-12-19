# Misura — Zed `crates/ui` + `crates/picker` (rev cb38974d3f5c)

Caso zed-ui, 2026-12-19. Fonte GPL-3.0-or-later, `solo-idea`, clean-room. Token = campo `usage` dei risultati degli
Agent (totale per agente, senza divisione entrata/uscita/cache): il costo è un tetto, contando tutto come uscita.

| Fase | Chi (modello) | Durata | Token | Esito |
|---|---|---|---|---|
| 0-1 estrai + confronta | script | clone non misurato; estrai → confronta ~2 s (orari dei file) | 0 | 136 elementi, 35.926 righe Rust; in-base 12, in-kosmos 17, mancante 99, solo-kosmos 358 |
| 2 raggruppamento | `famiglie.py` (senza modello) | < 5 s (orari dei file) | 0 | 10 famiglie, 4 schede (picker, pulsanti, menu-avvisi, indicatori-dati) |
| 2 schede | 4 ricognitori sonnet in parallelo | picker 47 s, pulsanti 58 s, menu-avvisi 65 s, indicatori 64 s (65 s a muro) | 44k + 51k + 57k + 58k = 210k (sonnet) | 4 schede da 64 a 118 righe |
| 3 sintesi | subagente (modello dell'orchestratore) | non misurato (lo annota l'orchestratore dal risultato dell'Agent) | non misurato | `PROPOSTE.md` (16 proposte + 9 «già coperto», 7 voci pronte), `metodologie.md` (10 pattern) |

Costo a listino, tutto contato come uscita (sonnet 10 $/Mtok, stessa convenzione di RC-04): fase 2 **≤ 2,1 $**; fase 3
non misurato; totale non misurato.

## Osservazioni del caso

- Confronto: un falso positivo per nome (`Side`: lato dell'etichetta del radar in Kosmos, lato di ridimensionamento nella
  fonte); la domanda delle app per elemento è «—» quasi ovunque, la sintesi l'ha misurata con `rg` nei repo delle app.
- Barriera: vieta `~/` nei documenti, quindi la prova delle voci non può scrivere il percorso della cache della fonte per
  `somiglianza.py`; le voci usano `<cache>/kosmos-ricognizione/zed-ui@HEAD` e `PROPOSTE.md` spiega `<cache>`.
- Precisione del confronto: non controllata elemento per elemento.
