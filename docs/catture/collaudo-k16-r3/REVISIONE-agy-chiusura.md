# Verifica di Chiusura (`v1.0.0`) — Vetrina Kosmos (`collaudo-k16-r3/dopo`)

Tutti e **3 i punti ALTA** aperti in [REVISIONE-agy.md](docs/catture/collaudo-k16-r3/REVISIONE-agy.md#L49-L73) sono **risolti** e non emergono nuovi punti ALTA nelle 15 catture a `1280×900`. Il gate UI/UX per il tag `v1.0.0` è superato.

---

## §1. Esito dei 3 Punti ALTA

1. **[V1 — Pagina «Viste»: `Field` di ricerca in `MasterDetail` e card di `SettingsForm`]** → **RISOLTO**
   - **Cosa si vede**:
     - In [viste-scuro.png](docs/catture/collaudo-k16-r3/dopo/viste-scuro.png), [viste-chiaro.png](docs/catture/collaudo-k16-r3/dopo/viste-chiaro.png) e [viste-mono.png](docs/catture/collaudo-k16-r3/dopo/viste-mono.png), il campo `"Cerca una materia"` nella colonna sinistra di `MasterDetail` mantiene l'altezza standard di controllo (`36 px` in Athena, `30 px` in Mono) grazie a `.max_h(s.control_h)` in [field.rs](crates/kosmos/src/components/field.rs#L101-L102), lasciando spazio e proporzioni corrette alle tre righe *Analisi 1*, *Fisica 1* e *Geometria*.
     - Nella sezione `SettingsForm` ([viste.rs](crates/kosmos/examples/vetrina/viste.rs#L85-L95)), eliminato l'involucro `Card` esterno ridondante, le card di sezione *Profilo* e *Aspetto* (`#FFFFFF`) poggiano direttamente sullo sfondo pagina (`#E2E6EE` in [viste-chiaro.png](docs/catture/collaudo-k16-r3/dopo/viste-chiaro.png)) con stacco netto e bordo leggibile in tutti e tre i temi.

2. **[C1 — Calendario Settimanale: eventi affiancati e larghezza pagina in `mono`]** → **RISOLTO**
   - **Cosa si vede**:
     - In [calendario-scuro.png](docs/catture/collaudo-k16-r3/dopo/calendario-scuro.png), [calendario-chiaro.png](docs/catture/collaudo-k16-r3/dopo/calendario-chiaro.png) e [calendario-mono.png](docs/catture/collaudo-k16-r3/dopo/calendario-mono.png), l'evento affiancato di Giovedì 12 (09:30–10:30, *Gruppo di studio*) usa ora titolo su 1 riga con ellissi e `pad_x: 3.` ([geom.rs](crates/kosmos/src/modules/calendar/geom.rs#L103-L105), [week.rs](crates/kosmos/crates/kosmos/src/modules/calendar/week.rs#L341)), mostrando `"Grupp…"` / `"Gruppo…"` senza più glifi tagliati a metà sulla seconda riga.
     - Con `content_max_w: px(1440.)` in [mono.rs](crates/kosmos/src/presets/mono.rs#L94), [calendario-mono.png](docs/catture/collaudo-k16-r3/dopo/calendario-mono.png) (così come [dashboard-mono.png](docs/catture/collaudo-k16-r3/dopo/dashboard-mono.png) e [launcher-mono.png](docs/catture/collaudo-k16-r3/dopo/launcher-mono.png)) sfrutta l'intera larghezza della finestra: gli eventi affiancati `"Analisi 1 / 09:00"` e `"Fisica 1 / 10:30"` restano su una riga intera senza spezzarsi in `"Analisi / 1"` o `"Fisica / 1"`.

3. **[B1 — Pagina «Banco» (`Oscillatore armonico smorzato`): taglio inferiore dell'ispettore]** → **RISOLTO**
   - **Cosa si vede**:
     - In [banco-scuro.png](docs/catture/collaudo-k16-r3/dopo/banco-scuro.png), [banco-chiaro.png](docs/catture/collaudo-k16-r3/dopo/banco-chiaro.png) e [banco-mono.png](docs/catture/collaudo-k16-r3/dopo/banco-mono.png), con `.h(px(880.))` in [banco.rs](crates/kosmos/examples/vetrina/banco.rs#L87), la card dell'ispettore mostra per intero i tre gruppi (*Sistema*, *Condizioni*, *Analisi*), inclusa la nota `"Facoltativo: compare nella scheda del grafico."`, il selettore *Integratore* (`Eulero / Verlet / RK4`) e l'interruttore *Tabella dei valori* con la relativa descrizione, chiusi dal bordo inferiore della card allineato alla Console.

---

## §2. Punti ALTA Nuovi

Nessun punto ALTA nuovo rilevato nelle 15 catture ([viste-scuro.png](docs/catture/collaudo-k16-r3/dopo/viste-scuro.png), [viste-chiaro.png](docs/catture/collaudo-k16-r3/dopo/viste-chiaro.png), [viste-mono.png](docs/catture/collaudo-k16-r3/dopo/viste-mono.png), [banco-scuro.png](docs/catture/collaudo-k16-r3/dopo/banco-scuro.png), [banco-chiaro.png](docs/catture/collaudo-k16-r3/dopo/banco-chiaro.png), [banco-mono.png](docs/catture/collaudo-k16-r3/dopo/banco-mono.png), [calendario-scuro.png](docs/catture/collaudo-k16-r3/dopo/calendario-scuro.png), [calendario-chiaro.png](docs/catture/collaudo-k16-r3/dopo/calendario-chiaro.png), [calendario-mono.png](docs/catture/collaudo-k16-r3/dopo/calendario-mono.png), [dashboard-scuro.png](docs/catture/collaudo-k16-r3/dopo/dashboard-scuro.png), [dashboard-chiaro.png](docs/catture/collaudo-k16-r3/dopo/dashboard-chiaro.png), [dashboard-mono.png](docs/catture/collaudo-k16-r3/dopo/dashboard-mono.png), [launcher-scuro.png](docs/catture/collaudo-k16-r3/dopo/launcher-scuro.png), [launcher-chiaro.png](docs/catture/collaudo-k16-r3/dopo/launcher-chiaro.png), [launcher-mono.png](docs/catture/collaudo-k16-r3/dopo/launcher-mono.png)).

*(Nota di rifinitura MEDIA già nota: in [dashboard-scuro.png](docs/catture/collaudo-k16-r3/dopo/dashboard-scuro.png) e [dashboard-chiaro.png](docs/catture/collaudo-k16-r3/dopo/dashboard-chiaro.png) il filo inferiore della finestra a `900 px` cade sul titolo della terza fascia «Padronanza nel tempo» per via del normale scorrimento verticale della pagina).*

---

## I 3 Interventi che Hanno Cambiato di Più e Ciò che Va Preservato

- **I 3 interventi decisivi di questo giro**:
  1. **Vincolo `.max_h(s.control_h)` in [field.rs](crates/kosmos/src/components/field.rs#L102) e rimozione della `Card` esterna su `SettingsForm` in [viste.rs](crates/kosmos/examples/vetrina/viste.rs#L94)**: ha restituito a `MasterDetail` e `SettingsForm` proporzioni e gerarchia di superficie corrette nei 3 temi.
  2. **`content_max_w: px(1440.)` in [mono.rs](crates/kosmos/src/presets/mono.rs#L94) + troncamento a 1 riga per eventi affiancati in [geom.rs](crates/kosmos/src/modules/calendar/geom.rs#L105)**: ha eliminato sia le bande laterali nere in `mono` (visibile in *Calendario*, *Dashboard* e *Launcher*) sia i tagli a metà lettera nelle mezze colonne del calendario.
  3. **Altezza `880 px` su `BancoPage` ([banco.rs](crates/kosmos/examples/vetrina/banco.rs#L87))**: mostra l'ispettore per intero in tutti e tre i temi senza tagli sul gruppo *Analisi*.
- **Da preservare**: la resa tipografica di `mono_number` (`1,4 s`, `0,07`, `8,2 h`, `+1,2`), la pulizia di *Dashboard* e *Launcher* nei tre preset (`scuro`, `chiaro`, `mono`), e la solidità delle superfici in tema chiaro.

ALTA aperti: 0
