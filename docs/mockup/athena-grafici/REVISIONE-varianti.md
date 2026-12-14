# Revisione della tavola varianti (G-01, `varianti.html`)

Revisione con `antigravity` (gemini-3.8-flash-high), sezione «Tavola varianti» di `REVISIONE-agy-grezza.md`. Generatore: `gen/varianti/` (percorsi ora relativi, `cap.sh` rifà le catture, comprese `#cassetto` e `#affiancati` a 760 px). Esito: **C** corretto, **N** non accolto (motivo), **P** decisione del proprietario.

Numeri della revisione verificati prima di accoglierli: R = v₀² sin 2θ / g = 14,46 m, h_max = (v₀ sin θ)² / 2g = 4,31 m, T = 2 v₀ sin θ / g = 1,87 s (v₀ = 12, θ = 50°, g = 9,81); sella z = x² − y², P = (1 ; 0,5 ; 0,75), π: z = 2x − y − 0,75, n = (−2 ; 1 ; 1), |n| = 2,449, det H = −4. Tutto esatto.

| Punto | Gravità | Esito |
|---|---|---|
| 1. A 760 px l'HUD copre la traiettoria e h_max | ALTA | C, in altro modo. L'affermazione è esagerata (nella cattura l'HUD sta sopra la parabola, h_max resta leggibile) ma l'HUD a `top: 50px` la sfiorava. Eliminata la causa: la pillola `Parametri`/`Algebra · 9` è tolta (punto 2) e l'HUD torna a `top:10px; left:10px`, come a 1280. La proposta «in alto a destra» non serve (in 3D lì c'è il gizmo camera) |
| 2. A 760 px il pulsante `◧` sparisce dalla barra | ALTA | C. `◧` resta nella barra a tutte le larghezze (la barra ha posto), con `aria-pressed` che segue il cassetto (aperto/chiuso, aggiornato anche al resize); la pillola sul canvas è rimossa (due comandi per la stessa cosa). Catture `spazio-scuro-760` e `cassetto-scuro-760` |
| 3. Icona Σ per la tastiera nell'header dell'Algebra 3D | ALTA | C. Icona `keyboard` (stessa di `area.html`/`tastiera.html`); Σ resta solo nel menu «Gradiente ∇f» e nella scheda `∫ Σ` della tastiera |
| 4. Sella trasparente nel tema chiaro | MEDIA | C. `fill-opacity` .78 (era .6), bordo dei poligoni `color-mix(fg 12%)` a .4 px. Resta una sola superficie con riempimento e bordo: in GPUI è un path |
| 5. Livelli sul piano di base disturbati dalla griglia | MEDIA | C in parte. Livelli a 1,8 px con tratteggio 8 6, griglia del solo piano di base (`.gf`) a opacità .45. N per l'alone `paint-order: stroke` con `stroke: var(--bg)`: sullo stesso path sostituirebbe il colore del tratto, non lo contorna; servirebbero due path sovrapposti per curva, costo non giustificato |
| 6. Trattino ASCII `-` nelle formule | MEDIA | N. Già assente: il generatore usa U+2212 in tutto il testo visibile (verificato con ricerca su `varianti.html`, 0 occorrenze di `x² - `). Il `-` citato (riga 500, 512, 1003) è nel commento del generatore, non nella UI |
| 7. «Mostra curva 2D» senza stato | BASSA | C. Il bottone è `aria-pressed=true` con fondo `accent-soft` e dice «Nascondi curva 2D» quando il riquadro 2D è visibile (≥ 901 px); a 760 px, dove il riquadro è nascosto, dice «Mostra curva 2D» |
| 8. Asse del tempo affollato nel dock a 760 px | BASSA | C, in altro modo. «t (s)» sotto «2,0» spostato fuori dall'SVG nella legenda del pannello («asse t (s)», `fg3`, mono): in `#affiancati` l'ipotesi di metterlo a sinistra dell'asse collideva con «0,0». Cattura `affiancati-scuro-760` |

Nessun ALTA senza esito. Catture ricatturate (stessi nomi): `spazio-{scuro,chiaro}-1280`, `spazio-menu-scuro-1280`, `simulazione-{scuro,chiaro}-1280`, `spazio-scuro-760`, `simulazione-scuro-760`; nuove: `cassetto-scuro-760`, `affiancati-scuro-760`.

Residuo non toccato: in `#affiancati` a 760 px le etichette degli assi dei due grafici sono piccole (SVG scalato a metà larghezza); suggerimento per il porting, dove i grafici sono nativi e non scalano il testo.
