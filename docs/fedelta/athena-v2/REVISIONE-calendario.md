# Revisione di fedeltà: Calendario e piano (P-04)

Data 2026-11-13, Kosmos v1.1.7, dati demo (`ATHENA_DEV_DEMO=1 ATHENA_DEV_SCREEN=plan`). Tavole `calendario-{1440,1024,760}-{scuro,chiaro}.png`.

## Pixel diversi (finali su v1.1.7)
1440 scuro 7,41 % · 1440 chiaro 9,04 % · 1024 scuro 8,64 % (le altre tre: vedi intestazione delle tavole, 10,2-10,8 %). Prima (v1.1.6): 7,4-10,8 %. Il valore è dominato dai dati demo diversi dal mockup (altri eventi e date), non dal layout.

## Fatto
- Tessere degli esami come nel mockup: tessera icona con la tinta della materia, nome, giorno e data, conto dei giorni in grande (arancio sotto i 30), «N da sostenere» nell'intestazione, la prima in rilievo. Riga «N blocchi» con scintilla solo se il piano ha blocchi di quella materia prima dell'esame (nel demo i blocchi non hanno materia: riga omessa, non «0»).

## Revisione Antigravity (gemini-3.8-flash, 1440 scuro+chiaro): punti verificati sulla cattura
1. Colonna laterale a 260 px, titoli troncati: **inventato** sui 260 (era 272); portata a 288 px comunque, titoli lunghi restano troncati (ellissi) come nel mockup.
2. Tessere: numero troppo grande, orario e blocchi mancanti, icona generica, intestazione su due righe: **vero** per header impilato (corretto: riga propria), numero (ora `h1` 24 px, mockup 26); blocchi (corretto con i dati del piano). **Rimasti**: orario d'esame e icona per materia, il service non li dà (D14); icona unica CalendarClock.
3. Filtri e legenda su due righe, legenda «Piano» invece di Studio/Ripasso, contatori nelle chip: **vero**, MEDIA; la legenda e le chip sono di Kosmos (`Calendar`), non corretto qui.
4. Titoli troncati nei blocchi e blocchi affiancati stretti: **vero** ma BASSA, è il comportamento di `Calendar` con 2 blocchi nella stessa fascia.
Nessun punto ALTA vero rimasto nell'app (il punto 1 era inventato; il 2 è corretto o è limite dati).

## Difetti di Kosmos
- `crates/kosmos/src/components/section_header.rs:32-35,63`: con un'azione corta (`Text::caption`, ~90 px) l'azione va a capo comunque perché `ACTION_MIN_W` = 120 + `TITLE_MIN_W` = 140 + gap; proposta: azione `shrink_0` senza minimo quando è testo breve, o `SectionHeader::inline_action`. Aggirato nell'app con una riga propria.
- Legenda del `Calendar` (Lezione/Piano/Esame) e chip filtro senza contatore dei blocchi: nel mockup sono Lezione/Studio/Ripasso/Esame e `Analisi 1 8`; proposta: `CalCategory::count` e legenda a 4 voci configurabile.

---

# Sessione 12 (13 nov 2026, Kosmos v1.1.9, `wt/rev-oggi`)

Tavole `calendario-*`: 1440 scuro 7,35 % · chiaro 9,06 % · 1024 8,60 / 10,18 % · 760 10,54 / 10,72 %. Giro agy non fatto (Argon a 0 fino al 16/11); verifica a mano su `calendario-1440-scuro` e cattura 1440×1000 dopo le correzioni.

