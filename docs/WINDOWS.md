# Kosmos su Windows

Stato al 2026-12-23: **compila e i test di logica passano su Windows 10 vero** (`-p kosmos`, sezione in fondo). Finestre e resa grafica: non provate.

## Cosa è stato provato (da Linux x86_64, target `x86_64-pc-windows-gnu`)

| Prova | Esito |
|---|---|
| `cargo check` e `cargo clippy --all-targets --features examples -- -D warnings` | verdi, nessun errore di compilazione |
| `cargo test --no-run` (link con mingw-w64) | verde |
| test di libreria sotto **wine** 9.0 | 804 passati, 4 ignorati (come su Linux) |
| test di integrazione sotto wine, checkout con `core.autocrlf=true` | 229 passati, 1 rosso: `attriti::scatta_app_senza_cargo_toml_lo_dice` vuole `bash`, assente nel prefisso wine |
| `scripts/catalogo.py` e `api.py` con Python 3.12 per Windows, sotto wine | verdi |
| vetrina sotto wine e Xvfb | non parte: DirectWrite di wine non risolve alcun font di sistema. Rendering **non provato** |

Per eseguire i test sotto wine serve un sostituto di `icuuc.dll` (presente in Windows 10 e 11, non in wine 9): ne basta
`u_strlen`. Il backend è `gpui-pre-windows` 0.3.14 (Direct3D 11, DirectWrite), tirato da `gpui-kit`; la feature `x11`
di `Cargo.toml` non disturba. Il target `-msvc` non è stato provato.

## Differenze rispetto a Linux

- Chiaro e scuro: li dà GPUI (letto dal codice, non provato). Movimento ridotto, alto contrasto e scala del testo
  restano **neutri**: si leggono solo dal portale freedesktop. L'app può forzarli con `SystemOptions`. Leggerli da
  Windows (`SystemParametersInfoW`, registro) è da fare.
- Gli script `*.sh` (catture, regressione, `verify.sh`) sono solo Linux; `scatta.sh` richiede Xvfb.
- I tre test che lanciano gli script Python usano `python` su Windows e `python3` altrove.
- `.gitattributes` impone LF: con CRLF `scheletri_guard` era rosso.
- `kosmos::guard`, usata dalle app, scrive già i percorsi con `/`.

## Da fare

1. Test su Windows vero (`windows-latest` o una VM): servono prima di scrivere «funziona».
2. Aprire la vetrina su Windows: font, finestra, rendering, tema di sistema, scorciatoie.
3. Preferenze di accessibilità di Windows (sopra).

## Prova su Windows vero (2026-12-23)

Commit origin/main del 2026-12-23 mattina: 1030 test verdi su un PC con Windows 10. Ciò che non è elencato in [`tests/windows-2026-12-23.md`](tests/windows-2026-12-23.md) come verde resta non provato; dove dice diversamente il resto di questa pagina, vale il rapporto.
