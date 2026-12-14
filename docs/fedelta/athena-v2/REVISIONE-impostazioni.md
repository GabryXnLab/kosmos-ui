# Revisione di fedeltà: Impostazioni (P-07)

## Sessione 12 (Kosmos v1.1.9, worktree rev-profilo)

Tavole (% pixel diversi, v1.1.9): 1440 scuro 3,95 · 1440 chiaro 6,13 · 1024 scuro 5,39 · 1024 chiaro 7,67 · 760 scuro 6,44 · 760 chiaro 8,04. Un giro `agy-ui revisione` (`gemini-3.8-flash-high`, Argon a quota 0: ogni punto verificato).
Nuovo: `ATHENA_DEV_GROUP=<id o indice da 1>` (solo debug, `settings/nav.rs`) apre le Impostazioni su un gruppo. Catturati tutti e 6 gli altri gruppi a 1440 scuro; visti a schermo Modelli e chiavi, Avanzate; Aspetto, Calendario, Dati e Scorciatoie: cattura non vuota (66-119 KB).

| # | Punto (gravità del revisore) | Esito |
|---|---|---|
| 1 | Un solo gruppo alla volta invece di scorrimento continuo con ancore (ALTA) | aperto, scelta di struttura: `SectionNav` seleziona un gruppo (ogni gruppo di Modelli e Avanzate è alto più di una schermata); lo scorrimento con `set_active` esiste in Kosmos ma cambierebbe l'impaginazione di tutta la schermata. Da decidere col proprietario |
| 2 | Generale senza nome, obiettivo di studio, primo giorno, promemoria, avvio (ALTA) | omesso per dato (D14): nessuna di queste impostazioni esiste nel service/store. Restano lingua, procedura iniziale e tour, che sono reali |
| 3 | Icona «Scorciatoie» (triangolo Play) (ALTA) | **corretto**: `IconName::Keyboard` (commit di questa sessione) |
| 4 | Sottotitolo accanto al titolo invece che a destra (MEDIA) | difetto di Kosmos: `SettingGroup` lo mette inline (`modules/settings_form.rs`) |
| 5 | Lingua: un solo valore «Italiano» (MEDIA) | omesso per dato: esiste solo il modello `locales/modello.toml`, nessuna traduzione inglese; il segmentato avrebbe un tasto morto |
| 6 | Voce «Avanzate» non prevista (MEDIA) | tenuta: raccoglie automazioni, personalizzazione, parametri e diagnostica reali, che il mockup non mostra |
| 7 | Suggerimenti ⓘ sui campi (MEDIA) | aperto, BASSA: nessun campo del mockup esiste |
| 8-11 | Titlebar, rail, sottotitolo, raggi (BASSA) | guscio o differenze di rasterizzazione, fuori ambito |

Trovato vedendo i gruppi: in **Modelli e chiavi** e **Avanzate** le sezioni erano incollate l'una all'altra senza spazio (il titolo «Modelli» toccava la card sopra). **Corretto**: colonna con `gap_4` nei due gruppi (`settings/mod.rs`), verificato in cattura (Avanzate).
Ancora aperto in Modelli e chiavi: titoli doppi («Modelli AI e chiavi» poi «Modelli» e «Provider») perché `ModelsPanel` (`screens/models`) ha le sue intestazioni; Avanzate: Automazioni e Personalizzazione sono `Card` con `SectionHeader` e non `SettingGroup`, quindi corpo del titolo diverso da Parametri. Entrambi MEDIA a basso valore, da portare a `SettingGroup` in un giro dedicato.

## Difetti e proposte per Kosmos
- `modules/settings_form.rs`: `SettingGroup::subtitle` non può andare a destra del titolo (come `.sub` del mockup).
