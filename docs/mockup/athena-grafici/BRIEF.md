# Brief comune dei mockup athena-grafici (G-01, T-03)

Handoff Athena: `~/repos/athena/handoff/grafici/README.md` (§A-§E, §Decisioni del proprietario in fondo:
vincolanti). Piano estetico di Antigravity: `piano-agy.md` in questa cartella (leggi §1-§3, §5, §7 e la sezione della
tua tavola; dove contraddice il README o il linguaggio v2 vincono quelli).

## Regole

- **Linguaggio v2 già approvato**: copia il blocco dei token (`:root` scuro e `:root[data-theme=light]`, font Geist e
  Geist Mono da Google Fonts), il guscio (rail, barra in alto, finestra) e i componenti da
  `../athena-v2/studio-v3.html` e `../athena-v2/banco.html` (rileggi anche `../athena-v2/REVISIONE.md`: le correzioni
  lì valgono anche qui — rail identica, badge, avatar «Marco Rossi / MR», breadcrumb, assi a `fg2`, ecc.). Non
  inventare token: estendili solo se il piano lo chiede e con nome `--…` coerente.
- Solo effetti che GPUI rende: gradienti lineari, ombre, bordi, raggi. Niente blur/backdrop-filter, niente gradienti
  radiali/conici, niente animazioni necessarie alla lettura.
- Un file HTML autonomo per tavola (CSS inline, JS minimo solo per tema/ancore come in v2). Grafici come SVG inline con
  coordinate verosimili (curve calcolate davvero: f(x)=x³−3x, sin, parabole, superfici in proiezione), non disegni a
  caso. Formule: serif matematico corsivo per le variabili come nei mockup v2.
- Tema: `data-theme` su `<html>`; ancore `#chiaro` / `#scuro` e `#fermo` (nessuna transizione) come in v2; ogni stato
  da mostrare raggiungibile da ancora (es. `#area,chiaro`) o presente come sezione separata della pagina.
- Larghezze: la finestra deve reggere **1280 px** e **760 px** (media query; a 760 px barra con overflow «⋯», vista
  algebra a cassetto chiuso, tastiera a griglia ridotta).
- Dati reali e coerenti fra le tavole (stessa materia Analisi 1, stessa funzione f(x)=x³−3x con a=2 dove serve,
  stesso utente). Testi UI in italiano corretto con accenti. Nessun logo o marchio reale.
- Catture: chromium headless (`/snap/bin/chromium --headless=new --hide-scrollbars --window-size=W,H
  --screenshot=out.png 'file://…/x.html#…,fermo'`, H a misura della tavola) in `catture/<tavola>-<stato>-<tema>-<W>.png`,
  per ogni stato principale nei due temi a 1280, e almeno lo stato principale a 760. Guardale tu (Read del PNG) e
  correggi ciò che è rotto prima di consegnare.
- Non committare: il principale committa tutto insieme. Non toccare file fuori da `docs/mockup/athena-grafici/`.

## Consegna

Rapporto ≤ 15 righe: file, ancore/stati, catture prodotte, scelte del piano scartate e perché, dubbi.
