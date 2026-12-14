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
