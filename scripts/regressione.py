#!/usr/bin/env python3
"""Aiuti di scripts/regressione.sh: elenco delle pagine della vetrina e confronto con la baseline.

  regressione.py pagine                       stampa «indice slug» per ogni pagina di pagine.rs::all
  regressione.py confronta <baseline> <cattura> <tavole> <soglia%> [--aggiorna]
      per ogni PNG di <cattura> conta i pixel con distanza colore > 0,05 (YIQ come fedelta.py) contro <baseline>;
      oltre <soglia%> scrive la tavola prima | dopo | differenze in <tavole> e conta la pagina come cambiata;
      con --aggiorna copia le catture nella baseline (PNG ricompresso senza perdita). Esce 1 se ci sono cambiate o nuove.
"""
import os, re, sys, unicodedata
import numpy as np
from PIL import Image

AQUI = os.path.dirname(os.path.abspath(__file__))
PIXEL_SOGLIA = 0.05  # come scripts/fedelta.py nel confronto fra due catture (S-02)


def slug(t):
    t = unicodedata.normalize("NFKD", t).encode("ascii", "ignore").decode().lower()
    return re.sub(r"[^a-z0-9]+", "-", t).strip("-")


def pagine():
    src = open(os.path.join(AQUI, "../crates/kosmos/examples/vetrina/pagine.rs"), encoding="utf-8").read()
    corpo = src[src.index("pub fn all("):]
    return [f"{i:02d}-{slug(t)}" for i, t in enumerate(re.findall(r'Page \{ title: "([^"]+)"', corpo))]


def yiq(a, b):
    d = a.astype(np.float64) - b.astype(np.float64)
    y = d @ (0.29889531, 0.58662247, 0.11448223)
    i = d @ (0.59597799, -0.27417610, -0.32180189)
    q = d @ (0.21147017, -0.52261711, 0.31114694)
    return (0.5053 * y * y + 0.299 * i * i + 0.1957 * q * q) / 35215


def confronta(base, cat, tavole, soglia, aggiorna):
    import importlib.util
    spec = importlib.util.spec_from_file_location("fedelta", os.path.join(AQUI, "fedelta.py"))
    fed = importlib.util.module_from_spec(spec); spec.loader.exec_module(fed)
    cambiate = nuove = 0
    for nome in sorted(os.listdir(cat)):
        if not nome.endswith(".png"):
            continue
        nuova = Image.open(os.path.join(cat, nome)).convert("RGB")
        dest = os.path.join(base, nome)
        if aggiorna:
            os.makedirs(base, exist_ok=True)
            nuova.save(dest, optimize=True)
            continue
        if not os.path.exists(dest):
            print(f"NUOVA   {os.path.basename(base)}/{nome} (manca nella baseline)"); nuove += 1
            continue
        vecchia = Image.open(dest).convert("RGB")
        if vecchia.size != nuova.size:
            print(f"CAMBIATA {os.path.basename(base)}/{nome}: dimensioni {vecchia.size} -> {nuova.size}"); cambiate += 1
            continue
        n = int((yiq(np.asarray(vecchia), np.asarray(nuova)) > PIXEL_SOGLIA ** 2).sum())
        pct = 100 * n / (nuova.width * nuova.height)
        if pct > soglia:
            cambiate += 1
            tav = os.path.join(tavole, os.path.basename(base), nome)
            os.makedirs(os.path.dirname(tav), exist_ok=True)
            vecchia.save(os.path.join(tavole, "_prima.png"))
            fed_main(fed, os.path.join(tavole, "_prima.png"), os.path.join(cat, nome), tav)
            print(f"CAMBIATA {os.path.basename(base)}/{nome}: {pct:.3f}% pixel diversi (soglia {soglia}%)")
    if os.path.exists(os.path.join(tavole, "_prima.png")):
        os.remove(os.path.join(tavole, "_prima.png"))
    return 1 if cambiate or nuove else 0


def fed_main(fed, prima, dopo, out):
    old = sys.argv
    sys.argv = ["fedelta.py", prima, dopo, "-o", out, "--soglia", str(PIXEL_SOGLIA)]
    try:
        fed.main()
    finally:
        sys.argv = old


if __name__ == "__main__":
    if sys.argv[1] == "pagine":
        print("\n".join(pagine()))
    elif sys.argv[1] == "confronta":
        sys.exit(confronta(sys.argv[2], sys.argv[3], sys.argv[4], float(sys.argv[5]), "--aggiorna" in sys.argv))