| Punto | Gravità | Esito |
|---|---|---|
| Settimana quasi vuota: blocchi pochi, Lun e Mar senza lezioni, titoli troncati («Geom…») | ALTA | **corretto** nel demo (`backend/sim_plan.rs`, `strings/dev.rs`): orario con 14 lezioni su Lun-Ven (prima 8), tre blocchi al giorno (13:00, 18:00, 19:15), la finestra parte dal lunedì della settimana corrente (prima da due giorni fa: Lun e Mar vuoti il venerdì). Stessi tipi del service (`Lesson`, `PlanBlock`) |
| Titoli dei blocchi troncati («Geometria e Algebra linea», «Analisi Matematica ·») | MEDIA | **verificato**: i titoli lunghi vanno a capo su 2-3 righe e si tagliano con l'ellissi nella colonna da ~115 px (nomi reali delle materie di 27 caratteri contro «Geometria» del mockup); i blocchi affiancati dallo stesso orario restano a mezza colonna, come nel mockup. Comportamento di `Calendar`, non dell'app |
| Chip delle materie su due righe, legenda a capo sotto | MEDIA | **Kosmos + dati**: la card è ~860 px e le quattro chip con i nomi reali non stanno su una riga; `filters.rs:77` lascia alla legenda solo lo spazio rimasto. Con nomi brevi starebbero in riga (il mockup usa «Analisi 1»). Niente stile a mano |
| Legenda a 3 voci (Lezione, Piano, Esame) invece di 4 | MEDIA | **omesso per dato (D14)**: i blocchi non distinguono Studio e Ripasso nella legenda dei tipi (kind di `PlanBlock` esiste, ma la legenda di `Calendar` è per tipo di evento) |
| Ora corrente | — | presente (linea rossa con orario) |
| Orario d'esame e icona per materia nelle tessere esami | MEDIA | omesso per dato (D14), come in sessione precedente |

Nessun ALTA vero rimasto aperto.

### Giro agy (gemini-3.8-flash-high, ripiego da Argon a quota 0, 2026-11-13)

Tavola `calendario-1440-scuro` su main 0c7a1bcd. Dichiarati 3 ALTA, 4 MEDIA, 4 BASSA: **ALTA veri: 1** (con un effetto a catena). Output: `.claude/.cache/ondata12/agy-calendario.md`.

| Punto del revisore | Gravità | Esito |
|---|---|---|
| 1 Blocchi di studio senza materia né argomento («Studio», «Ripasso», «Esercizi», bordo neutro) | ALTA | **vero e correggibile nell'app**: titolo = `kind_label` perché `b.subject` è `None` (`screens/plan/adapt.rs:79`). Causa probabile (ipotesi, non provata a schermo): `seed_plan` (`backend/sim_plan.rs:75-78`) segna `seeded = true` anche con `subjects` vuoto (prima chiamata da `GetToday`, `sim_today.rs:58`, quando l'elenco materie non c'è ancora) e il piano resta senza materia per sempre. Correzione: `return` prima di `seeded = true` se `subjects.is_empty()`. Stesso difetto in Oggi (blocchi senza materia). L'argomento («Integrazione per parti») è omesso (D14): `concepts: vec![]` |
| 2 «Prossimi esami»: icona generica, titoli tagliati, niente orario, niente «✨ N blocchi» | ALTA | «N blocchi» assente per la stessa causa del punto 1 (`blocks_before`, `plan/side.rs:130` filtra su `b.subject`): si risolve con il punto 1. Orario d'esame: omesso (D14). Icona (`side.rs:106`, `CalendarClock`) e titoli lunghi: icona per materia non nel service, titoli = nomi reali |
| 3 Chip su due righe, legenda a 3 voci | ALTA | già annotato: Kosmos `filters.rs:68-78` + dato (nomi reali; nessun nome breve nel service); legenda: omesso (D14) |
| 4 Toolbar senza «6 blocchi di studio · 11,5 h» | MEDIA | omesso (D14) per ora; calcolabile dai blocchi, ma la testata è di `Calendar` (Kosmos, `toolbar.rs`) |
| 5 «Ripianifica» e «Nuovo blocco» senza icona | MEDIA | **vero e correggibile nell'app**, basso costo: `screens/plan/render.rs:196` (`.ghost().icon(IconName::Sparkles)`; nella cattura è anche pieno invece di ghost) e `render.rs:200` (`.icon(IconName::Plus)`) |
| 6 Mini-mese senza «Giorno d'esame», card Google Calendar al posto dell'insight | MEDIA | legenda: Kosmos (`MiniMonth`, non verificato); la card Google è una funzione reale (`plan/side.rs:34`); l'insight di Athena: omesso (D14) |
| 7 Giorno corrente senza accento sull'etichetta e glow | MEDIA | Kosmos (`week.rs`, non verificato) |
| 8-11 sottotitolo, ore a due cifre, icona GraduationCap, Rail | BASSA | testi e icone scelti (`strings/plan.rs`, `adapt.rs:91`); ore: Kosmos |

## Difetti di Kosmos
`modules/calendar/filters.rs:68-78`: le chip a capo e la legenda `flex_none`; proposta: con più di una riga di chip la legenda resta alla destra della prima riga. Legenda a 4 voci e contatori: già in elenco.
