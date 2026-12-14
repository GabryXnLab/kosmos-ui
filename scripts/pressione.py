#!/usr/bin/env python3
"""Prova della pressione disegnata dal nucleo (P-20) sulla pagina «Stati» della vetrina (`galleria KOSMOS_PAGE=stati`).

    scripts/pressione.py [--tema athena,mono] [--chiaro] [--larghezza 1280] [--tieni DIR]

Per ogni tema due catture con l'albero dell'ispettore: a riposo e con `KOSMOS_FORCE_STATE=press` (la colonna «riposo»
non ha stato forzato per id, quindi prende quello globale). Per ogni riga (controllo) controlla, sul rettangolo del nodo
più un margine per il velo e l'anello:
- riposo contro riposo premuto (seconda cattura): i pixel cambiano;
- hover contro pressione nella prima cattura: i pixel cambiano (la pressione non è solo l'hover).
Esce 1 con l'elenco delle righe uguali, 0 se tutte cambiano, 3 se una cattura fallisce.
"""
import argparse
import json
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image, ImageChops

KOSMOS = Path(__file__).resolve().parent.parent
RIGHE = ["Primario", "Secondario", "Fantasma", "Pericolo", "Icona", "Interruttore", "Casella", "Segmento", "Chip", "Scheda", "Percorso", "Riga", "Pillola", "Rail", "Carta"]
MARGINE = 6


def cattura(tema, chiaro, larghezza, env, out):
    cmd = [str(KOSMOS / "scripts/scatta.sh"), "galleria", "KOSMOS_PAGE=stati", "--larghezza", str(larghezza), "--tema", tema]
    if chiaro:
        cmd.append("--chiaro")
    cmd += env + ["--albero", str(out.with_suffix(".json")), "-o", str(out)]
    if subprocess.run(cmd, cwd=KOSMOS, stdout=subprocess.DEVNULL).returncode != 0:
        sys.exit(3)
    nodi = json.loads(out.with_suffix(".json").read_text())["nodes"]
    return Image.open(out).convert("RGB"), {n["id"]: n["bounds"] for n in nodi if n.get("id")}


def nodo(rett, r, c):
    return rett.get(f"stati-{r}-{c}") or rett.get(f"stati-{r}-{c}-0")


def ritaglio(img, b, dx=0):
    x, y = round(b["x"]) - MARGINE + dx, round(b["y"]) - MARGINE
    return img.crop((x, y, x + round(b["w"]) + 2 * MARGINE, y + round(b["h"]) + 2 * MARGINE))


def diversi(a, b):
    return sum(1 for px in ImageChops.difference(a, b).get_flattened_data() if max(px) > 8)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--tema", default="athena")
    ap.add_argument("--chiaro", action="store_true")
    ap.add_argument("--larghezza", type=int, default=1280)
    ap.add_argument("--tieni")
    a = ap.parse_args()
    cartella = Path(a.tieni or tempfile.mkdtemp(prefix="kosmos-pressione-"))
    cartella.mkdir(parents=True, exist_ok=True)
    difetti = []
    for tema in a.tema.split(","):
        nome = f"{tema}{'-chiaro' if a.chiaro else ''}"
        riposo, rett = cattura(tema, a.chiaro, a.larghezza, [], cartella / f"{nome}-riposo.png")
        premuto, rett_p = cattura(tema, a.chiaro, a.larghezza, ["KOSMOS_FORCE_STATE=press"], cartella / f"{nome}-press.png")
        for r, riga in enumerate(RIGHE):
            b0, b1, b2, bp = nodo(rett, r, 0), nodo(rett, r, 1), nodo(rett, r, 2), nodo(rett_p, r, 0)
            if not (b0 and b1 and b2 and bp):
                difetti.append(f"{nome} {riga}: nodo mancante")
                continue
            n_riposo = diversi(ritaglio(riposo, b0), ritaglio(premuto, bp))
            n_hover = diversi(ritaglio(riposo, b1), ritaglio(riposo, b1, dx=round(b2["x"] - b1["x"])))
            print(f"{nome:14} {riga:12} riposo→premuto {n_riposo:5d} px   hover→pressione {n_hover:5d} px")
            if n_riposo == 0:
                difetti.append(f"{nome} {riga}: premuto uguale al riposo")
            if n_hover == 0:
                difetti.append(f"{nome} {riga}: pressione uguale all'hover")
    print(f"catture in {cartella}")
    if difetti:
        print("\n".join(difetti))
        sys.exit(1)


if __name__ == "__main__":
    main()
