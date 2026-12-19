#!/usr/bin/env python3
"""Fase 0 della ricognizione: licenze per crate ed elementi GPUI di un progetto altrui. Zero token.

    estrai.py <url-git|cartella> [--rev R] [--percorso P] [--nome N] [--out D] [--cache D]

Scrive `FONTE.md` e `catalogo.jsonl` in `docs/ricognizioni/<nome>/` (contratto: docs/ricognizioni/FORMATO.md).
Nei file scritti non compare nessun percorso assoluto.
"""
import argparse, datetime, json, os, re, subprocess, sys

COPIABILI = ("MIT", "APACHE-2.0", "BSD-2-CLAUSE", "BSD-3-CLAUSE", "ISC", "ZLIB", "UNLICENSE", "0BSD")
ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
SKIP_DIRS = {".git", "target", "node_modules", "tests", "benches"}


def classe(licenza):
    """`copiabile` solo se ogni alternativa dell'espressione SPDX è permissiva; il resto è `solo-idea`."""
    if not licenza or licenza.upper() in ("NOASSERTION", "UNKNOWN"):
        return "solo-idea"
    parti = [p.strip(" ()") for p in re.split(r"\s+(?:OR|AND|WITH)\s+|/", licenza, flags=re.I) if p.strip(" ()")]
    return "copiabile" if parti and all(p.upper() in COPIABILI for p in parti) else "solo-idea"


def licenza_da_testo(testo):
    t = " ".join(testo.split()).lower()
    if "gnu affero general public" in t:
        return "AGPL-3.0"
    if "gnu lesser general public" in t:
        return "LGPL"
    if "gnu general public license" in t:
        return "GPL"
    if "mozilla public license" in t:
        return "MPL-2.0"
    if "apache license" in t and "version 2.0" in t:
        return "Apache-2.0"
    if "permission is hereby granted, free of charge" in t:
        return "MIT"
    if "redistribution and use in source and binary forms" in t:
        return "BSD-3-Clause" if "neither the name" in t else "BSD-2-Clause"
    if "permission to use, copy, modify, and/or distribute" in t:
        return "ISC"
    return None


def toml_campo(testo, sezione, campo):
    """Valore di `campo = "x"` dentro `[sezione]`; `{ workspace = true }` / `campo.workspace = true` → 'WORKSPACE'."""
    m = re.search(r"^\[%s\]\s*$(.*?)(?=^\[|\Z)" % re.escape(sezione), testo, re.S | re.M)
    if not m:
        return None
    c = m.group(1)
    v = re.search(r'^\s*%s\s*=\s*"([^"]*)"' % campo, c, re.M)
    if v:
        return v.group(1)
    if re.search(r"^\s*%s(\.workspace\s*=\s*true|\s*=\s*\{\s*workspace\s*=\s*true)" % campo, c, re.M):
        return "WORKSPACE"
    return None


def file_licenza(cartella, radice):
    """Prima licenza trovata in `LICENSE*` della cartella e dei suoi antenati fino alla radice della fonte."""
    d = cartella
    while True:
        for f in sorted(os.listdir(d)):
            if f.upper().startswith(("LICENSE", "LICENCE", "COPYING")) and os.path.isfile(os.path.join(d, f)):
                with open(os.path.join(d, f), encoding="utf-8", errors="replace") as fh:
                    l = licenza_da_testo(fh.read(20000))
                if l:
                    return l, os.path.relpath(os.path.join(d, f), radice)
        if os.path.normpath(d) == os.path.normpath(radice) or d == os.path.dirname(d):
            return None, None
        d = os.path.dirname(d)


def crate_trovati(radice):
    ws = {}
    p = os.path.join(radice, "Cargo.toml")
    if os.path.exists(p):
        with open(p, encoding="utf-8", errors="replace") as f:
            ws = {"license": toml_campo(f.read(), "workspace.package", "license")}
    out = []
    for d, ds, fs in os.walk(radice):
        ds[:] = [x for x in ds if x not in SKIP_DIRS]
        if "Cargo.toml" not in fs:
            continue
        with open(os.path.join(d, "Cargo.toml"), encoding="utf-8", errors="replace") as f:
            t = f.read()
        nome = toml_campo(t, "package", "name")
        if not nome:
            continue
        lic = toml_campo(t, "package", "license")
        if lic == "WORKSPACE":
            lic = ws.get("license")
        origine = "Cargo.toml"
        if not lic:
            lic, f = file_licenza(d, radice)
            origine = f or "assente"
        out.append({"crate": nome, "dir": os.path.relpath(d, radice), "licenza": lic or "NOASSERTION",
                    "classe": classe(lic), "origine": origine})
    return sorted(out, key=lambda c: len(c["dir"]), reverse=True)


def crate_di(file_rel, crate):
    for c in crate:
        if c["dir"] == "." or file_rel == c["dir"] or file_rel.startswith(c["dir"] + os.sep):
            return c
    return {"crate": "?", "licenza": "NOASSERTION", "classe": "solo-idea"}


