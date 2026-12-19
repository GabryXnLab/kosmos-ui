# Scheda: picker (crate picker di Zed)

Fonte `solo-idea` (GPL-3.0-or-later): comportamento a parole, nessun codice. Cita solo file (crate picker, cartella src).
Confronto con Kosmos: `CommandPalette`, `Command`, `open_palette`, `on_palette_query`, `fuzzy_score`, `filter` (INDICE).

## Cosa fa
Un selettore generico a campo di ricerca e elenco, parametrizzato da un «delegato» che possiede i dati (picker.rs).
Il picker non conosce gli elementi: chiede al delegato quanti sono, quale è selezionato, come disegnarne uno
e cosa fare alla conferma. Serve per file, comandi, rami, simboli, menu a comparsa. Idee portabili:
- **Delegato come contratto unico** con quasi tutto opzionale: obbligatori solo conteggio, indice selezionato,
  testo segnaposto, aggiornamento dei risultati, conferma, chiusura, disegno di una riga (picker.rs).
- **Tre presentazioni**: modale con fondo proprio e chiusura alla perdita del focus (ridimensionabile), popover
  ancorato a un pulsante, incorporato in un contenitore altrui che gestisce lui la chiusura (picker.rs).
- **Testa**: o un campo di testo che filtra, o nessuna testa (solo elenco) con un elemento invisibile che tiene il
  focus e chiude alla perdita (head.rs).
- **Anteprima** opzionale accanto (destra) o sotto ai risultati, nascondibile; con spazio stretto la destra ripiega
  in basso; con anteprima la finestra passa a una misura più grande (picker.rs, render.rs, preview.rs).
- **Piede** con azioni e controlli dell'anteprima, menu delle azioni (footer.rs); **intestazione** opzionale.
- **Selezione multipla**: interruttore, conferma sull'insieme scelto invece che sulla riga (picker.rs).
- **Corrispondenze evidenziate** con percorsi secondari in tono attenuato e segno di «attivo» (highlighted_match_with_paths.rs).
- **Dimensione persistita** come frazioni della finestra, memorizzata a parte dal layout dell'anteprima (persistence.rs, shape.rs).

## Stati
- Con/senza risultati (il delegato può dare un testo per «nessuna corrispondenza»), riga selezionata, riga sotto il
  puntatore (il delegato può far seguire la selezione al passaggio), riga non selezionabile (separatori, intestazioni).
- Aggiornamento in corso: la query cambia, il delegato avvia un calcolo asincrono, l'elenco si ricalcola due volte
  (subito con i dati attuali, poi a calcolo finito) (picker.rs).
- Modalità multi-selezione attiva/non attiva; anteprima nascosta/destra/sotto; menu delle azioni aperto.
- Ridimensionamento in corso con maniglie ai lati e agli angoli (render.rs, render/window_controls.rs).

## API pubblica (a parole)
Costruttori per combinazione di: elenco a righe uniformi o variabili, con o senza campo, con o senza anteprima
(più uno con campo di query personalizzato). Modificatori: larghezza iniziale, altezza massima, barra di scorrimento,
riapribile, incorporato, popover, ridimensionabile, misura di tutte le righe. Metodi: dare focus, selezionare per
indice (con direzione di ripiego), prossimo/precedente/primo/ultimo, ciclare, annullare, leggere/impostare/selezionare
la query, rinfrescare, riallineare il segnaposto, leggere la larghezza dei risultati. Tipi di supporto:
`HighlightedMatch` (testo + posizioni evidenziate + colore, con unione di più parti), `HighlightedMatchWithPaths`,
`PickerPopoverMenu` (picker + pulsante + tooltip + ancora + scarto), `PreviewBackend` (aggiorna, disegna, adatta, svuota).
Azioni: conferma completamento, mostra/nascondi/destra/sotto anteprima, menu azioni, multi-selezione, conferma
dell'input letterale (picker.rs).

## Focus, tastiera, accessibilità
- Il focus resta nel campo; frecce su/giù spostano la selezione dal campo; Invio conferma, Maiusc+Invio (o simile)
  è conferma secondaria; Esc annulla; Tab-completamento e «entra/esci» (figlio/genitore) per elenchi gerarchici.
- Navigazione con **ripiego**: salta le righe non selezionabili in loop circolare; se nessuna è selezionabile,
  non cambia nulla (picker.rs).
