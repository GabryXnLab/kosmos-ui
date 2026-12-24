# kosmos-caccia-avversaria

Caccia ai difetti di comportamento nei rami cloud entrati in main il 2026-12-22. Base: `64106a4`. Un commit per componente.

## Difetti corretti (test rosso prima, verde dopo)

| Dove | Difetto provato |
|---|---|
| `FocusGroup` (`Board`, `ReorderList`, `MasterDetail`) | tolta dall'app la riga a fuoco, nessuno aveva più il fuoco e la tastiera restava muta; ora passa al vicino |
| `Board` | carte aggiunte sopra quella a fuoco: fuoco perso, o colonna che scorre da sola |
| `TreeView`, `MasterDetail` | un gesto fra i dati nuovi e il ridisegno agiva sulla voce sbagliata; un bersaglio nascosto durante il trascinamento (`set_filter`, `set_collapsed`) riceveva lo spostamento |
| `DatePicker` | **Invio sul campo non apriva il mese** e il fuoco si perdeva; riaperto durante l'uscita, il mese non rispondeva alla tastiera |
| `Combobox` | scelta dell'app durante una ricerca: selezionata un'altra voce (indice nell'elenco filtrato) |
| `ControlledSlider` | da NaN non si usciva più |
| `CommandPalette` | un doppio clic eseguiva il comando due volte |
| `MathFieldState` | con un tasto morto in attesa, Backspace o un tasto a schermo facevano togliere nodi in più |
| `Plot` | panico (lyon) con intervallo nullo o punti non finiti; un trascinamento iniziato altrove spostava la vista e spegneva l'adattamento; cursore dati vecchio dopo `set_ranges` |
| linee, aree, bande, `Sparkline` | panico con dati di ampiezza oltre `f64::MAX`; ora provati anche domini `y_domain` minuscoli, nulli e NaN |

## Ipotesi provate false (il test resta di guardia, salvo dove detto)

- `Plot` si ridisegna con dati nuovi e puntatore fermo, se l'app fa `notify`.
- Slider con intervallo nullo o rovesciato: nessun valore fuori intervallo, nessun panico.
- Campo matematico: un clic subito dopo `set_text` non va in panico.
- Barre, radar, `SparkBars` e `SparkStrip` con dati vuoti, un punto, NaN, infinito, enormi: nessun panico.
- Tastiera durante un trascinamento, poi rilascio a mouse fermo: GPUI ignora il rilascio dopo un tasto (`is_hovered`), quindi
  la selezione estesa con Maiusc non porta una cartella dentro se stessa. Solo lettura del sorgente, nessun test.

## Limiti, non corretti

- **Righe di `TreeView` larghe quanto il testo**: a destra dell'etichetta clic e menu non arrivano (misurato: a x=60 sì, a
  x=100 e 150 no, elenco largo 288 px; si vede in `docs/baseline/*/21-albero.png`). Dovrebbe bastare `w_full()` sulla riga (non provato), ma cambia la resa: decide il proprietario.
- Slider rovesciato (10, 0): resta fermo su 10. L'intervallo va dato in ordine.
- `ReorderList` con due chiavi uguali: trascinare la seconda gemella non dà eventi. Le chiavi devono essere uniche; il
  tentativo di correzione non cambiava l'esito ed è stato tolto.
- Id doppi in `TreeView` e `MasterDetail`: gli eventi portano solo l'id, le due voci non si distinguono.

## Comandi ed esiti

| Comando | main | ramo |
|---|---|---|
| `cargo test -j 4 --no-fail-fast`, lib | 804 ok, 4 ignorati | 815 ok, 4 ignorati |
| idem, `it` | 230 ok | 240 ok |
| `cargo clippy --workspace --all-targets --features examples -- -D warnings` | non eseguito | pulito |
| `scripts/pubblico.sh`, `scripts/catalogo.py --controlla` | non eseguiti | puliti |

- Prova del rosso: test nuovi con il sorgente di main, 15 falliti. I due di `plot/state.rs` e quello dei grafici sono stati visti rossi a parte.
- Resa: 7 pagine di `galleria` (Campi, Inserimento, Albero, Layout animato, Grafici, Moduli, Dashboard), tema athena scuro, 1280 px: identiche al byte prima e dopo.
- Ambiente: installati con apt `libxkbcommon-dev`, `libxkbcommon-x11-dev`, `mesa-vulkan-drivers`. Nessun rosso già in main.

## Non verificato

- Tema chiaro, `mono`, 760 px e `scripts/regressione.sh`; le app (Athena, Riftgate); Wayland, X11 e un IME veri.
- Costo del controllo per id nei gesti e della nuova scala dei grafici: non misurato.
- Se l'app sposta in un'altra colonna la carta a fuoco (senza Alt+frecce), non è provato chi riceve il fuoco.
