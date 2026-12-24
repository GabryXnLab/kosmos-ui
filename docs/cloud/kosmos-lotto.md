# cloud/kosmos-lotto

Lotto dei rami cloud finiti, su `64106a4` (main non si è mosso durante il lavoro). Merge senza conflitti.

## Rami

| Ramo | Esito |
|---|---|
| `cloud/kosmos-caccia-avversaria` | **unito**, con due correzioni (sotto) |
| `cloud/kosmos-verifica-caccia` | **unito** (contiene il precedente) |
| `cloud/kosmos-windows` | **unito**, compreso il commit `33a4517` di `windows-handoff` |

Nessuno era già in main, nessuno escluso.

## Difetti trovati nel lotto (test rosso, poi correzione)

- `plot/chart/geom.rs`: con la nuova scala anche un valore NaN diventava un punto a metà asse, quindi un
  `reference(NaN, …)` si disegnava come un valore. Ora con un dominio valido resta NaN.
- `components/combobox.rs`: se l'app aggiornava le voci mentre si scriveva, la ricerca si svuotava (con «b» scritta
  e poi «i», Invio sceglieva Ivo invece di Bice). La scelta per valore ora si usa solo quando cambia la scelta.

## Comandi ed esiti (x86_64)

| Comando | main | lotto |
|---|---|---|
| `cargo test -j 4`, libreria | 804 ok, 4 ignorati | 822 ok, 4 ignorati |
| `cargo test -j 4`, `it` | 230 ok | 241 ok |
| `cargo clippy --workspace --all-targets --features examples -- -D warnings` | non eseguito | pulito |
| lo stesso con `--target x86_64-pc-windows-gnu` | non eseguito | pulito |
| `scripts/pubblico.sh`, `scripts/catalogo.py --controlla` | non eseguiti | puliti |

- `scripts/regressione.sh` (324 catture, prima della correzione del combobox): cambiano solo le 6 di
  `49-scheletro-master-detail`. `kosmos-verifica-caccia` la dà già diversa su main; main qui non è stato ricatturato.
- Nessun test tolto o ignorato; nei test esistenti cambia solo il nome dell'interprete Python (`python` su Windows).

## Non verificato

- aarch64: è il compito dell'integratore. `scripts/agent/verify.sh` e `tachys` non sono stati eseguiti.
- Windows: solo clippy sul lotto. Le prove sotto wine di `kosmos-windows.md` sono precedenti al codice della caccia.
- Le app (Athena, Riftgate), Wayland, X11 e un IME veri; le affermazioni di costo e di resa dei due rami di caccia
  oltre a quanto sopra.

## Rischi per chi porta in main

- **Comportamento nuovo in ogni `FocusGroup`**: tolto il controllo a fuoco, il fuoco passa al vicino.
- `PlotState::set_ranges` e `fit` tolgono il cursore dati finché il puntatore non si muove (`set_series` lo faceva già):
  in un grafico a scorrimento che chiama `set_ranges` di continuo il cursore sparisce a puntatore fermo.
- `handoff/windows/` entra col ramo Windows: è un commit del proprietario, escluso dallo specchio pubblico
  (`handoff/`), ma nomina macchine interne. Non l'ho tolto: a un merge successivo di `windows-handoff` git lo
  considererebbe già unito e i file si perderebbero.
- `.gitattributes` impone LF a tutto il repo; nessun file tracciato ha CRLF.
- Limiti noti e non corretti restano quelli dei due documenti di caccia (righe di `TreeView` larghe quanto il testo,
  `MasterDetail` non virtualizzato).
