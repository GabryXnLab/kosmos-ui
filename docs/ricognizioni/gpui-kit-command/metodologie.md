# Metodologie: gpui-kit-command

Pattern trasversali osservati in gpui-kit rev 370ff117f755, `crates/component/src/command/` (Apache-2.0, `copiabile`).
Righe relative alla radice della fonte; per ognuno, se e dove vale in Kosmos.

| # | pattern | dove nella fonte | in Kosmos |
|---|---|---|---|
| 1 | **Stato interattivo in un'entità, vista come `RenderOnce` che reinstalla il modello a ogni render.** Il modello identico al precedente non azzera righe, misure e scroll (`same_layout` sulle voci, sui gruppi e sulle entrate). | state.rs:233-245; item.rs:150, 249, 276 | Kosmos tiene il modello nella `CommandPalette` aperta una volta: non serve finché la palette non diventa un componente incorporabile. Il confronto «stesso layout» vale per le liste che le app ricostruiscono a ogni render (tabelle, alberi). |
| 2 | **Callback differite fuori dal prestito dello stato** con `window.defer`; l'annullamento è l'unica sincrona, perché il dialogo ospite deve vederlo nella stessa propagazione. | state.rs:346, 548, 636, 722; 697-703 | Kosmos chiama `on_run` dopo `DismissEvent` nello stesso passo (overlays/palette.rs:173-174). Regola utile per ogni componente con callback dell'app che possono riaprire o aggiornare lo stesso componente. |
| 3 | **Notifica solo se qualcosa cambia**: ogni setter esce subito se il valore è uguale. | state.rs:532 (query applicata), 569 (chiave di misura), 627 (selezione), 662-664 (passo) | Coerente con la regola «nessuna allocazione per fotogramma»; da applicare a `step` e al cambio query di RCP-01/02. |
| 4 | **Modello appiattito in righe** (intestazione, voce, separatore) per una sola lista virtuale; i separatori sono «in attesa» e si disegnano solo se dopo arriva qualcosa. | state.rs:83, 414-503, 435-438 | Kosmos appiattisce già i gruppi nel render (palette.rs:185-200). La regola del separatore in attesa vale per menu e liste con separatori filtrabili. |
| 5 | **Selezione come `Option`** con la scelta esplicita «nessuna selezione» che sopravvive al rinnovo del modello. | state.rs:179, 320-350, 505-513 | Base di RCP-gpui-kit-command-01. |
| 6 | **L'hover seleziona senza scorrere; lo scorrimento è un'ancora pendente** consumata al disegno successivo, così una riga tagliata sotto il cursore non innesca il ciclo hover-scorri-hover. | state.rs:181, 622-640, 873 | Base di RCP-gpui-kit-command-06; vale per ogni lista navigabile da tastiera e mouse (Select, Combobox, albero). |
| 7 | **Misure con chiave** (larghezza utile, rem, stile del testo): si rimisura solo se la chiave cambia; durante il disegno si chiede il fotogramma successivo invece di `notify`. | state.rs:561-598, 600-609 | Kosmos usa altezze fisse (`Shape::control_h`): non serve per la palette. Utile come schema per liste ad altezza variabile. |
| 8 | **Percorso rapido ASCII senza allocare**, minuscole Unicode solo quando serve; query minuscola calcolata una volta per ricalcolo. | item.rs:178-191; state.rs:414-420 | Il fuzzy di Kosmos (overlays/fuzzy.rs) è il punto dove misurarlo, prima/dopo, se la palette cresce. |
| 9 | **Lo spazio finale è di uno solo**: il tasto della scorciatoia ha la precedenza sulla spunta. | state.rs:1228-1236 | Regola per RCP-gpui-kit-command-07. |
| 10 | **Ruoli di lista di scelta** (`ListBox` sul contenitore, `ListBoxOption` sulle voci) e nome accessibile dall'etichetta. | state.rs:1209, 1339 | Base di RCP-gpui-kit-command-04; `interact` è l'unico punto dove aggiungerli. |
| 11 | **Doc che spiegano il perché**, non il cosa, sui punti fragili. | state.rs:622-625, 435-436, 689-690, 697-698 | Già regola del proprietario (commenti solo per un perché non ovvio). |
| 12 | **Test come specifica degli invarianti**: 36 test GPUI nello stesso file (da state.rs:1417), uno per invariante (disabilitati, ordine delle callback, scroll, rimisura, destra-a-sinistra), più test puri del modello in item.rs. | state.rs:1417-2826, 3116; item.rs:318-385 | Kosmos ha test puri in fuzzy.rs e un solo test GPUI della palette (tests/palette_ctrl_k.rs): le voci RCP aggiungono un test per invariante. |

## Cosa non prendere

- Colori dal `Theme` di gpui-component e numeri scritti nel componente (state.rs:36, 1024-1073): in Kosmos solo `Palette`,
  `Space`, `Shape`, `Motion` (`style_guard`).
- Testi di default scritti nel componente: in Kosmos solo `Labels`.
