#!/usr/bin/env python3
"""Barriera di licenza sugli esiti: nessun codice da fonti `solo-idea` in una ricognizione.

    barriera.py <docs/ricognizioni/<nome>> [--fonte <cartella-sorgente>]

Se `catalogo.jsonl` ha elementi `solo-idea`, ogni scheda, `metodologie.md` e `PROPOSTE.md` deve avere: nessun blocco di
codice (solo json/toml/text/mermaid), nessun percorso assoluto, nessuna sequenza di 12+ token uguale ai `.rs` della
fonte. La fonte si cerca in `~/.cache/kosmos-ricognizione/<nome>@<rev>` (nome e rev da FONTE.md) o con `--fonte`.
Esce 1 con l'elenco delle violazioni.
"""
import argparse, glob, json, os, re, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import somiglianza

PERMESSI = {"json", "toml", "text", "mermaid", "console", "bash", "sh"}
FENCE = re.compile(r"^(\s*)(`{3,}|~{3,})\s*([\w+-]*)", re.M)
ASSOLUTO = re.compile(r"(?:^|[\s`(\"'])(/home/|/Users/|~/|\$HOME/|/tmp/)")


def blocchi_vietati(testo):
    """[(riga, linguaggio)] dei blocchi recintati con un linguaggio non ammesso (anche senza linguaggio)."""
    out, aperto = [], None
    for num, l in enumerate(testo.split("\n"), 1):
        m = FENCE.match(l)
        if not m:
            continue
        if aperto is None:
            aperto = m.group(2)[0]
            if m.group(3).lower() not in PERMESSI:
                out.append((num, m.group(3) or "senza linguaggio"))
        elif m.group(2)[0] == aperto and not m.group(3):
            aperto = None
    return out


def fonte_da(cartella, forzata):
    if forzata:
        return forzata
    t = open(os.path.join(cartella, "FONTE.md"), encoding="utf-8").read()
    nome = re.search(r"^# Fonte: (.+)$", t, re.M).group(1).strip()
    rev = re.search(r"^- rev: (\S+)", t, re.M).group(1)
    base = os.path.expanduser("~/.cache/kosmos-ricognizione/%s@" % nome)
    # estrai.py chiama la cache col rev richiesto (HEAD se assente), FONTE.md ha lo sha
    return base + rev if os.path.isdir(base + rev) else base + "HEAD"


def controlla(cartella, fonte_dir=None):
    cat = os.path.join(cartella, "catalogo.jsonl")
    el = [json.loads(l) for l in open(cat, encoding="utf-8")] if os.path.exists(cat) else []
    solo = {e["file"] for e in el if e["classe"] == "solo-idea"}
    errori = []
    scritti = sorted(glob.glob(os.path.join(cartella, "schede", "*.md"))) + \
        [p for p in (os.path.join(cartella, "metodologie.md"), os.path.join(cartella, "PROPOSTE.md")) if os.path.exists(p)]
    for p in scritti:
        t = open(p, encoding="utf-8").read()
        nome = os.path.relpath(p, cartella)
        for i, l in enumerate(t.split("\n"), 1):
            if ASSOLUTO.search(l):
                errori.append("%s:%d percorso assoluto o di home" % (nome, i))
    if not solo:
        return errori
    fonte = None
    d = fonte_da(cartella, fonte_dir)
    if not os.path.isdir(d):
        return errori + ["fonte non trovata per il controllo dei token: %s (usa --fonte)" % os.path.basename(d)]
    fonte = somiglianza.indice_fonte(d, solo=solo)
    for p in scritti:
        t = open(p, encoding="utf-8").read()
        nome = os.path.relpath(p, cartella)
        errori += ["%s:%d blocco di codice (%s) in un esito con fonte solo-idea" % (nome, n, lg) for n, lg in blocchi_vietati(t)]
        errori += ["%s:%d 12+ token uguali alla fonte solo-idea" % (nome, n) for n in somiglianza.trova(t, fonte, rust=False)]
    return errori


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("cartella")
    ap.add_argument("--fonte")
    a = ap.parse_args()
    err = controlla(a.cartella, a.fonte)
    for e in err:
        print(e)
    if not err:
        print("barriera: %s pulita" % a.cartella)
    sys.exit(1 if err else 0)


if __name__ == "__main__":
    main()
