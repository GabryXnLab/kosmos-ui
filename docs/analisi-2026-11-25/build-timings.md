# Build timings del workspace (RUST-01, 2026-11-25)

Comando: `cargo build --timings --all-targets -j 4` a target fredda (`~/repos/kosmos/target`, vuota), profilo
`dev`, shim gx-cargo (uno slot). Report: `target/cargo-timings/cargo-timing-20261125T215153382Z-*.html`.

| Misura | Valore |
|---|---|
| Durata totale (muro) | 3 min 45 s (225 s) |
| Unità compilate | 752 (build script inclusi) |
| Somma dei tempi di unità (CPU) | 766 s, cioè ~3,4 core medi con `-j 4` |
| Spazio target dopo la build | 4,3 GB (disco: 18 GB liberi all'inizio; a fine 45 GB, altri processi hanno liberato spazio) |

## Cronologia (secondi dall'avvio)

| Fase | Intervallo | Crate |
|---|---|---|
| Dipendenze leaf (syn, zbus, serde, build script) | 0-90 | molte piccole |
| gpui-pre | 94-121 | 27,7 s |
| wgpu-core / wgpu | 118-130 | 12 s |
| gpui-pre-linux, gpui-base | 148-171 | 20 s |
| gpui-component | 166-190 | 24,7 s |
| gpui-kit | 182-183 | 1 s |
| kosmos (lib) | 183-198 | 15 s |
| 13 esempi, lib (test), 2 binari di test | 198-225 | in parallelo, 27 s di muro |

Percorso critico (a catena): build script di gpui-pre (72-89) → gpui-pre (94-121) → wgpu-core/wgpu → gpui-pre-linux →
gpui-base → gpui-component → gpui-kit → kosmos lib → test/esempi. Le dipendenze stanno in ~183 s su 225 (81%); il codice di
Kosmos pesa ~42 s di muro, di cui 27 s sono la coda di link/compilazione di esempi e test.

## Top 5 crate per tempo (somma sulle unità)

| Crate | Tempo | Nota |
|---|---|---|
| kosmos | 111,6 s | 16 unità: lib, lib (test), 13 esempi, 2 test; la più lunga, `lib (test)`, 25 s |
| gpui-pre | 27,9 s | un'unità, sul percorso critico |
| gpui-component | 24,8 s | sul percorso critico |
| gpui-base | 20,1 s | sul percorso critico |
| zbus | 19,8 s | due versioni (5.19.0 10,8 s e 6.2.1 9,0 s) |

Seguono read-fonts 18,7 s (due versioni), syn 16,7 s (tre unità), x11rb-protocol 16,7 s.

## Dipendenze compilate più volte (versioni diverse)

Le più costose:

| Crate | Versioni | Costo del duplicato |
|---|---|---|
| zbus | 5.19.0 e 6.2.1 | ~9 s (con zbus_macros 5/6, zvariant, zbus_names, zbus_xml: ~15 s in tutto) |
| read-fonts | 0.41.0 e 0.37.0 | ~9 s (con skrifa 0.44/0.40: ~4,5 s) |
| syn | 3.0.10 e 2.0.119 | ~5,5 s |
| toml_edit | 0.25.19 e 0.22.27 | ~3 s (con toml 1/0.8, toml_datetime, serde_spanned) |
| png | 0.17.16 e 0.18.1 | ~1,2 s |
| itertools | 0.14.0, 0.11.0, 0.13.0 | ~1,5 s ciascuna |
| thiserror(-impl) | 2.0.21 e 1.0.69 | ~1,2 s |
| rand | 0.8.8, 0.9.5, 0.10.3 | ~0,6 s ciascuna |

Altre decine di duplicati da meno di 1 s (sha2, digest, base64, dirs, hashbrown, getrandom, bitflags 1/2, ...). Le
unità doppie con stessa versione (serde_core, proc-macro2, quote, libc, ...) sono la normale doppia compilazione
host/target dei proc-macro in `--all-targets`, non un difetto di feature.

Ipotesi, non verificata: i duplicati vengono dalle dipendenze di gpui-pre/gpui-component e non da Kosmos, e si
risolverebbero solo con un allineamento upstream. Non si è guardato `cargo tree -d` per attribuirli.
Il percorso critico sopra è ricostruito dalla cronologia delle unità, non dal grafo delle dipendenze.

## Conclusione

Il 81% del tempo freddo è nelle dipendenze gpui (percorso critico seriale: gpui-pre → gpui-base → gpui-component), che
non si accorcia da qui; i duplicati (zbus, read-fonts, syn) valgono ~30 s di CPU ma restano fuori dal controllo di
Kosmos. Dove Kosmos può agire è la coda di 27 s dopo la lib (16 unità kosmos, 111 s di CPU): meno binari di esempio/test e
`debug = 0` nel profilo test (RUST-03, RUST-04).

Non provato: build incrementale (a caldo), profilo test con `debug = 0`, effetto di `-j` diverso da 4, attribuzione dei
duplicati con `cargo tree -d`.
