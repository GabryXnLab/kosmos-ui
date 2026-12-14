"""Parti comuni di grafo-globale.html e grafo-locale.html (V-03, Tavole 2 e 3).

Guscio, token e sprite sono estratti da ../athena-v2/studio-v3.html (linguaggio v2 approvato), non ricopiati a mano.
I token --k-* (tipi) e --r-* (relazioni) vengono dalla tabella 2.2 / 2.3 di piano-agy.md.
"""
import math, re
from pathlib import Path
import guscio

V2 = Path(__file__).resolve().parents[2] / "athena-v2" / "studio-v3.html"
_L = V2.read_text(encoding="utf-8").splitlines()

# righe 8-161: token :root (scuro, chiaro, mono), base, guscio; 343-345: rail compatta a icone
BASE_CSS = "\n".join(_L[7:161]) + "\n" + "\n".join(_L[342:345]) + \
    "\n@media (max-width:1199px){.srch span,.srch kbd{display:none}.titlebar .srch{width:32px;padding:0;justify-content:center}}\n"
SPRITE = "\n".join(_L[376:430])
TITLEBAR = "\n".join(_L[432:437])   # titlebar (con crumb sostituibile alla riga 3)
RAIL = re.sub(r'<nav class="rail".*?</nav>', lambda m: guscio.rail(), _L[437])                       # <div class="body"><nav class="rail">…</nav>

EXTRA_ICONS = """
<symbol id="i-list-tree" viewBox="0 0 24 24"><path d="M21 12h-8"/><path d="M21 6H8"/><path d="M21 18h-8"/><path d="M3 6v4c0 1.1.9 2 2 2h3"/><path d="M3 10v6c0 1.1.9 2 2 2h3"/></symbol>
<symbol id="i-git-fork" viewBox="0 0 24 24"><circle cx="12" cy="18" r="3"/><circle cx="6" cy="6" r="3"/><circle cx="18" cy="6" r="3"/><path d="M18 9v2c0 .6-.4 1-1 1H7c-.6 0-1-.4-1-1V9"/><path d="M12 12v3"/></symbol>
<symbol id="i-git-commit" viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="M3 12h6"/><path d="M15 12h6"/></symbol>
<symbol id="i-square-check" viewBox="0 0 24 24"><rect width="18" height="18" x="3" y="3" rx="2"/><path d="m9 12 2 2 4-4"/></symbol>
<symbol id="i-orbit" viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><circle cx="19" cy="5" r="2"/><circle cx="5" cy="19" r="2"/><path d="M10.4 21.9a10 10 0 0 0 9.941-15.416"/><path d="M13.5 2.1a10 10 0 0 0-9.841 15.416"/></symbol>
<symbol id="i-layout-dashboard" viewBox="0 0 24 24"><rect width="7" height="9" x="3" y="3" rx="1"/><rect width="7" height="5" x="14" y="3" rx="1"/><rect width="7" height="9" x="14" y="12" rx="1"/><rect width="7" height="5" x="3" y="16" rx="1"/></symbol>
<symbol id="i-compass" viewBox="0 0 24 24"><circle cx="12" cy="12" r="10"/><path d="m16.24 7.76-1.804 5.411a2 2 0 0 1-1.265 1.265L7.76 16.24l1.804-5.411a2 2 0 0 1 1.265-1.265z"/></symbol>
<symbol id="i-ghost" viewBox="0 0 24 24"><path d="M9 10h.01"/><path d="M15 10h.01"/><path d="M12 2a8 8 0 0 0-8 8v12l3-3 2.5 2.5L12 19l2.5 2.5L17 19l3 3V10a8 8 0 0 0-8-8z"/></symbol>
<symbol id="i-minus" viewBox="0 0 24 24"><path d="M5 12h14"/></symbol>
<symbol id="i-maximize" viewBox="0 0 24 24"><path d="M8 3H5a2 2 0 0 0-2 2v3"/><path d="M21 8V5a2 2 0 0 0-2-2h-3"/><path d="M3 16v3a2 2 0 0 0 2 2h3"/><path d="M16 21h3a2 2 0 0 0 2-2v-3"/></symbol>
<symbol id="i-message" viewBox="0 0 24 24"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/></symbol>
<symbol id="i-rotate-ccw" viewBox="0 0 24 24"><path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/></symbol>
<symbol id="i-menu" viewBox="0 0 24 24"><path d="M4 6h16"/><path d="M4 12h16"/><path d="M4 18h16"/></symbol>
<symbol id="i-link" viewBox="0 0 24 24"><path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/></symbol>
<symbol id="i-folder" viewBox="0 0 24 24"><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/></symbol>
<symbol id="i-chevron-left" viewBox="0 0 24 24"><path d="m15 18-6-6 6-6"/></symbol>
<symbol id="i-chevrons-up-down" viewBox="0 0 24 24"><path d="m7 15 5 5 5-5"/><path d="m7 9 5-5 5 5"/></symbol>
<symbol id="i-check-circle" viewBox="0 0 24 24"><circle cx="12" cy="12" r="10"/><path d="m9 12 2 2 4-4"/></symbol>
<symbol id="i-focus" viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="M3 7V5a2 2 0 0 1 2-2h2"/><path d="M17 3h2a2 2 0 0 1 2 2v2"/><path d="M21 17v2a2 2 0 0 1-2 2h-2"/><path d="M7 21H5a2 2 0 0 1-2-2v-2"/></symbol>
"""

