#!/usr/bin/env python3
"""Fase 1 della ricognizione: confronto del catalogo straniero con Kosmos e con i tipi di gpui-kit che Kosmos eredita.

    confronta.py <fonte|nome> [--nome N] [--dir D] [--app nome=cartella …] [--richieste D] [--indice F] [--base D …]

Legge `<dir>/catalogo.jsonl` (scritto da estrai.py), scrive `confronto.json` e `confronto.md`. Zero token.
Esiti: `in-kosmos`, `in-base` (tipo di gpui-kit 0.11 che Kosmos già eredita), `mancante`, `solo-kosmos` (nell'elenco a parte).
"""
import argparse, glob, json, os, re, sys, tomllib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import estrai

ROOT = estrai.ROOT
APP_DEFAULT = ["athena", "Riftgate", "iris", "atlas"]
GENERI_CONFRONTO = {"render_once", "render", "element", "derive", "trait", "builder"}


def parole(nome):
    return [p.lower() for p in re.findall(r"[A-Z]+(?![a-z])|[A-Z]?[a-z0-9]+", nome)]


def carica_gruppi(path=None):
    with open(path or os.path.join(os.path.dirname(os.path.abspath(__file__)), "sinonimi.toml"), "rb") as f:
        return tomllib.load(f)["gruppi"]


def leggi_indice(path):
    out = {}
    for l in open(path, encoding="utf-8"):
        m = re.match(r"^(\w+) (S|E|T|ty|re)\b", l)
        if m:
            out[m.group(1)] = m.group(2)
    return out


def nomi_base(dirs):
    nomi = set()
    for d in dirs:
        _, el, _ = estrai.estrai(d, "src")
        nomi |= {e["nome"] for e in el if e["genere"] in GENERI_CONFRONTO}
    return nomi


def base_registro():
    """Crate di gpui-kit 0.11.0 che Kosmos eredita, dal registry di cargo (gpui-base compreso: ha DockArea, VirtualList…)."""
    out = []
    for c in ("gpui-component", "gpui-base", "gpui-kit"):
        out += glob.glob(os.path.expanduser("~/.cargo/registry/src/*/%s-0.11.0" % c))
    return out


def insieme(nome, gruppi):
    mappa = {m: g[0] for g in gruppi for m in g}
    return frozenset(mappa.get(p, p) for p in parole(nome))


def trova(nome, candidati, gruppi):
    """(simbolo, via) fra i candidati: prima il nome esatto, poi quello canonico (sinonimi)."""
    if nome in candidati:
        return nome, "nome"
    c = insieme(nome, gruppi)
    for k in sorted(candidati):
        if insieme(k, gruppi) == c:
            return k, "sinonimo"
    return None, None


def righe_domanda(radici_app, richieste):
    """[(sigla, testo)]: righe «manca» degli handoff delle app e titoli delle richieste."""
    out = []
    for app, d in radici_app:
        for p in sorted(glob.glob(os.path.join(d, "handoff", "**", "*.md"), recursive=True)):
            for i, l in enumerate(open(p, encoding="utf-8", errors="replace"), 1):
                if re.search(r"\bmanca\b", l, re.I):
                    out.append(("%s/%s:%d" % (app, os.path.relpath(p, d), i), l))
    for p in sorted(glob.glob(os.path.join(richieste, "*.md"))):
        t = next((l for l in open(p, encoding="utf-8") if l.startswith("# ")), "")
        out.append(("richieste/%s:1" % os.path.basename(p), t))
    return out


def domanda(nome, righe):
    ps = parole(nome)
    pat = [re.compile(r"\b%s\b" % re.escape(nome))]  # maiuscole rispettate: «Chat» non è «chat»
    if len(ps) > 1:
        pat.append(re.compile(r"\b%s\b" % r"[\s_-]?".join(map(re.escape, ps)), re.I))
    return [s for s, t in righe if any(p.search(t) for p in pat)]


