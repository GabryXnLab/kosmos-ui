#!/usr/bin/env python3
"""Vigilanza delle fonti di docs/ricognizioni/fonti.toml: fasi 0 sull'ultima rev, DELTA senza LLM.

    vigila.py [--fonte NOME] [--rev R] [--out D]

Per ogni fonte rifà `estrai` (clone superficiale in una cache temporanea, tolta alla fine) e confronta il catalogo con
`docs/ricognizioni/<caso>/catalogo.jsonl`: elementi nuovi o tolti, licenze cambiate. Scrive `DELTA.md` (default:
`docs/ricognizioni/DELTA.md`). Un caso senza riferimento lo crea (sola scrittura del catalogo, nessun DELTA).
"""
import argparse, datetime, json, os, re, shutil, sys, tempfile
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import estrai as E

RIC = os.path.join(E.ROOT, "docs", "ricognizioni")


def fonti(path):
    out, cur = [], None
    for riga in open(path, encoding="utf-8"):
        riga = riga.split("#", 1)[0].strip() if not riga.lstrip().startswith('url') else riga.strip()
        if riga == "[[fonte]]":
            cur = {}
            out.append(cur)
        elif cur is not None and "=" in riga:
            k, v = riga.split("=", 1)
            cur[k.strip()] = v.strip().strip('"')
    return out


def carica(cartella):
    p = os.path.join(cartella, "catalogo.jsonl")
    if not os.path.exists(p):
        return None
    return {(e["crate"], e["nome"]): e for e in map(json.loads, open(p, encoding="utf-8"))}


def rev_di(cartella):
    t = open(os.path.join(cartella, "FONTE.md"), encoding="utf-8").read()
    return re.search(r"^- rev: (\S+)", t, re.M).group(1)


def delta(vecchio, nuovo):
    nuovi = sorted(k for k in nuovo if k not in vecchio)
    tolti = sorted(k for k in vecchio if k not in nuovo)
    lic = sorted((k, vecchio[k]["licenza"], nuovo[k]["licenza"]) for k in nuovo
                 if k in vecchio and vecchio[k]["licenza"] != nuovo[k]["licenza"])
    return nuovi, tolti, lic


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--fonte")
    ap.add_argument("--rev", help="rev da confrontare (default: ultima); utile per la prova a rev fissa")
    ap.add_argument("--out", default=os.path.join(RIC, "DELTA.md"))
    a = ap.parse_args()
    righe = ["# DELTA delle fonti", "", "Generato il %s da `scripts/ricognizione/vigila.sh` (nessun LLM)." % datetime.date.today().isoformat(), ""]
    cambiate = 0
    for f in fonti(os.path.join(RIC, "fonti.toml")):
        if a.fonte and f["nome"] != a.fonte:
            continue
        cartella = os.path.join(RIC, f.get("caso") or f["nome"])
        vecchio = carica(cartella)
        cache = tempfile.mkdtemp(prefix="kosmos-vigila-")
        try:
            radice, sha, _ = E.prepara(f["url"], a.rev, cache, f["nome"])
            crate, elementi, _n = E.estrai(radice, f.get("percorso", ""))
        finally:
            shutil.rmtree(cache, ignore_errors=True)
        nuovo = {(e["crate"], e["nome"]): e for e in elementi}
        if vecchio is None:
            E.scrivi(cartella, f["nome"], f["url"], sha, f.get("percorso", ""), crate, elementi, _n, datetime.date.today().isoformat())
            righe += ["## %s" % f["nome"], "", "Nessun riferimento: creato a %s (%d elementi)." % (sha, len(nuovo)), ""]
            continue
        vrev = rev_di(cartella)
        n, t, l = delta(vecchio, nuovo)
        righe += ["## %s" % f["nome"], "", "Riferimento %s → ultima %s: nuovi %d, tolti %d, licenze cambiate %d." % (vrev, sha, len(n), len(t), len(l)), ""]
        righe += ["- nuovo: %s (%s)" % (k[1], k[0]) for k in n] + ["- tolto: %s (%s)" % (k[1], k[0]) for k in t]
        righe += ["- licenza: %s (%s): %s → %s" % (k[1], k[0], x, y) for k, x, y in l]
        if n or t or l:
            cambiate += 1
            righe.append("")
    open(a.out, "w", encoding="utf-8").write("\n".join(righe).rstrip() + "\n")
    print("DELTA: %d fonti con differenze (%s)" % (cambiate, os.path.relpath(a.out, E.ROOT) if a.out.startswith(E.ROOT) else "fuori repo"))


if __name__ == "__main__":
    main()
