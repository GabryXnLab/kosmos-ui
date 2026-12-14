#!/bin/bash
# tutte le catture della tavola esercizi
cd "$(dirname "$0")"
V="libreria vuoto non-disponibile in-corso vero-falso scelta teoria passi foto-carica foto-ocr foto-trascrizione foto-esito foto-errore vault-esercizio vault-raccolta opzione-a opzione-c"
for v in $V; do ./esercizi_cattura.sh $v scuro 1440 >/dev/null & ./esercizi_cattura.sh $v chiaro 1440 >/dev/null & wait; done
for v in libreria vuoto non-disponibile in-corso vero-falso foto-trascrizione foto-esito foto-errore passi vault-esercizio opzione-a opzione-c; do ./esercizi_cattura.sh $v scuro 760 >/dev/null; done
