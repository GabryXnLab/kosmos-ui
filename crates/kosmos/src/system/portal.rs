//! `org.freedesktop.portal.Settings`: una lettura iniziale, poi solo i segnali (`SettingChanged` e cambio di
//! proprietario del nome sul bus). Portale assente, caduto o senza `Settings` = valori neutri, e si riprova al prossimo
//! proprietario del nome.

use std::future::poll_fn;
use std::pin::pin;
use std::task::Poll;

use ashpd::desktop::settings::{Setting, Settings};
use ashpd::zbus::Connection;
use ashpd::zbus::export::futures_core::Stream;
use ashpd::zbus::fdo::DBusProxy;
use ashpd::zvariant::Value;
use gpui_kit::{App, AsyncApp, Hsla, Rgba};

use super::{SystemOptions, SystemPrefs, apply};

const APPEARANCE: &str = "org.freedesktop.appearance";
const INTERFACE: &str = "org.gnome.desktop.interface";
const PORTAL: &str = "org.freedesktop.portal.Desktop";

enum Event {
    /// Il nome del portale ha cambiato proprietario; `true` se ne ha uno.
    Owner(bool),
    Changed(Setting),
}

/// `Read` annida il valore in una seconda variante, `ReadAll` e `SettingChanged` no.
fn unwrap_variant<'a, 'v>(mut value: &'a Value<'v>) -> &'a Value<'v> {
    while let Value::Value(inner) = value {
        value = inner;
    }
    value
}

/// `(ddd)` in sRGB; il portale segnala «nessun accento» con valori fuori da 0-1.
fn accent(value: &Value<'_>) -> Option<Hsla> {
    let Value::Structure(s) = value else { return None };
    let [Value::F64(r), Value::F64(g), Value::F64(b)] = s.fields() else { return None };
    let ok = |c: &f64| (0. ..=1.).contains(c);
    (ok(r) && ok(g) && ok(b)).then(|| Rgba { r: *r as f32, g: *g as f32, b: *b as f32, a: 1. }.into())
}

/// Applica un solo cambiamento. Un valore che non si capisce riporta quella preferenza al neutro; le chiavi
/// ignote non toccano nulla.
fn apply_change(prefs: &mut SystemPrefs, namespace: &str, key: &str, value: &Value<'_>) {
    let value = unwrap_variant(value);
    match (namespace, key) {
        (APPEARANCE, "reduced-motion") => prefs.reduce_motion = matches!(value, Value::U32(1)),
        (APPEARANCE, "contrast") => prefs.high_contrast = matches!(value, Value::U32(1)),
        (APPEARANCE, "accent-color") => prefs.accent = accent(value),
        (INTERFACE, "text-scaling-factor") => {
            prefs.text_scale = match value {
                Value::F64(k) if (0.5..=3.).contains(k) => *k as f32,
                _ => 1.,
            }
        }
        _ => {}
    }
}

async fn read(settings: &Settings) -> SystemPrefs {
    let mut prefs = SystemPrefs::default();
    if let Ok(all) = settings.read_all(&[APPEARANCE, INTERFACE]).await {
        for (namespace, keys) in &all {
            for (key, value) in keys {
                apply_change(&mut prefs, namespace, key, value);
            }
        }
    }
    prefs
}

async fn listen(options: SystemOptions, cx: &mut AsyncApp) -> ashpd::Result<()> {
    let connection = Connection::session().await?;
    // Il bus si ascolta da qui e non dal proxy di ashpd: senza l'interfaccia `Settings` il proxy non nasce, e il
    // prossimo proprietario del nome va visto lo stesso.
    let mut owner = pin!(DBusProxy::new(&connection).await?.receive_name_owner_changed_with_args(&[(0, PORTAL)]).await?);
    let mut present = true;
    let mut applied = SystemPrefs::default();
    loop {
        // Senza proprietario non si chiama nulla: la chiamata riattiverebbe il portale appena fermato.
        let settings = if present { Settings::with_connection(connection.clone()).await.ok() } else { None };
        // Iscrizione prima della lettura, per non perdere un cambiamento nel mezzo.
        let mut changes = match &settings {
            Some(s) => Some(Box::pin(s.receive_setting_changed().await?)),
            None => None,
        };
        let mut prefs = match &settings {
            Some(s) => read(s).await,
            None => SystemPrefs::default(),
        };
        loop {
            let mut seen = prefs;
            if !options.follow_accent {
                seen.accent = None;
            }
            if seen != applied {
                applied = seen;
                cx.update(|cx| apply(options, seen, cx));
            }
            let event = poll_fn(|task| {
                if let Poll::Ready(signal) = owner.as_mut().poll_next(task) {
                    return Poll::Ready(signal.map(|s| Event::Owner(s.args().is_ok_and(|a| a.new_owner().is_some()))));
                }
                match changes.as_mut() {
                    Some(c) => c.as_mut().poll_next(task).map(|s| s.map(Event::Changed)),
                    None => Poll::Pending,
                }
            })
            .await;
            match event {
                Some(Event::Owner(has)) => {
                    present = has;
                    break;
                }
                Some(Event::Changed(s)) => apply_change(&mut prefs, s.namespace(), s.key(), s.value()),
                // Connessione al bus chiusa: non c'è più niente da ascoltare.
                None => return Ok(()),
            }
        }
    }
}