# ---------------------------------------------------------------- token dei tipi e delle relazioni
KINDS = [  # id, nome UI, scuro, chiaro, forma
    ("nota", "Nota", "#86B8FF", "#2F6BDB"),
    ("schema", "Schema", "#6FD8C6", "#0C7F6D"),
    ("glossario", "Glossario", "#A99BFF", "#6350DF"),
    ("svolti", "Esercizi svolti", "#9AD66C", "#367A1E"),
    ("errori", "Errori miei", "#FF8DA1", "#CF365A"),
    ("mappa", "Mappa", "#E596DA", "#B03E97"),
    ("tempo", "Linea del tempo", "#F2B65A", "#B9740B"),
    ("formulario", "Formulario", "#E2BC63", "#966C10"),
    ("esercizio", "Esercizio", "#5DD6A2", "#14935F"),
    ("grafico", "Grafico", "#38D9FF", "#0E7490"),
    ("sim", "Simulazione", "#FF9F70", "#C8501A"),
    ("eq", "Equazione", "#F0C975", "#8F6408"),
    ("disegno", "Disegno", "#D4A5FF", "#7E3AF2"),
    ("lavagna", "Lavagna", "#7CC4FF", "#1D58C8"),
    ("vista", "Vista", "#A7AEBD", "#4B5465"),
    ("concetto", "Concetto", "#6FD8C6", "#0C7F6D"),
    ("fonte", "Fonte", "#E2BC63", "#A87A16"),
    ("fantasma", "Nodo fantasma", "#7E8698", "#6B7384"),
]
KIND_NAME = {k[0]: k[1] for k in KINDS}
KIND_SHORT = {"svolti": "Svolti", "errori": "Errori", "glossario": "Glossario", "formulario": "Formulario",
              "esercizio": "Esercizio", "simulazione": "Simulaz.", "sim": "Simulaz.", "tempo": "Tempo",
              "fantasma": "Fantasma", "concetto": "Concetto", "eq": "Equaz."}

RELS = [  # id, etichetta, scuro, chiaro, spessore, dasharray, marker
    ("cita", "cita", "#A7AEBD", "#4B5465", 1.4, "none"),
    ("incorpora", "incorpora", "#86B8FF", "#2F6BDB", 2.0, "none"),
    ("richiede", "richiede", "#FF9F70", "#C8501A", 2.2, "none"),
    ("applica", "applica", "#E2BC63", "#966C10", 1.8, "none"),
    ("deriva", "deriva-da", "#6FD8C6", "#0C7F6D", 1.8, "none"),
    ("caso", "caso-di", "#A99BFF", "#6350DF", 1.6, "none"),
    ("esempio", "esempio-di", "#9AD66C", "#367A1E", 1.5, "3 4"),
    ("contraddice", "contraddice", "#FF8080", "#D33A3A", 2.2, "4 3"),
    ("vedi", "vedi", "#7E8698", "#6B7384", 1.2, "2 4"),
]
REL_NAME = {r[0]: r[1] for r in RELS}
REL_W = {r[0]: r[4] for r in RELS}
REL_DASH = {r[0]: r[5] for r in RELS}


