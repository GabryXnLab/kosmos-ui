# cloud/kosmos-windows: Kosmos anche su Windows

Base `windows-handoff` con `origin/main` unito. Stato pieno: `docs/WINDOWS.md`. Niente è stato eseguito su Windows vero.

## Cosa è cambiato
- `scripts/catalogo.py`, `scripts/api.py`: percorsi con `/`, scritture LF, uscita UTF-8 (con Python Windows `--controlla` dava 19 file indietro).
- Test `catalogo_guard`, `alias`, `attriti`: interprete `python` su Windows, `python3` altrove.
- `system.rs`: su Windows non lancia `gdbus`.
- `.gitattributes`: LF (con `autocrlf=true` `scheletri_guard` era rosso).
- `docs/WINDOWS.md` nuovo; una riga in README.md e CLAUDE.md.

## Voci di handoff/windows (non modificato)
| Voce | Stato | Evidenza |
|---|---|---|
| WIN-01 | chiusa per la compilazione; rendering non provabile qui | check, clippy, link verdi; vetrina sotto wine: `failed to resolve font '.SystemUIFont'` |
| WIN-02 | chiusa («compila») | nessun errore di compilazione Unix; corretti i punti a runtime sopra |
| WIN-03 | **aperta** | niente Windows né workflow; solo wine |
| WIN-04 | chiusa; installazione e aggiornamento non pertinenti (libreria) | docs, `verify.sh` verde |

Backend usato su Windows: `gpui-pre-windows`; `gpui-fast-windows` è in `Cargo.lock` ma `cargo tree` non lo mostra attivo.

## Comandi ed esiti
`T=--target x86_64-pc-windows-gnu`
- `cargo check $T --all-targets --features examples --keep-going`: verde (già su main, prima di ogni modifica).
- `cargo clippy $T --all-targets --features examples -- -D warnings`: verde, prima e dopo.
- `cargo test -j 4 $T --no-run`, poi i binari con wine 9.0 (ambiente ripulito con `env -i`, sostituto di `icuuc.dll`
  con la sola `u_strlen`, fuori dal repo):
  - prima: lib 804 passati, 4 ignorati; `it` 226 passati, 4 rossi (senza `python3`/`bash` nel prefisso);
  - CRLF senza `.gitattributes`, con Python Windows: `it` 228 passati, 2 rossi (`scheletri_guard`, `bash`);
  - dopo: lib 804, 4 ignorati; `it` 229 passati, 1 rosso (`scatta_app_senza_cargo_toml_lo_dice`: `bash` non c'è).
- Python 3.12.10 Windows (pacchetto nuget) sotto wine: `catalogo.py` e `catalogo.py --controlla` verdi, rigenera identico.

## Test Linux (x86_64), prima e dopo
`cargo test -j 4 --no-fail-fast`: lib 804 passati, 4 ignorati; `it` 230 passati; identico prima e dopo.
`cargo clippy --all-targets --features examples -- -D warnings`: verde. `scripts/agent/verify.sh`: verde.

## Non verificato
Tutto su Windows vero: esecuzione, finestra, font, rendering, tema di sistema, scorciatoie; target `msvc`;
`scripts/agent/*.sh` e `tachys` su Windows. `scripts/albero.py`, `kpi.py` e gli altri Python non sono stati provati.

## Scartato
- `cfg(unix)` sul test che vuole `bash`: con Git Bash potrebbe passare; meglio rosso dichiarato che spento senza prova.
- Lettura nativa di movimento, contrasto e scala su Windows: funzione nuova con FFI, non verificabile qui.
- Job `windows-latest`: vietato toccare `.github` e lanciare workflow.

## Note per l'integratore
- Il ramo parte da `windows-handoff`: contiene anche il commit di `handoff/windows/`.
- Wine 9.0 di Ubuntu qui va in `free(): invalid pointer` con l'ambiente della VM: difetto dell'ambiente, non di Kosmos.