def pulisci(riga):
    riga = re.sub(r'"(\\.|[^"\\])*"', '""', riga)
    return re.sub(r"//.*", "", riga)


def fine_blocco(L, i):
    """Indice dell'ultima riga del blocco che si apre alla riga i (parentesi graffe, commenti e stringhe ignorati)."""
    prof, visto = 0, False
    for k in range(i, len(L)):
        r = pulisci(L[k])
        prof += r.count("{") - r.count("}")
        visto = visto or "{" in r
        if visto and prof <= 0:
            return k
        if not visto and r.rstrip().endswith(";"):
            return k
    return len(L) - 1


def doc_sopra(L, i):
    j = i - 1
    while j >= 0 and L[j].strip().startswith(("#[", "///", "#![")):
        j -= 1
    for k in range(j + 1, i):
        if L[k].strip().startswith("///"):
            return L[k].strip()[3:].strip()
    return ""


STRUCT = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?struct\s+(\w+)")
TRAIT = re.compile(r"^\s*pub(?:\([^)]*\))?\s+trait\s+(\w+)")
IMPL = re.compile(r"^\s*impl(?:<[^>]*>)?\s+(?:(?:gpui::)?(RenderOnce|Render|Element)\s+for\s+(\w+)|(\w+)\s*(?:<[^>]*>)?\s*(?:where.*)?\{?\s*$)")
BUILDER = re.compile(r"^\s*pub\s+fn\s+(\w+)(?:<[^>]*>)?\s*\(\s*mut\s+self\b")
BUILDER_SELF = re.compile(r"^\s*pub\s+fn\s+(\w+)(?:<[^>]*>)?\s*\(\s*self\b.*->\s*Self")
ACTIONS = re.compile(r"\bactions!\s*\(\s*[\w:]+\s*,\s*\[([^\]]*)\]", re.S)
GENERE = {"RenderOnce": "render_once", "Render": "render", "Element": "element"}
PRIO = ["render_once", "render", "element", "derive", "builder"]


def analizza_file(path, rel):
    with open(path, encoding="utf-8", errors="replace") as f:
        L = f.read().split("\n")
    el = {}  # nome -> dict
    test = set()  # righe dei moduli `#[cfg(test)]`: fixture e harness non sono elementi della fonte
    for i, l in enumerate(L):
        if l.strip().startswith("#[cfg(test)]"):
            j = i + 1
            while j < len(L) and L[j].strip().startswith("#["):
                j += 1
            if j < len(L) and re.match(r"\s*(pub\s+)?mod\s+\w+\s*\{", L[j]):
                test.update(range(i, fine_blocco(L, j) + 1))

    def get(n, riga):
        return el.setdefault(n, {"nome": n, "generi": set(), "riga": riga, "fine": riga, "builder": [], "trait": [],
                                 "def": None, "doc": ""})
    for i, l in enumerate(L):
        if i in test:
            continue
        m = STRUCT.match(l)
        if m:
            n = m.group(1)
            e = get(n, i + 1)
            e["def"] = i + 1
            e["riga"] = i + 1
            e["fine"] = max(e["fine"], fine_blocco(L, i) + 1)
            e["doc"] = e["doc"] or doc_sopra(L, i)
            j = i - 1
            while j >= 0 and L[j].strip().startswith(("#[", "///")):
                if re.search(r"derive\([^)]*\bIntoElement\b", L[j]):
                    e["generi"].add("derive")
                j -= 1
            continue
        m = TRAIT.match(l)
        if m:
            e = get(m.group(1), i + 1)
            e["generi"].add("trait")
            e["def"] = i + 1
            e["fine"] = max(e["fine"], fine_blocco(L, i) + 1)
            e["doc"] = e["doc"] or doc_sopra(L, i)
            continue
        m = IMPL.match(l)
        if m:
            tr, n1, n2 = m.groups()
            n = n1 or n2
            if not n:
                continue
            fine = fine_blocco(L, i)
            if tr:
                e = get(n, i + 1)
                e["generi"].add(GENERE[tr])
                e["trait"].append(tr)
            else:
                e = get(n, i + 1)
                for k in range(i + 1, fine + 1):
                    b = BUILDER.match(L[k]) or BUILDER_SELF.match(L[k])
                    if b and b.group(1) not in e["builder"]:
                        e["builder"].append(b.group(1))
            e["fine"] = max(e["fine"], fine + 1)
    testo = "\n".join(L)
    azioni = []
    for m in ACTIONS.finditer(testo):
        riga = testo[:m.start()].count("\n") + 1
        if riga - 1 in test:
            continue
        for n in re.findall(r"\b([A-Z]\w*)\b", re.sub(r"//.*", "", m.group(1))):
            azioni.append({"nome": n, "genere": "azione", "riga": riga, "righe": 1, "builder": [], "trait": [], "doc": ""})
    out = []
    for e in el.values():
        generi = set(e["generi"])
        if not generi and e["builder"] and e["def"]:
            generi.add("builder")
        if not generi:
            continue
        if not (generi & {"trait"}) and e["def"] is None and not (generi & set(GENERE.values())):
            continue
        g = next((x for x in PRIO if x in generi), "trait")
        if "trait" in generi and not (generi & set(PRIO)):
            g = "trait"
        out.append({"nome": e["nome"], "genere": g, "riga": e["riga"], "righe": e["fine"] - e["riga"] + 1,
                    "builder": e["builder"], "trait": e["trait"], "doc": e["doc"]})
    return out + azioni, len(L)


