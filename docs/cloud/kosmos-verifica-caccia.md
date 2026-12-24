# kosmos-verifica-caccia

Verifica di ciò che `kosmos-caccia-avversaria` non aveva provato. Base: quel ramo (`03f3673`); «main» qui è `64106a4`.

## (c) Carta a fuoco spostata dall'app in un'altra colonna: difetto, corretto

- In vista nella colonna d'arrivo la carta teneva il fuoco; **fuori vista** passava a una vicina della colonna di partenza (dipendeva dallo scorrimento). Ora lo tiene sempre, senza far scorrere nulla (`board_focus.rs`, `carried`).
- Carta spostata e poi tolta: il gruppo di partenza si riprendeva il fuoco. Ora va alla vicina nella colonna nuova (`interact/group.rs`: vale per ogni `FocusGroup`).
- La correzione, al primo giro, cercava per chiave a ogni fotogramma una carta tolta senza eredi (10 009 carte costruite): corretto nel secondo commit.
- Test: 6 nuovi in `board_tests.rs`. Rossi prima della correzione: 3 di fuoco (uno anche con la sola correzione di `board`) e quello delle carte costruite. Due (nessuno scorrimento; unica carta spostata in vista) sono di guardia.

## (a) Resa: nessuna differenza dovuta al ramo

- `scripts/regressione.sh`, 54 pagine × athena scuro, chiaro, mono × 1280 e 760: le 324 catture di main e ramo sono **identiche al pixel** (ramo al commit `3ab03ea`).
- Contro `docs/baseline`: cambia solo `49-scheletro-master-detail` (6 catture), **già su main**: colonna «Stato» e pulsante «Nuovo», lo scheletro è di `06e4db3` (A-09c) e la baseline non è stata rigenerata. Non toccata (fuori voce).
- Galleria, stesse combinazioni, prima e dopo: 304 identiche, 20 diverse (pagine 0, 20, 23, 40, 53). Ricatturando quelle 5, **main contro main** e ramo contro ramo differiscono nelle stesse pagine e zone: rumore di cattura. Unica senza riscontro esatto: `chiaro-760/53`, 32 px, pagina già instabile negli altri temi.

## (b) Costi, `--release`, main contro ramo (misura temporanea, non committata)

| Scenario | main | ramo |
|---|---|---|
| `Scale::to_px` × 10 000 | 0,011 ms | 0,015 ms |
| `runs`, 10 000 punti, decimati / no | 0,044 / 0,032 ms | 0,047 / 0,039 ms |
| `Plot` 10 000 punti, `TreeView` 10 000 (disegno, clic), `Board` 2 × 10 000 | 0,3–1,5 ms | 0,3–1,4 ms (nel rumore) |
| `MasterDetail` 10 000, disegno, mediana di 12 corse | 881 ms | 899 ms |
| `MasterDetail` 10 000, clic e ridisegno, mediana di 12 | 3,8 s | 3,8 s |

- La nuova scala costa circa 0,4 ns in più a punto: trascurabile. Il controllo per id nei gesti non si vede.
- Misure sulla piattaforma di test di GPUI (senza GPU), VM con rumore fino a 2×. `Board` è stata misurata con la prima versione di `carried`.
- **Limite già su main, non corretto**: `MasterDetail` disegna tutte le righe; a 10 000 voci è inutilizzabile.

## Comandi ed esiti (ramo)

| Comando | esito |
|---|---|
| `cargo test -j 4 --workspace --no-fail-fast` | lib 820 ok, 4 ignorati; `it` 240 ok (base: 815 e 240) |
| dopo l'ultimo test aggiunto: `cargo test -p kosmos --lib board` | 54 ok |
| `cargo clippy --workspace --all-targets --features examples -- -D warnings` (e di nuovo `-p kosmos`) | pulito |
| `scripts/pubblico.sh`, `scripts/catalogo.py --controlla` | puliti |

Ambiente: apt `libxkbcommon-dev`, `libxkbcommon-x11-dev`, `mesa-vulkan-drivers`. Nessun test rosso su main.

## Non verificato

- Il costo nel caso peggiore del controllo per id (dati cambiati fra disegno e gesto: ricerca lineare) e del rilascio di un trascinamento.
- Carta tolta che lascia la colonna vuota: nessuno ne eredita il fuoco; dove vada il Tab successivo non è provato.
- Carta tolta e rimessa altrove in due fotogrammi: il fuoco resta alla vicina, non la segue (non provato).
- Le app (Athena, Riftgate), Wayland, X11 e un IME veri.
