# Brief comune dei mockup athena-vault (V-03)

Handoff Athena: `~/repos/athena/handoff/vault/README.md` (§3 competitor, §4 modello concettuale, §5 feature
inedite) e `FASE-0.md` §2 (le otto tavole), `FASE-3.md` (componenti Kosmos previsti: albero, grafo di rete, palette,
viste). Piano estetico di Antigravity: `piano-agy.md` in questa cartella (dove contraddice il README o il linguaggio v2
vincono quelli).

## Il prodotto

Athena è un assistente di studio universitario (Analisi 1, Fisica 1, Geometria). Il **Quaderno** diventa un vault:
Materia → cartelle → oggetti tipizzati (Nota, Schema, Glossario, Esercizi svolti, Errori miei, Mappa, Linea del tempo,
Formulario, Esercizio, Grafico, Simulazione, Equazione, Disegno, Lavagna, Vista), ognuno incorporabile in una nota.
Collegamenti `[[…]]` tipizzati (cita, incorpora, richiede, caso-di, applica, deriva-da, esempio-di, contraddice, vedi;
origine scritta / strutturale / **calcolata** = tratteggiata), backlink, nodi fantasma, grafo locale e globale con
layout stabile e strati (prerequisiti, padronanza, ripasso in scadenza, ciò che manca). Utente: studente di
Ingegneria, «Marco Rossi / MR». Dati coerenti fra le tavole: materie Analisi 1, Fisica 1, Geometria; esempi
concreti: nota «Moto parabolico» (Fisica 1 / Cinematica) che incorpora il grafico «Traiettoria del proiettile»,
l'equazione «Equazione della traiettoria» y = x·tanθ − g x²/(2 v₀² cos²θ) e la sezione «Componenti della velocità» di
un'altra nota; simulazione «Pendolo semplice» (L = 1,2 m); formulario «Cinematica»; ~300 oggetti nel vault.

## Regole

- **Linguaggio v2 già approvato**: copia il blocco dei token (`:root` scuro e `:root[data-theme=light]`, font Geist e
  Geist Mono da Google Fonts), il guscio (rail, barra in alto, finestra) e i componenti da
  `../athena-v2/studio-v3.html` e `../athena-v2/banco.html`; rileggi `../athena-v2/REVISIONE.md` (rail identica,
  badge, avatar, breadcrumb, assi a `fg2`). Grafici e formule come in `../athena-grafici/incorporato.html`. Non
  inventare token: estendili solo se il piano lo chiede, con nome `--…` coerente (es. colori dei tipi di oggetto e
  delle relazioni).
- Solo effetti che GPUI rende: gradienti lineari, ombre, bordi, raggi. Niente blur/backdrop-filter, niente gradienti
  radiali/conici, niente animazioni necessarie alla lettura.
- Densità da strumento di lavoro, non da pagina di marketing. Albero leggibile a 240 px. Il grafo globale resta
  leggibile con ~300 nodi (gruppi per materia, etichette solo dove servono). Ogni tipo di oggetto ha forma e icona
  proprie, coerenti fra albero, grafo, schede e collegamenti. Stati vuoti disegnati.
- Un file HTML autonomo per tavola (CSS inline, JS minimo solo per tema/ancore come in v2). Grafici, grafi e
  simulazioni come SVG inline con coordinate verosimili (curve calcolate davvero; grafo con posizioni generate da uno
  script deterministico in `gen/` se servono 300 nodi). Formule: serif matematico corsivo per le variabili.
- Tema: `data-theme` su `<html>`; ancore `#chiaro` / `#scuro` e `#fermo` come in v2; ogni stato da mostrare
  raggiungibile da ancora o presente come sezione separata.
- Larghezze: **1440 px** e **760 px** (media query; a 760 px albero e pannello destro diventano cassetti).
- Testi UI in italiano corretto con accenti. Nessun logo o marchio reale.
- Catture: chromium headless (`/snap/bin/chromium --headless=new --hide-scrollbars --window-size=W,H
  --screenshot=out.png 'file://…/x.html#…,fermo'`) in `catture/<tavola>-<stato>-<tema>-<W>.png`: ogni stato
  principale nei due temi a 1440, e lo stato principale a 760. Guardale (Read del PNG) e correggi ciò che è rotto.
- Non committare. Non toccare file fuori da `docs/mockup/athena-vault/`.

## Consegna

Rapporto ≤ 15 righe: file, ancore/stati, catture prodotte, scelte del piano scartate e perché, dubbi.