def confronta(elementi, kosmos, base, gruppi, righe):
    res, usati = [], set()
    for e in elementi:
        if e["genere"] not in GENERI_CONFRONTO:
            continue
        k, via = trova(e["nome"], set(kosmos), gruppi)
        if k:
            ins = insieme(e["nome"], gruppi)
            anche = sorted(x for x in kosmos if x != k and insieme(x, gruppi) == ins)
            esito, corr = "in-kosmos", {"simbolo": k, "via": via, "anche": anche}
            usati.add(k)
            usati.update(anche)
        else:
            b, via = trova(e["nome"], base, gruppi)
            esito, corr = ("in-base", {"simbolo": b, "via": via}) if b else ("mancante", None)
        d = domanda(e["nome"], righe) if esito == "mancante" else []
        res.append({"nome": e["nome"], "genere": e["genere"], "file": e["file"], "riga": e["riga"], "righe": e["righe"],
                    "classe": e["classe"], "esito": esito, "corrispondenza": corr, "domanda": d})
    res.sort(key=lambda r: (-len(r["domanda"]), {"mancante": 0, "in-base": 1, "in-kosmos": 2}[r["esito"]], r["nome"]))
    solo = sorted(n for n, t in kosmos.items() if t in ("S", "T") and n not in usati)
    return res, solo


def scrivi(out, nome, res, solo):
    conta = {}
    for r in res:
        conta[r["esito"]] = conta.get(r["esito"], 0) + 1
    conta["solo-kosmos"] = len(solo)
    with open(os.path.join(out, "confronto.json"), "w", encoding="utf-8") as f:
        json.dump({"fonte": nome, "conteggi": conta, "elementi": res, "solo_kosmos": solo}, f, ensure_ascii=False, indent=1)
        f.write("\n")
    righe = ["# Confronto: %s" % nome, "",
             "Esiti: " + ", ".join("%s %d" % (k, v) for k, v in sorted(conta.items())), "",
             "| elemento | genere | file:riga | classe | esito | corrisponde a | domanda delle app |", "|---|---|---|---|---|---|---|"]
    for r in res:
        c = r["corrispondenza"]
        righe.append("| %s | %s | %s:%d | %s | %s | %s | %s |" % (
            r["nome"], r["genere"], r["file"], r["riga"], r["classe"], r["esito"],
            ("%s (%s)%s" % (c["simbolo"], c["via"], (" ~ " + ", ".join(c["anche"])) if c.get("anche") else "")) if c else "—", "; ".join(r["domanda"]) or "—"))
    open(os.path.join(out, "confronto.md"), "w", encoding="utf-8").write("\n".join(righe) + "\n")
    return conta


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("fonte")
    ap.add_argument("--nome")
    ap.add_argument("--dir")
    ap.add_argument("--rev")
    ap.add_argument("--percorso")
    ap.add_argument("--app", action="append")
    ap.add_argument("--richieste", default=os.path.join(ROOT, "richieste"))
    ap.add_argument("--indice", default=os.path.join(ROOT, "docs/catalogo/INDICE.md"))
    ap.add_argument("--base", action="append")
    a = ap.parse_args()
    nome = estrai.nome_di(a.fonte, a.nome) if (a.nome or os.sep in a.fonte or ":" in a.fonte) else a.fonte
    out = a.dir or os.path.join(ROOT, "docs", "ricognizioni", nome)
    elementi = [json.loads(l) for l in open(os.path.join(out, "catalogo.jsonl"), encoding="utf-8")]
    if a.base:
        base_dirs = a.base
    else:
        base_dirs = base_registro()
    apps = [tuple(x.split("=", 1)) for x in a.app] if a.app else \
        [(n, os.path.expanduser("~/repos/" + n)) for n in APP_DEFAULT if os.path.isdir(os.path.expanduser("~/repos/" + n))]
    res, solo = confronta(elementi, leggi_indice(a.indice), nomi_base(base_dirs), carica_gruppi(), righe_domanda(apps, a.richieste))
    conta = scrivi(out, nome, res, solo)
    print("%s: %s" % (nome, ", ".join("%s %d" % kv for kv in sorted(conta.items()))))


if __name__ == "__main__":
    main()