- Un clic su riga non selezionabile non conferma. Il clic ferma la propagazione.
- Perdere il focus chiude il picker, **tranne** se un menu del piede o un altro menu del delegato è aperto
  (il menu ruba il focus al campo) (picker.rs).
- **Conferma durante un calcolo**: se i risultati sono vecchi, il delegato ha una finestra di ~16 ms per
  finalizzare; altrimenti la conferma è rimandata a calcolo concluso, così Invio agisce sul risultato giusto.
- Accessibilità: nessuna etichetta/ruolo esplicito visto nel crate; non provato altrove (ui).

## Prestazioni
- Elenco virtualizzato in due modi: righe uniformi (solo l'intervallo visibile) o righe a altezza variabile con
  stato di scorrimento che si azzera al cambio di conteggio (picker.rs).
- Al cambio risultati: o si porta la selezione in vista o si **conserva l'offset** (utile per aggiornamenti in coda).
- Il compito asincrono del delegato e quello del picker sono legati in modo che l'annullamento sia sincrono.
- Anteprima aggiornata solo se visibile e solo se la selezione è cambiata; svuotata a zero risultati.
- Allocazioni per fotogramma: l'elenco chiama il delegato per ogni riga visibile; nessuna misura nel crate.

## Test
Nel file picker.rs: conferma attende l'ultimo calcolo, clic su riga non selezionabile non conferma, tastiera
salta le non selezionabili, anteprima nascosta non si aggiorna, instradamento dei clic in multi-selezione,
Giù-multi avvia la modalità, uscita dalla modalità svuota la selezione. In highlighted_match_with_paths.rs: l'unione
sposta le posizioni evidenziate in **byte**, non in caratteri (test con alfabeto greco). Il banco di prova usa un
delegato finto con elenco di booleani (selezionabile sì/no).

## Metodologia
- **Delegato con default**: contratto largo ma a basso costo; il picker non possiede i dati.
- **Doppio aggiornamento** (sincrono poi asincrono) + «conferma in sospeso» per non agire su dati vecchi.
- Posizioni di evidenziazione in byte UTF-8, con offset sommati nell'unione di più etichette.
- Dimensioni come frazione dello schermo, persistite; stato dell'anteprima persistito a parte.
- Presentazione come enum (modale/popover/incorporato) invece di tre componenti.

## Come starebbe in Kosmos
Kosmos ha `CommandPalette` (elenco raggruppato, frecce, Invio, Esc, `fuzzy_score`) ma legato a `Command`
(id, etichetta, gruppo, icona, scorciatoia, disabilitato, parole chiave). Manca il livello generico sotto:
- **`Picker` con delegato** (trait: conteggio, selezionato, righe, conferma, annulla) in `overlays/`, con la palette
  come primo delegato; stesso `Presence` degli overlay (uscita animata, `presence_guard`).
- Navigazione e focus solo da `components/interact` (ruolo, etichetta, anello); frecce con ripiego sulle righe non
  selezionabili (intestazioni di gruppo già presenti nella palette).
- Segnaposto, «nessun risultato», etichette di multi-selezione in `Labels` (italiano e inglese), niente stringhe nel componente.
- Larghezze/altezze e margini da `Shape` e `Space` (la dimensione 34×24 rem di Zed non si copia; è un valore
  da preset); colori della riga attiva/evidenziata da `Palette`, ombra da `Palette::shadow`, durate da `Motion`.
- `HighlightedMatch`: Kosmos ha già il `filter`/`fuzzy_score`; se non restituisce le posizioni va esteso. Candidato
  alta utilità: etichetta con intervalli evidenziati, in byte con test non-ASCII.
- Anteprima (destra/sotto) come slot opzionale con ripiego sotto la larghezza utile (`container_query`).
- Popover ancorato: già coperto da `Popover`/menu? da verificare in INDICE; qui solo il legame con il picker.
- Da non portare ora: ridimensionamento con persistenza, piede con menu di azioni, modalità multi-selezione.

## Licenza e strada
GPL-3.0-or-later: **clean-room**, nessuna copia. Un agente non legga il sorgente mentre scrive il codice; parta
da questa scheda e dalle sue proprie prove. Dopo, `somiglianza.py` sul risultato. Strada: parzialmente già coperto
(palette), il delegato generico e le posizioni di evidenziazione in byte sono nuovi. Valore alto, costo medio.

Non verificato: comportamento a runtime, accessibilità (assenza di ruoli solo dedotta), contenuto di shape.rs e footer.rs oltre le firme.
