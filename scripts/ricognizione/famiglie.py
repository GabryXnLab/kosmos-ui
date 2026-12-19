#!/usr/bin/env python3
"""Fase 2a senza modello: raggruppa i `mancante` di confronto.json in famiglie (cartella o file del modulo).

    famiglie.py <docs/ricognizioni/<nome>> [--fonte <cartella-sorgente>] [--max 25] [--min-righe 8]

Scrive `famiglie.json`: [{famiglia, elementi[], file_riga[], righe, domanda, dipendenze_interne[]}] ordinato per domanda
e poi per righe. `righe` unisce gli intervalli sovrapposti (un tipo annidato non conta due volte). Harness, storie e test
sono scartati per nome.
"""
import argparse, json, os, re, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import barriera, confronta

RUMORE = re.compile(r"(Harness|Story|Stories|Test|Mock|Fixture)")


def chiave(file):
    """crates/<crate>/src/<dir|file>/… → '<crate>/<dir|file senza .rs>'."""
    p = file.split("/")
    if len(p) >= 4 and p[2] == "src":
        return "%s/%s" % (p[1], re.sub(r"\.rs$", "", p[3]))
    return "/".join(p[:2])


def unione(intervalli):
    tot, fine = 0, 0
    for a, b in sorted(intervalli):
        a = max(a, fine + 1)
        if b >= a:
            tot += b - a + 1
            fine = b
    return tot


def domanda_modulo(chiave_, righe):
    """Righe «manca» e titoli di richieste che nominano il modulo (`virtual_list` ~ «virtual list»), maiuscole libere."""
    mod = chiave_.split("/", 1)[1]
    pat = re.compile(r"\b%s\b" % r"[\s_-]?".join(map(re.escape, mod.split("_"))), re.I)
    return [s for s, t in righe if pat.search(t)]


def famiglie(elementi, usi, minimo=8, massimo=25, righe_app=()):
    gruppi = {}
    for e in elementi:
        if e["esito"] != "mancante" or RUMORE.search(e["nome"]) or "/story" in e["file"]:
            continue
        gruppi.setdefault(chiave(e["file"]), []).append(e)
    out = []
    for k, es in gruppi.items():
        per_file = {}
        for e in es:
            per_file.setdefault(e["file"], []).append((e["riga"], e["riga"] + e["righe"] - 1))
        righe = sum(unione(v) for v in per_file.values())
        if righe < minimo:
            continue
        dom = sorted({d for e in es for d in e["domanda"]} | set(domanda_modulo(k, righe_app)))
        out.append({"famiglia": k, "elementi": sorted({e["nome"] for e in es}),
                    "file_riga": sorted({"%s:%d" % (e["file"], e["riga"]) for e in es})[:12],
                    "righe": righe, "domanda": len(dom), "dipendenze_interne": usi.get(k, [])})
    out.sort(key=lambda f: (-f["domanda"], -f["righe"], f["famiglia"]))
    return out[:massimo]


def dipendenze(fonte, chiavi):
    usi = {}
    for k in chiavi:
        crate, mod = k.split("/", 1)
        base = os.path.join(fonte, "crates", crate, "src")
        trovate = set()
        for cand in (os.path.join(base, mod), os.path.join(base, mod + ".rs")):
            if os.path.isdir(cand):
                files = [os.path.join(d, f) for d, _, fs in os.walk(cand) for f in fs if f.endswith(".rs")]
            elif os.path.isfile(cand):
                files = [cand]
            else:
                continue
            for p in files:
                for m in re.findall(r"use crate::(\w+)", open(p, encoding="utf-8", errors="replace").read()):
                    trovate.add("%s/%s" % (crate, m))
        usi[k] = sorted(trovate - {k})[:10]
    return usi


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("cartella")
    ap.add_argument("--fonte")
    ap.add_argument("--max", type=int, default=25)
    ap.add_argument("--min-righe", type=int, default=8)
    a = ap.parse_args()
    el = json.load(open(os.path.join(a.cartella, "confronto.json"), encoding="utf-8"))["elementi"]
    chiavi = {chiave(e["file"]) for e in el if e["esito"] == "mancante"}
    d = barriera.fonte_da(a.cartella, a.fonte)
    usi = dipendenze(d, chiavi) if os.path.isdir(d) else {}
    apps = [(n, os.path.expanduser("~/repos/" + n)) for n in confronta.APP_DEFAULT if os.path.isdir(os.path.expanduser("~/repos/" + n))]
    out = famiglie(el, usi, a.min_righe, a.max, confronta.righe_domanda(apps, os.path.join(confronta.ROOT, "richieste")))
    with open(os.path.join(a.cartella, "famiglie.json"), "w", encoding="utf-8") as f:
        json.dump(out, f, ensure_ascii=False, indent=1)
        f.write("\n")
    print("%d famiglie" % len(out))
    for f in out[:12]:
        print("%-28s %5d righe, domanda %d, %d elementi" % (f["famiglia"], f["righe"], f["domanda"], len(f["elementi"])))


if __name__ == "__main__":
    main()