def estrai(radice, percorso=""):
    """`percorso`: una sottocartella o più, separate da virgola; `tests` e `benches` non si visitano."""
    basi = [os.path.join(radice, p) for p in percorso.split(",") if p] or [radice]
    crate = crate_trovati(radice)
    elementi, righe_rust = [], 0
    for base in basi:
        for d, ds, fs in os.walk(base):
            ds[:] = sorted(x for x in ds if x not in SKIP_DIRS)
            for f in sorted(fs):
                if not f.endswith(".rs") or f.endswith(("_tests.rs", "_test.rs")) or f == "tests.rs":
                    continue
                p = os.path.join(d, f)
                rel = os.path.relpath(p, radice)
                els, n = analizza_file(p, rel)
                righe_rust += n
                c = crate_di(rel, crate)
                for e in els:
                    elementi.append({"nome": e["nome"], "genere": e["genere"], "crate": c["crate"], "file": rel,
                                     "riga": e["riga"], "righe": e["righe"], "builder": e["builder"], "trait": e["trait"],
                                     "licenza": c["licenza"], "classe": c["classe"], "doc": e["doc"]})
    return crate, elementi, righe_rust


def prepara(fonte, rev, cache, nome):
    if os.path.isdir(fonte):
        return os.path.abspath(fonte), "locale", None
    dest = os.path.join(cache, "%s@%s" % (nome, rev or "HEAD"))
    if not os.path.isdir(os.path.join(dest, ".git")):
        os.makedirs(dest, exist_ok=True)
        run = lambda *a: subprocess.run(["git", "-C", dest, *a], check=True, capture_output=True)
        run("init", "-q")
        run("remote", "add", "origin", fonte)
        try:
            run("fetch", "-q", "--depth", "1", "origin", rev or "HEAD")
            run("checkout", "-q", "FETCH_HEAD")
        except subprocess.CalledProcessError:  # sha abbreviato: il server non lo risolve, serve la storia
            run("fetch", "-q", "origin")
            run("checkout", "-q", rev)
    sha = subprocess.run(["git", "-C", dest, "rev-parse", "--short=12", "HEAD"], capture_output=True, text=True).stdout.strip()
    return dest, sha, fonte


def scrivi(out, nome, fonte_url, sha, percorso, crate, elementi, righe_rust, data):
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(out, "catalogo.jsonl"), "w", encoding="utf-8") as f:
        for e in elementi:
            f.write(json.dumps(e, ensure_ascii=False) + "\n")
    usati = {e["crate"] for e in elementi}
    righe = ["# Fonte: %s" % nome, "",
             "- url: %s" % (fonte_url or "cartella locale"), "- rev: %s" % sha, "- data: %s" % data,
             "- percorso analizzato: %s" % (percorso or "."), "- righe Rust: %d" % righe_rust,
             "- elementi: %d" % len(elementi), "",
             "| crate | licenza | classe | da dove | elementi |", "|---|---|---|---|---|"]
    for c in sorted(crate, key=lambda c: c["crate"]):
        n = sum(1 for e in elementi if e["crate"] == c["crate"])
        if c["crate"] in usati or not percorso:
            righe.append("| %s | %s | %s | %s | %d |" % (c["crate"], c["licenza"], c["classe"], c["origine"], n))
    with open(os.path.join(out, "FONTE.md"), "w", encoding="utf-8") as f:
        f.write("\n".join(righe) + "\n")


def nome_di(fonte, nome=None):
    return nome or re.sub(r"\W+", "-", os.path.basename(fonte.rstrip("/")).removesuffix(".git")).strip("-")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("fonte")
    ap.add_argument("--rev")
    ap.add_argument("--percorso", default="", help="una o più sottocartelle separate da virgola")
    ap.add_argument("--nome")
    ap.add_argument("--out")
    ap.add_argument("--cache", default=os.path.expanduser("~/.cache/kosmos-ricognizione"))
    a = ap.parse_args()
    nome = nome_di(a.fonte, a.nome)
    radice, sha, url = prepara(a.fonte, a.rev, a.cache, nome)
    crate, elementi, n = estrai(radice, a.percorso)
    out = a.out or os.path.join(ROOT, "docs", "ricognizioni", nome)
    scrivi(out, nome, url, sha, a.percorso, crate, elementi, n, datetime.date.today().isoformat())
    print("%s: %d elementi, %d righe Rust, %d crate (%s)" % (nome, len(elementi), n, len(crate), sha))


if __name__ == "__main__":
    main()
