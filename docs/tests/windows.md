# Prove su Windows vero

PC fisico con Windows 10 LTSC 1809, 2026-12-23, `x86_64-pc-windows-gnu` compilato su un altro PC Linux.

Commit d4c7b05e, solo `-p kosmos`: **972 verdi, 2 rossi, 4 ignorati**; nessun test escluso.

Rossi d'ambiente (`python3` assente sul PC, «program not found»): `tests/it/alias.rs:37`, `tests/it/catalogo_guard.rs:13`.

Non provato: resa grafica, finestre e gli altri crate.