def token_css():
    d = "".join(f"--k-{k}:{a};--k-{k}-soft:color-mix(in srgb,var(--k-{k}) var(--soft),transparent);" for k, _, a, _ in KINDS)
    d += "".join(f"--r-{r}:{a};" for r, _, a, _, _, _ in RELS)
    # i token dei tipi sono dichiarati una volta sola: le soft si ricalcolano da var(--soft) del tema
    l = "".join(f"--k-{k}:{b};" for k, _, _, b in KINDS) + "".join(f"--r-{r}:{b};" for r, _, _, b, _, _ in RELS)
    soft = "".join(f"--k-{k}-soft:color-mix(in srgb,var(--k-{k}) var(--soft),transparent);" for k, _, _, _ in KINDS)
    return (":root{" + d + "--s-fisica:var(--s1);--s-analisi:var(--s0);--s-geometria:var(--s2)}\n"
            ":root[data-theme=light]{" + l + soft + "}\n"
            + "".join(f".k-{k}{{--k:var(--k-{k});--ks:var(--k-{k}-soft)}}" for k, *_ in KINDS) + "\n"
            + "".join(f".r-{r}{{--r:var(--r-{r})}}" for r, *_ in RELS) + "\n")


# ---------------------------------------------------------------- forme dei nodi (shape 0..16, tripla codifica)
def _poly(pts, x, y, r):
    return " ".join(f"{x + px * r:.1f},{y + py * r:.1f}" for px, py in pts)


def _ngon(n, rot, sx=1.0, sy=1.0):
    return [(math.cos(math.radians(rot + 360 * i / n)) * sx, math.sin(math.radians(rot + 360 * i / n)) * sy) for i in range(n)]


