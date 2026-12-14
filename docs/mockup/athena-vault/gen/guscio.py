"""Guscio comune delle otto tavole del vault: rail, pillola «da sistemare», piè dell'albero, conteggi canonici.
La rail è quella di ../athena-v2/studio-v3.html con «Quaderno» attiva (dopo Studio), uguale in ogni tavola."""
import re
from pathlib import Path

_V2 = (Path(__file__).resolve().parents[2] / "athena-v2" / "studio-v3.html").read_text(encoding="utf-8").splitlines()

N_SISTEMARE = 7   # proposte della Tavola 8 (stati-salute): 2 fantasmi, 1 doppia, 1 orfano, 2 sbiaditi, 1 disaccordo
CONTEGGI = {"Fisica 1": 118, "Analisi 1": 112, "Geometria": 74}   # 304 oggetti, preset del piano
SEGNALIBRI, CESTINO = 4, 3

SYM = {
    "activity": '<path d="M22 12h-2.48a2 2 0 0 0-1.93 1.46l-2.35 8.36a.25.25 0 0 1-.48 0L9.24 2.18a.25.25 0 0 0-.48 0l-2.35 8.36A2 2 0 0 1 4.49 12H2"/>',
    "bookmark": '<path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z"/>',
    "trash-2": '<path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/><line x1="10" x2="10" y1="11" y2="17"/><line x1="14" x2="14" y1="11" y2="17"/>',
}


def rail(prefix="../athena-v2/"):
    nav = re.search(r'<nav class="rail".*?</nav>', _V2[437]).group(0).replace(' aria-current="page"', "")
    studio = re.search(r'<a class="nav" href="studio-v3.html".*?</a>', nav).group(0)
    quad = ('<a class="nav" href="quaderno.html" aria-current="page" title="Quaderno"><svg class="i" aria-hidden="true">'
            '<use href="#i-notebook"/></svg>Quaderno</a>')
    nav = nav.replace(studio, studio + quad)
    return re.sub(r'href="((?!quaderno)[a-z0-9-]+\.html)', lambda m: f'href="{prefix}{m.group(1)}', nav)


RAIL_CSS = """
.rail{width:64px}.rail .nav{font-size:0;gap:0;justify-content:center;padding:0;position:relative}.rail .nav .n,.rail .nav .rbd{display:none}
.rail .nav[href$="ripasso.html"]::after{content:"";position:absolute;top:7px;right:12px;width:7px;height:7px;border-radius:50%;background:var(--warn)}
.hbd{display:inline-flex;align-items:center;gap:6px;height:28px;padding:0 10px 0 8px;border-radius:999px;font:600 12px/1 var(--font);color:var(--warn);background:color-mix(in srgb,var(--warn) 14%,transparent);border:1px solid color-mix(in srgb,var(--warn) 30%,transparent);white-space:nowrap;cursor:pointer}
.hbd .i{width:14px;height:14px}.hbd.on{background:color-mix(in srgb,var(--warn) 26%,transparent)}
@media (max-width:900px){.hbd .t{display:none}.hbd{padding:0 8px}}
"""


def hbd(icon="activity", on=False, n=N_SISTEMARE):
    return (f'<button class="hbd{" on" if on else ""}" title="Salute del vault: {n} da sistemare" aria-label="Salute del vault: {n} da sistemare">'
            f'<svg class="i" aria-hidden="true"><use href="#i-{icon}"/></svg><span class="t">{n} da sistemare</span></button>')
