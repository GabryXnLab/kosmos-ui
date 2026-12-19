#!/usr/bin/env python3
"""Barriera di licenza sul codice: esce 1 se un file di Kosmos condivide 12+ token consecutivi con una fonte `solo-idea`.

    somiglianza.py <file-kosmos|cartella> <cartella-fonte> [--n 12]

Token: commenti tolti, minuscole, parole e simboli. Un parametro di tipo o un `use` comune non arriva a 12.
"""
import argparse, os, re, sys

N = 12
TOKEN = re.compile(r"[A-Za-z_]\w*|\d+|[^\s\w]")


def tokens(testo, rust=True):
    if rust:
        testo = re.sub(r"/\*.*?\*/", " ", testo, flags=re.S)
        testo = re.sub(r"//[^\n]*", " ", testo)
    return [t.lower() for t in TOKEN.findall(testo)]


def ngrammi(toks, n=N):
    return {tuple(toks[i:i + n]) for i in range(len(toks) - n + 1)}


def file_rs(p):
    if os.path.isfile(p):
        yield p
        return
    for d, ds, fs in os.walk(p):
        ds[:] = [x for x in ds if x not in (".git", "target")]
        for f in sorted(fs):
            if f.endswith(".rs"):
                yield os.path.join(d, f)


def indice_fonte(cartella, n=N, solo=None):
    """Insieme dei n-grammi di tutti i `.rs` della fonte (o solo dei file in `solo`, relativi alla cartella)."""
    out = set()
    for p in file_rs(cartella):
        if solo is not None and os.path.relpath(p, cartella) not in solo:
            continue
        out |= ngrammi(tokens(open(p, encoding="utf-8", errors="replace").read()), n)
    return out


def trova(testo, fonte, n=N, rust=True):
    """Righe (1-based) del testo che aprono un n-gramma presente nella fonte."""
    righe, toks = [], []
    for num, l in enumerate(testo.split("\n"), 1):
        for t in tokens(l, rust):
            toks.append(t)
            righe.append(num)
    return sorted({righe[i] for i in range(len(toks) - n + 1) if tuple(toks[i:i + n]) in fonte})


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("kosmos")
    ap.add_argument("fonte")
    ap.add_argument("--n", type=int, default=N)
    a = ap.parse_args()
    fonte = indice_fonte(a.fonte, a.n)
    cattivo = False
    for p in file_rs(a.kosmos):
        r = trova(open(p, encoding="utf-8").read(), fonte, a.n)
        if r:
            cattivo = True
            print("%s: %d+ token uguali alla fonte alle righe %s" % (os.path.relpath(p), a.n, ", ".join(map(str, r[:10]))))
    sys.exit(1 if cattivo else 0)


if __name__ == "__main__":
    main()