def shape(kind, x, y, r, extra=""):
    """SVG di una sagoma; r è il raggio nominale. Tutte primitive che PathBuilder di GPUI sa disegnare."""
    a = f' class="sh"{extra}'
    f = f"{r:.1f}"
    if kind in ("nota",):
        return f'<circle{a} cx="{x:.1f}" cy="{y:.1f}" r="{f}"/>'
    if kind == "schema":
        s = r * 1.8
        return f'<rect{a} x="{x - s / 2:.1f}" y="{y - s / 2:.1f}" width="{s:.1f}" height="{s:.1f}" rx="{r * .3:.1f}"/>'
    if kind == "glossario":
        return f'<polygon{a} points="{_poly(_ngon(8, 22.5), x, y, r * 1.08)}"/>'
    if kind == "svolti":
        return f'<polygon{a} points="{_poly([(-.9, -.85), (.9, -.85), (.9, .15), (0, 1.05), (-.9, .15)], x, y, r * 1.08)}"/>'
    if kind == "errori":
        return f'<polygon{a} points="{_poly([(0, -1.05), (1.0, .8), (-1.0, .8)], x, y, r * 1.08)}" style="stroke-linejoin:round"/>'
    if kind == "mappa":
        return f'<polygon{a} points="{_poly([(0, -1.18), (1.18, 0), (0, 1.18), (-1.18, 0)], x, y, r)}"/>'
    if kind == "tempo":
        return f'<rect{a} x="{x - r * 1.25:.1f}" y="{y - r * .68:.1f}" width="{r * 2.5:.1f}" height="{r * 1.36:.1f}" rx="{r * .68:.1f}"/>'
    if kind == "formulario":
        w, h = r * 2.3, r * 1.7
        return (f'<rect{a} x="{x - w / 2:.1f}" y="{y - h / 2:.1f}" width="{w:.1f}" height="{h:.1f}" rx="{r * .18:.1f}"/>'
                f'<line class="dk" x1="{x - w / 2 + r * .55:.1f}" y1="{y - h / 2 + 1:.1f}" x2="{x - w / 2 + r * .55:.1f}" y2="{y + h / 2 - 1:.1f}"/>')
    if kind == "esercizio":
        return f'<polygon{a} points="{_poly(_ngon(6, -90), x, y, r * 1.12)}"/>'
    if kind == "grafico":
        s = r * 1.9
        return (f'<rect{a} x="{x - s / 2:.1f}" y="{y - s / 2:.1f}" width="{s:.1f}" height="{s:.1f}" rx="{r * .4:.1f}"/>'
                f'<path class="dk" d="M{x - s * .28:.1f} {y:.1f}H{x + s * .28:.1f}M{x:.1f} {y - s * .28:.1f}V{y + s * .28:.1f}"/>')
    if kind == "sim":
        return f'<polygon{a} points="{_poly(_ngon(6, 0, 1.18, 1.02), x, y, r)}"/>'
    if kind == "eq":
        return (f'<circle{a} cx="{x:.1f}" cy="{y:.1f}" r="{r * 1.08:.1f}"/>'
                f'<circle class="dk" cx="{x:.1f}" cy="{y:.1f}" r="{r * .6:.1f}"/>')
    if kind == "disegno":
        s, big, sm = r * 1.8, r * .95, r * .3
        x0, y0 = x - s / 2, y - s / 2
        d = (f"M{x0 + big:.1f} {y0:.1f}H{x0 + s - sm:.1f}Q{x0 + s:.1f} {y0:.1f} {x0 + s:.1f} {y0 + sm:.1f}V{y0 + s - big:.1f}"
             f"Q{x0 + s:.1f} {y0 + s:.1f} {x0 + s - big:.1f} {y0 + s:.1f}H{x0 + sm:.1f}Q{x0:.1f} {y0 + s:.1f} {x0:.1f} {y0 + s - sm:.1f}"
             f"V{y0 + big:.1f}Q{x0:.1f} {y0:.1f} {x0 + big:.1f} {y0:.1f}Z")
        return f'<path{a} d="{d}"/>'
    if kind == "lavagna":
        w, h = r * 2.3, r * 1.72
        return (f'<rect{a} x="{x - w / 2:.1f}" y="{y - h / 2:.1f}" width="{w:.1f}" height="{h:.1f}" rx="{r * .22:.1f}"/>'
                f'<circle class="dk f" cx="{x:.1f}" cy="{y:.1f}" r="{max(1.0, r * .2):.1f}"/>')
    if kind == "vista":
        w, h = r * 1.3, r * .95
        return f'<path{a} d="M{x - w:.1f} {y:.1f}Q{x:.1f} {y - h * 1.5:.1f} {x + w:.1f} {y:.1f}Q{x:.1f} {y + h * 1.5:.1f} {x - w:.1f} {y:.1f}Z"/>'
    if kind == "concetto":
        return f'<circle class="sh ring-c" cx="{x:.1f}" cy="{y:.1f}" r="{r:.1f}"{extra}/>'
    if kind == "fonte":
        w, h = r * 1.7, r * 2.1
        return (f'<polygon{a} points="{x - w / 2:.1f},{y - h / 2:.1f} {x + w / 2:.1f},{y - h / 2:.1f} {x + w / 2:.1f},{y + h / 2:.1f} '
                f'{x:.1f},{y + h / 2 - r * .6:.1f} {x - w / 2:.1f},{y + h / 2:.1f}"/>')
    if kind == "fantasma":
        return f'<circle class="sh ghost" cx="{x:.1f}" cy="{y:.1f}" r="{r:.1f}"{extra}/>'
    raise ValueError(kind)


# stesso disegno ridotto per le chip della legenda (12×12) e le intestazioni
def legend_shape(kind):
    s = shape(kind, 6, 6, 4.6)
    return f'<svg class="lsh k-{kind}" width="14" height="14" viewBox="0 0 12 12" aria-hidden="true">{s}</svg>'


# ---------------------------------------------------------------- marker delle relazioni (punte di freccia)
def markers_defs():
    out = ['<svg width="0" height="0" style="position:absolute" aria-hidden="true"><defs>']
    def mk(i, w, h, body, refx, start=False):
        out.append(f'<marker id="m-{i}" viewBox="0 0 {w} {h}" refX="{refx}" refY="{h / 2}" markerWidth="{w}" markerHeight="{h}" '
                   f'markerUnits="userSpaceOnUse" orient="auto-start-reverse" class="mk r-{i.split("-")[0]}">{body}</marker>')
    mk("cita", 7, 7, '<path d="M1 1L6 3.5L1 6" class="st"/>', 6)
    mk("incorpora", 8, 7, '<path d="M0 .5L8 3.5L0 6.5Z" class="fl"/>', 7)
    mk("incorpora-s", 8, 8, '<path d="M0 4L4 .5L8 4L4 7.5Z" class="fl"/>', 4)
    mk("richiede", 9, 8, '<path d="M0 .8L7 4L0 7.2Z" class="fl"/><path d="M8.2 .5V7.5" class="st"/>', 8)
    mk("applica", 8, 6, '<path d="M0 .4L7.5 3L0 5.6Z" class="fl"/>', 7)
    mk("deriva", 10, 6, '<path d="M0 .6L4.2 3L0 5.4Z" class="fl"/><path d="M4.8 .6L9 3L4.8 5.4Z" class="fl"/>', 9)
    mk("caso", 8, 7, '<path d="M.8 .8L7.2 3.5L.8 6.2Z" class="hol"/>', 7.2)
    mk("esempio", 7, 7, '<circle cx="3.5" cy="3.5" r="3" class="fl"/>', 5.5)
    mk("contraddice", 7, 7, '<path d="M1 1L6 3.5L1 6" class="st"/>', 6)
    out.append("</defs></svg>")
    return "".join(out)


