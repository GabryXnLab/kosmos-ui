# Brief comune dei mockup athena-vault-agente (VA-03…05)

Handoff Athena: `~/repos/athena/handoff/vault-agente/README.md` (§1 perché, §2 decisioni D67-D74, §3
assistente, §4 modello dei dati, §5 vincoli, §9 domande al proprietario). Contratti per tavola:

| Tavola | File | Contratti |
|---|---|---|
| VA-03 tabella calcolata | `tabella.html` | `FASE-1.md` (grammatica, errori, funzioni, righe derivate) |
| VA-04 esercizi | `esercizi.html` | `FASE-4.md` §1-5, `FASE-5.md` (esercizi dalle fonti), README §9 A e C |
| VA-05 albero | `albero.html` | `FASE-6.md` (verifica, albero, «Spiegamelo», vault temporaneo), `FASE-3.md` + README §3 (assistente), README §9 B |

## Regole (le stesse di `../athena-vault/BRIEF.md`, che va letto per intero)

- Linguaggio v2 approvato: token, guscio e componenti da `../athena-v2/studio-v3.html`, `../athena-v2/banco.html`,
  `../athena-v2/REVISIONE.md`; tavole del vault già approvate come gemelli (`../athena-vault/quaderno.html`,
  `formulario-viste.html`, `atomici.html`, `grafo-locale.html`). Stessi dati d'esempio (Marco Rossi, Analisi 1,
  Fisica 1, Geometria, «Moto parabolico», formulario «Cinematica»).
- Solo effetti che GPUI rende (niente blur, gradienti radiali/conici, animazioni necessarie). Densità da strumento.
- Un HTML autonomo per tavola, `data-theme` su `<html>`, ancore `#chiaro`/`#scuro`, stati raggiungibili da ancora o
  come sezioni separate. Stati da coprire per schermata: **pieno, vuoto, errore, «non disponibile», in corso**.
- Larghezze 1440 e 760 (a 760 cassetti). Catture: chromium headless come in `../athena-vault/BRIEF.md`, in
  `catture/<tavola>-<stato>-<tema>-<larghezza>.png`; almeno chiaro 1440, scuro 1440, scuro 760.
- Numeri e curve veri (calcolati con uno script in `gen/` se servono): i conti li fa il motore (regola 3).
- Piano estetico di Antigravity per tavola in `piano-agy-<tavola>.md`; revisione agy in `REVISIONE-<tavola>.md`
  (giri fino a nessuna ALTA). Dove agy contraddice README o linguaggio v2 vincono questi.
- Testi in italiano corretto con accenti. Nessun logo o marchio reale.
