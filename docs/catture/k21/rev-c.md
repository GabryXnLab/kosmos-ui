# K-21 lotto C: revisione Antigravity (campi, Kbd, SectionHeader)

Catture: `c-campi-{scuro,chiaro,mono}.png` (pagina `campi` della vetrina, `KOSMOS_FOCUS_FIELD=1` mette il focus sul campo «Disequazione» compilato).
Un solo giro di `agy-ui revisione` (col mockup `banco.html`); il secondo giro si fa dopo il merge.

## Esito
- Anello di focus (bordo `accent` + alone 3 px): regge nei tre temi. ALTA trovata: sul campo invalido e con focus l'alone blu collideva col bordo rosso. Corretto: l'alone prende `err` se `invalid`.
- Forma (`Controls::field_radius`: athena `Xs` = 9 px, mono `Control`, invariato): regge.
- Campo alto: discendenti integri con `Size::Large` dell'Input. Keycap su `raised`: il velo di `fg` si stacca nei due temi.
- ALTA, keycap in chiaro con testo `fg3` (~3,6:1): corretto con testo `fg2` (anche in mono).
- ALTA, `SectionHeader` con chip su più righe: `items_end` portava il titolo in basso. Corretto con `items_start`. I chip vanno a capo uno alla volta (2+2+1 in athena, 3+2 in mono).

## Rimasto
- Il keycap della vetrina è accanto al campo, non dentro (`Field::trailing` esiste già, lo usa ToolGrid).
- Contrasto di `fg2` sul velo del keycap non misurato col test dei preset: solo a occhio.
- Il wrapping dei chip non ha un test automatico (layout GPUI): provato solo da cattura.
