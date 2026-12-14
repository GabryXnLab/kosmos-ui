# Ricetta: impostazioni (SettingsForm)

**Parti da**: `scripts/nuova-schermata.sh impostazioni <app> <nome>` (lo scheletro compilato è più sotto, incluso dal file: non lo riscrivere).

**Quando**: pagina di preferenze con sezioni e righe «etichetta a sinistra, controllo a destra». Scheletro compilato: `examples/catalogo.rs`
(`settings()`, `settings_events()`); vetrina: `examples/vetrina/viste.rs`.

```rust
fn settings(window: &mut Window, cx: &mut App) -> Entity<SettingsForm> {
    let nome = cx.new(|cx| InputState::new(window, cx).default_value("Gabriele"));
    let ore = cx.new(|_| SliderState::new().min(0.).max(8.).step(0.5).default_value(2.));
    let sections = vec![
        SettingsSection::new("Profilo", vec![
            SettingRow::new("nome", "Nome", SettingControl::Text(nome)).description("Come ti chiama il tutor."),
            SettingRow::new("ore", "Ore al giorno", SettingControl::Slider(ore)),
        ]).description("Solo ciò che scegli di condividere."),
        SettingsSection::new("Aspetto", vec![
            SettingRow::new("notifiche", "Promemoria", SettingControl::Switch(true)),
            SettingRow::new("densita", "Densità", SettingControl::Choice(vec!["Comoda".into(), "Compatta".into()], 0)),
            SettingRow::new("reset", "Ripristina", SettingControl::Action("Ripristina".into())),
        ]),
    ];
    cx.new(|cx| SettingsForm::new(sections, window, cx))
}

// ascolto: cx.subscribe(&form, |this, _, ev: &SettingChanged, cx| match (&*ev.id, &ev.value) {
//     ("notifiche", SettingValue::Bool(on)) => ..,  ("densita", SettingValue::Index(i)) => ..,
//     ("nome", SettingValue::Text(t)) => ..,  ("ore", SettingValue::Number(n)) => ..,  ("reset", SettingValue::Clicked) => .. })
```

- Interruttore e scelta tengono lo stato nel modulo; campo di testo e slider hanno lo stato **nell'app** (le entità passate nella riga).
- Valore corrente: `form.read(cx).value("notifiche") -> Option<SettingValue>`. Persisti nell'handler dell'evento, non in `render`.
- Dentro una `Page`: `Page::new("Impostazioni").child(form.clone())`; il modulo ha già larghezza leggibile e card.

**Scheletro** (`examples/scheletri/impostazioni.rs`, compilato a ogni `verify.sh`; `scripts/nuova-schermata.sh impostazioni <app> <nome>` lo copia in un'app: i dati finti sono le righe `// DATI:`).

<!-- scheletro: impostazioni -->
```rust
use kosmos::prelude::*;

// --- schermata
pub struct Scheletro {
    modulo: Entity<SettingsForm>,
    _sub: Subscription,
}

impl Scheletro {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // testo e slider tengono lo stato nell'app; interruttori e scelte nel modulo
        let nome = cx.new(|cx| InputState::new(window, cx).default_value("Profilo principale"));
        let soglia = cx.new(|_| SliderState::new().min(0.).max(10.).step(0.5).default_value(4.));
        // DATI: sezioni e righe (id univoci: sono quelli che l'handler legge)
        let sezioni = vec![
            SettingsSection::new("Generale", vec![
                SettingRow::new("nome", "Nome profilo", SettingControl::Text(nome)).description("Mostrato nell'intestazione."),
                SettingRow::new("soglia", "Soglia di avviso", SettingControl::Slider(soglia)).description("Limite giornaliero."),
            ]),
            SettingsSection::new("Aspetto", vec![
                SettingRow::new("avvisi", "Notifiche di stato", SettingControl::Switch(true)),
                SettingRow::new("densita", "Densità", SettingControl::Choice(vec!["Comoda".into(), "Compatta".into()], 0)),
                SettingRow::new("reset", "Valori predefiniti", SettingControl::Action("Ripristina".into())),
            ]),
        ];
        let modulo = cx.new(|cx| SettingsForm::new(sezioni, window, cx));
        // si persiste qui, non in render
        let _sub = cx.subscribe_in(&modulo, window, |_, _, ev: &SettingChanged, window, cx| {
            if let ("reset", SettingValue::Clicked) = (&*ev.id, &ev.value) {
                overlays::confirm(window, cx, "Ripristinare?", "Torna ai valori predefiniti.", "Ripristina", true, |_, _| {});
            }
        });
        Self { modulo, _sub }
    }
}

impl Render for Scheletro {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Page::new("Impostazioni").subtitle("Preferenze generali e aspetto").child(self.modulo.clone())
    }
}
// --- fine schermata
```
<!-- /scheletro -->

**Errori tipici**
- Id di riga duplicati o diversi da quelli che leggi nell'handler (il match su `ev.id` fallisce in silenzio).
- Azioni distruttive come `Action` senza `overlays::confirm(..)` nell'handler.
- Costruire righe a mano con `Switch`/`Field` in un `div`: si perdono allineamento, descrizioni e evento unico.
- Cambiare tema scrivendo colori: il tema si cambia con `set_dark(dark, window, cx)`.