MARKER_CSS = (".mk .fl{fill:var(--r)}.mk .st{fill:none;stroke:var(--r);stroke-width:1.3;stroke-linecap:round;stroke-linejoin:round}"
              ".mk .hol{fill:var(--desk);stroke:var(--r);stroke-width:1.3;stroke-linejoin:round}\n")


# ---------------------------------------------------------------- pagina
HEAD_FONTS = ('<link rel="preconnect" href="https://fonts.googleapis.com">\n'
              '<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Geist:wght@400;500;600;700&family=Geist+Mono:wght@400;500;600&display=swap">')

COMMON_JS = """
const $=(s,r=document)=>r.querySelector(s),$$=(s,r=document)=>[...r.querySelectorAll(s)];
const root=document.documentElement,H=location.hash,flag=f=>H.includes(f);
function setTheme(t){root.dataset.theme=t;$('#ti').setAttribute('href',t==='light'?'#i-sun':'#i-moon')}
$('#theme').onclick=()=>setTheme(root.dataset.theme==='light'?'dark':'light');
$('#back').onclick=()=>history.back();$('#fwd').onclick=()=>history.forward();
if(flag('fermo'))root.classList.add('still');
if(flag('chiaro'))setTheme('light');
if(flag('scuro'))setTheme('dark');
"""


def fix_links(html):
    for p in ("oggi", "materie", "studio-v3", "ripasso", "calendario", "strumenti", "profilo", "impostazioni"):
        html = html.replace(f'href="{p}.html', f'href="../athena-v2/{p}.html')
    return html


def page(title, crumb, css, body, js, defs_extra=""):
    titlebar = TITLEBAR.split("\n")
    titlebar[3] = titlebar[3].replace('<div class="tb-right">', '<div class="tb-right">' + guscio.hbd(), 1)
    titlebar[2] = f'  <div class="crumb" id="crumb">{crumb}</div>'
    shell = fix_links("\n".join(titlebar) + "\n" + RAIL)
    return f"""<!doctype html>
<html lang="it" data-theme="dark">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title}</title>
{HEAD_FONTS}
<style>
{BASE_CSS}
/* token del vault (V-03): tipi --k-*, relazioni --r-*, tinte di materia */
{token_css()}{MARKER_CSS}{guscio.RAIL_CSS}{css}
</style></head>
<body>
<svg width="0" height="0" style="position:absolute" aria-hidden="true"><defs>
{SPRITE}
{EXTRA_ICONS}
{"".join(f'<symbol id="i-{k}" viewBox="0 0 24 24">{v}</symbol>' for k, v in guscio.SYM.items())}
</defs></svg>
{markers_defs()}
<div class="page"><div class="win">
{shell}
{body}
</div></div>
<script>
(()=>{{
{COMMON_JS}
{js}
}})();
</script>
</body></html>
"""


def ic(name, cls="i"):
    return f'<svg class="{cls}" aria-hidden="true"><use href="#i-{name}"/></svg>'


KIND_ICON = dict(nota="file-text", schema="list-tree", glossario="book-plus", svolti="list-checks", errori="triangle-alert",
                 mappa="git-fork", tempo="git-commit", formulario="table", esercizio="square-check", grafico="line-chart",
                 sim="orbit", eq="sigma", disegno="pen-line", lavagna="layout-dashboard", vista="sliders",
                 concetto="compass", fonte="book-open", fantasma="ghost")