/// Segue il portale finché l'app vive. Senza bus di sessione il compito finisce e restano i valori neutri.
pub(super) fn follow(options: SystemOptions, cx: &mut App) {
    cx.spawn(async move |cx| {
        let _ = listen(options, cx).await;
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use ashpd::zvariant::Structure;

    use super::*;

    fn after(namespace: &str, key: &str, value: Value<'_>) -> SystemPrefs {
        let mut prefs = SystemPrefs::default();
        apply_change(&mut prefs, namespace, key, &value);
        prefs
    }

    fn triple(r: f64, g: f64, b: f64) -> Value<'static> {
        Value::from(Structure::from((r, g, b)))
    }

    #[test]
    fn flags() {
        assert!(after(APPEARANCE, "reduced-motion", Value::from(1u32)).reduce_motion);
        assert!(after(APPEARANCE, "contrast", Value::from(1u32)).high_contrast);
        for dirty in [Value::from(0u32), Value::from(2u32), Value::from("1"), Value::from(true)] {
            assert_eq!(after(APPEARANCE, "reduced-motion", dirty.try_clone().expect("senza fd")), SystemPrefs::default());
            assert_eq!(after(APPEARANCE, "contrast", dirty), SystemPrefs::default());
        }
    }

    #[test]
    fn nested_variant_from_read() {
        let nested = Value::Value(Box::new(Value::Value(Box::new(Value::from(1u32)))));
        assert!(after(APPEARANCE, "contrast", nested).high_contrast);
    }

    #[test]
    fn text_scale() {
        assert_eq!(after(INTERFACE, "text-scaling-factor", Value::from(1.25f64)).text_scale, 1.25);
        for dirty in [Value::from(0f64), Value::from(-1f64), Value::from(10f64), Value::from(f64::NAN), Value::from(2u32)] {
            let mut prefs = SystemPrefs { text_scale: 2., ..Default::default() };
            apply_change(&mut prefs, INTERFACE, "text-scaling-factor", &dirty);
            assert_eq!(prefs.text_scale, 1., "{dirty:?}");
        }
    }

    #[test]
    fn accent_color() {
        let expected: Hsla = Rgba { r: 0.2, g: 0.4, b: 1., a: 1. }.into();
        assert_eq!(after(APPEARANCE, "accent-color", triple(0.2, 0.4, 1.)).accent, Some(expected));
        for dirty in [triple(-1., -1., -1.), triple(0.2, 1.1, 0.), triple(f64::NAN, 0., 0.), Value::from(1u32), Value::from(Structure::from((0.1f64, 0.2f64)))] {
            let mut prefs = SystemPrefs { accent: Some(expected), ..Default::default() };
            apply_change(&mut prefs, APPEARANCE, "accent-color", &dirty);
            assert_eq!(prefs.accent, None, "{dirty:?}");
        }
    }

    #[test]
    fn unknown_keys_and_namespaces_are_ignored() {
        let start = SystemPrefs { reduce_motion: true, high_contrast: true, text_scale: 1.5, accent: None };
        let mut prefs = start;
        for (namespace, key) in [(APPEARANCE, "color-scheme"), (INTERFACE, "contrast"), (INTERFACE, "accent-color"), ("x.y", "reduced-motion")] {
            apply_change(&mut prefs, namespace, key, &Value::from(0u32));
        }
        assert_eq!(prefs, start);
    }
}
