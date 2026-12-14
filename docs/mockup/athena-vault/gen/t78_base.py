"""Base comune delle tavole 7 e 8 (V-03): token v2 + token del vault, guscio, albero, nota.
Legge il blocco dei token e i simboli da ../../athena-v2/studio-v3.html: nulla è inventato qui."""
import math, re, pathlib
import guscio

HERE = pathlib.Path(__file__).resolve().parent
V2 = (HERE.parent.parent / "athena-v2" / "studio-v3.html").read_text().split("\n")
HEAD_CSS = "\n".join(V2[7:161])  # dalla riga <style> ai componenti comuni, prima di «Studio v3»
SYMBOLS = [l for l in V2 if l.startswith("<symbol")]

KINDS = {  # chiave: (etichetta, icona, scuro, chiaro)
    "nota": ("Nota", "file-text", "#86B8FF", "#2F6BDB"),
    "schema": ("Schema", "list-tree", "#6FD8C6", "#0C7F6D"),
    "glossario": ("Glossario", "book-a", "#A99BFF", "#6350DF"),
    "svolti": ("Esercizi svolti", "list-checks", "#9AD66C", "#367A1E"),
    "errori": ("Errori miei", "triangle-alert", "#FF8DA1", "#CF365A"),
    "mappa": ("Mappa", "git-fork", "#E596DA", "#B03E97"),
    "tempo": ("Linea del tempo", "git-commit-horizontal", "#F2B65A", "#B9740B"),
    "formulario": ("Formulario", "table-properties", "#E2BC63", "#966C10"),
    "esercizio": ("Esercizio", "square-check", "#5DD6A2", "#14935F"),
    "grafico": ("Grafico", "line-chart", "#38D9FF", "#0E7490"),
    "sim": ("Simulazione", "orbit", "#FF9F70", "#C8501A"),
    "eq": ("Equazione", "sigma", "#F0C975", "#8F6408"),
    "disegno": ("Disegno", "pen-line", "#D4A5FF", "#7E3AF2"),
    "lavagna": ("Lavagna", "layout-dashboard", "#7CC4FF", "#1D58C8"),
    "vista": ("Vista", "sliders", "#A7AEBD", "#4B5465"),
    "concetto": ("Concetto", "compass", "#6FD8C6", "#0C7F6D"),
    "fonte": ("Fonte", "book-open", "#E2BC63", "#A87A16"),
    "fantasma": ("Nodo fantasma", "file-question", "#7E8698", "#6B7384"),
}
RELS = {  # chiave: (dark, light)
    "cita": ("#A7AEBD", "#4B5465"), "incorpora": ("#86B8FF", "#2F6BDB"), "richiede": ("#FF9F70", "#C8501A"),
    "applica": ("#E2BC63", "#966C10"), "deriva": ("#6FD8C6", "#0C7F6D"), "caso": ("#A99BFF", "#6350DF"),
    "esempio": ("#9AD66C", "#367A1E"), "contraddice": ("#FF8080", "#D33A3A"), "vedi": ("#7E8698", "#6B7384"),
}

def token_css():
    d = ":root{" + "".join(f"--k-{k}:{v[2]};" for k, v in KINDS.items()) + "".join(f"--r-{k}:{v[0]};" for k, v in RELS.items()) + "--scrim:#090B108C}"
    l = ":root[data-theme=light]{" + "".join(f"--k-{k}:{v[3]};" for k, v in KINDS.items()) + "".join(f"--r-{k}:{v[1]};" for k, v in RELS.items()) + "--scrim:#DCE1EA8C}"
    soft = ":root{" + "".join(f"--k-{k}-soft:color-mix(in srgb,var(--k-{k}) var(--soft),transparent);" for k in KINDS) + "}"
    cls = "".join(f".k-{k}{{--c:var(--k-{k})}}" for k in KINDS)
    return "/* token del vault (piano-agy §2.2-2.3): estendono il blocco v2, nessun colore fuori da qui */\n" + d + "\n" + l + "\n" + soft + "\n" + cls

EXTRA_SYMBOLS = {**guscio.SYM, 
    "list-tree": '<path d="M21 12h-8"/><path d="M21 6H8"/><path d="M21 18h-8"/><path d="M3 6v4c0 1.1.9 2 2 2h3"/><path d="M3 10v6c0 1.1.9 2 2 2h3"/>',
    "book-a": '<path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/><path d="m8 13 4-7 4 7"/><path d="M9.1 11h5.7"/>',
    "git-fork": '<circle cx="12" cy="18" r="3"/><circle cx="6" cy="6" r="3"/><circle cx="18" cy="6" r="3"/><path d="M18 9v2c0 .6-.4 1-1 1H7c-.6 0-1-.4-1-1V9"/><path d="M12 12v3"/>',
    "git-commit-horizontal": '<circle cx="12" cy="12" r="3"/><line x1="3" x2="9" y1="12" y2="12"/><line x1="15" x2="21" y1="12" y2="12"/>',
    "table-properties": '<path d="M15 3v18"/><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M21 9H3"/><path d="M21 15H3"/>',
    "square-check": '<rect width="18" height="18" x="3" y="3" rx="2"/><path d="m9 12 2 2 4-4"/>',
    "orbit": '<circle cx="12" cy="12" r="3"/><circle cx="19" cy="5" r="2"/><circle cx="5" cy="19" r="2"/><path d="M10.4 21.9a10 10 0 0 0 9.941-15.416"/><path d="M13.5 2.1a10 10 0 0 0-9.841 15.416"/>',
    "layout-dashboard": '<rect width="7" height="9" x="3" y="3" rx="1"/><rect width="7" height="5" x="14" y="3" rx="1"/><rect width="7" height="9" x="14" y="12" rx="1"/><rect width="7" height="5" x="3" y="16" rx="1"/>',
    "compass": '<circle cx="12" cy="12" r="10"/><polygon points="16.24 7.76 14.12 14.12 7.76 16.24 9.88 9.88 16.24 7.76"/>',
    "file-question": '<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M10 10.3c.2-.4.5-.8.9-1a2.1 2.1 0 0 1 2.6.4c.3.4.5.8.5 1.3 0 1.3-2 2-2 2"/><path d="M12 17h.01"/>',
    "trash-2": '<path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/><line x1="10" x2="10" y1="11" y2="17"/><line x1="14" x2="14" y1="11" y2="17"/>',
    "rotate-ccw": '<path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/>',
    "link": '<path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/>',
    "folder": '<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>',
    "folder-plus": '<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/><path d="M12 10v6"/><path d="M9 13h6"/>',
    "tag": '<path d="M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z"/><circle cx="7.5" cy="7.5" r=".5" fill="currentColor"/>',
    "hash": '<line x1="4" x2="20" y1="9" y2="9"/><line x1="4" x2="20" y1="15" y2="15"/><line x1="10" x2="8" y1="3" y2="21"/><line x1="16" x2="14" y1="3" y2="21"/>',
    "corner-down-left": '<polyline points="9 10 4 15 9 20"/><path d="M20 4v7a4 4 0 0 1-4 4H4"/>',
    "download": '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" x2="12" y1="15" y2="3"/>',
    "eye": '<path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0"/><circle cx="12" cy="12" r="3"/>',
    "scale": '<path d="m16 16 3-8 3 8c-.87.65-1.92 1-3 1s-2.13-.35-3-1Z"/><path d="m2 16 3-8 3 8c-.87.65-1.92 1-3 1s-2.13-.35-3-1Z"/><path d="M7 21h10"/><path d="M12 3v18"/><path d="M3 7h2c2 0 5-1 7-2 2 1 5 2 7 2h2"/>',
    "lock": '<rect width="18" height="11" x="3" y="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>',
    "ban": '<circle cx="12" cy="12" r="10"/><path d="m4.9 4.9 14.2 14.2"/>',
    "heart-pulse": '<path d="M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z"/><path d="M3.22 12H9.5l.5-1 2 4.5 2-7 1.5 3.5h5.27"/>',
    "clock": '<circle cx="12" cy="12" r="10"/><path d="M12 6v6l4 2"/>',
    "git-merge": '<circle cx="18" cy="18" r="3"/><circle cx="6" cy="6" r="3"/><path d="M6 21V9a9 9 0 0 0 9 9"/>',
    "file-plus": '<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M9 15h6"/><path d="M12 18v-6"/>',
    "info": '<circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><path d="M12 8h.01"/>',
    "hourglass": '<path d="M5 22h14"/><path d="M5 2h14"/><path d="M17 22v-4.17a2 2 0 0 0-.59-1.42L12 12l-4.41 4.41A2 2 0 0 0 7 17.83V22"/><path d="M7 2v4.17a2 2 0 0 0 .59 1.42L12 12l4.41-4.41A2 2 0 0 0 17 6.17V2"/>',
    "sparkle": '<path d="m12 3-1.9 5.8a2 2 0 0 1-1.3 1.3L3 12l5.8 1.9a2 2 0 0 1 1.3 1.3L12 21l1.9-5.8a2 2 0 0 1 1.3-1.3L21 12l-5.8-1.9a2 2 0 0 1-1.3-1.3z"/>',
}

def sprite():
    have = set(re.findall(r'id="i-([a-z0-9-]+)"', "\n".join(SYMBOLS)))
    extra = [f'<symbol id="i-{k}" viewBox="0 0 24 24">{v}</symbol>' for k, v in EXTRA_SYMBOLS.items() if k not in have]
    return '<svg width="0" height="0" style="position:absolute" aria-hidden="true"><defs>\n' + "\n".join(SYMBOLS + extra) + "\n</defs></svg>"

def ic(name, cls="i"):
    return f'<svg class="{cls}" aria-hidden="true"><use href="#i-{name}"/></svg>'

def kic(kind, cls="i sm"):
    return f'<svg class="{cls} kc k-{kind}" aria-hidden="true"><use href="#i-{KINDS[kind][1]}"/></svg>'

def frac(n, d):
    return f'<span class="fr"><span>{n}</span><span>{d}</span></span>'

MATH_TRAIETTORIA = '<i>y</i> = <i>x</i> tan<i>θ</i> − ' + frac("<i>g x</i>²", "2 <i>v</i><sub>0</sub>² cos²<i>θ</i>")

def plot_traiettoria(w=360, h=118, ax_cls="axm"):
    """y = x tanθ − g x²/(2 v0² cos²θ), v0 = 20 m/s, θ = 45°: gittata 40,8 m, quota massima 10,2 m."""
    g, v0, th = 9.81, 20.0, math.radians(45)
    x0, x1, y0, y1 = 34, w - 14, h - 24, 14
    sx, sy = (x1 - x0) / 45.0, (y0 - y1) / 12.0
    pts = []
    n = 60
    R = v0 * v0 * math.sin(2 * th) / g
    for i in range(n + 1):
        x = R * i / n
        y = x * math.tan(th) - g * x * x / (2 * v0 * v0 * math.cos(th) ** 2)
        pts.append(f"{x0 + x * sx:.1f},{y0 - y * sy:.1f}")
    grid = "".join(f'<line x1="{x0}" x2="{x1}" y1="{y0 - t * sy:.1f}" y2="{y0 - t * sy:.1f}" stroke="var(--line)"/>' for t in (4, 8, 12))
    xt = "".join(f'<text x="{x0 + t * sx:.1f}" y="{y0 + 13}" text-anchor="middle" class="axt">{t}</text>' for t in (0, 10, 20, 30, 40))
    yt = "".join(f'<text x="{x0 - 6}" y="{y0 - t * sy + 3:.1f}" text-anchor="end" class="axt">{t}</text>' for t in (0, 4, 8, 12))
    hx, hy = R / 2, (v0 * math.sin(th)) ** 2 / (2 * g)
    return (f'<svg viewBox="0 0 {w} {h}" class="plot" role="img" aria-label="Traiettoria del proiettile, v0 = 20 m/s, θ = 45°">{grid}'
            f'<path d="M{x0} {y1}V{y0}H{x1}" fill="none" stroke="var(--fg2)" stroke-width="1.2"/>{xt}{yt}'
            f'<polyline points="{" ".join(pts)}" fill="none" stroke="var(--k-grafico)" stroke-width="2.2" stroke-linejoin="round" stroke-linecap="round"/>'
            f'<circle cx="{x0 + hx * sx:.1f}" cy="{y0 - hy * sy:.1f}" r="3.6" fill="var(--k-grafico)" stroke="var(--raised)" stroke-width="1.5"/>'
            f'<text x="{x0 + hx * sx + 8:.1f}" y="{y0 - hy * sy - 5:.1f}" class="axt" fill="var(--fg)">H = {hy:.1f} m</text>'
            f'<text x="{x1}" y="{y0 - 5}" text-anchor="end" class="axt">x (m)</text></svg>')

def pendolo_svg(L_label="L = 1,2 m", bad=False):
    cx, cy, Lpx, th = 120, 18, 92, math.radians(12)
    bx, by = cx + Lpx * math.sin(th), cy + Lpx * math.cos(th)
    arc = f"M{cx + Lpx * math.sin(-th):.1f} {cy + Lpx * math.cos(th):.1f}A{Lpx} {Lpx} 0 0 0 {bx:.1f} {by:.1f}"
    col = "var(--err)" if bad else "var(--k-sim)"
    return (f'<svg viewBox="0 0 240 132" class="plot" style="max-width:280px;margin:0 auto" role="img" aria-label="Pendolo semplice, {L_label}">'
            f'<line x1="70" x2="170" y1="{cy}" y2="{cy}" stroke="var(--fg2)" stroke-width="2.4" stroke-linecap="round"/>'
            f'<line x1="{cx}" x2="{cx}" y1="{cy}" y2="{cy + Lpx + 8}" stroke="var(--line2)" stroke-dasharray="3 4"/>'
            f'<path d="{arc}" fill="none" stroke="var(--line2)" stroke-width="1.2"/>'
            f'<line x1="{cx}" x2="{bx:.1f}" y1="{cy}" y2="{by:.1f}" stroke="var(--fg2)" stroke-width="1.6"/>'
            f'<circle cx="{bx:.1f}" cy="{by:.1f}" r="9" fill="{col}" stroke="var(--raised)" stroke-width="2"/>'
            f'<text x="{cx + 8}" y="{cy + 40}" class="axt" style="font-size:10px" fill="var(--fg)">θ₀ = 12°</text>'
            f'<text x="{cx - 8}" y="{cy + 58}" text-anchor="end" class="axt" style="font-size:10px" fill="var(--fg)">{L_label}</text></svg>')

# ---------------------------------------------------------------- CSS comune
COMMON_CSS = r"""
/* ---- tavole 7-8: guscio, albero, foglio, pannello ---- */
/* rail a icone, come studio-v3 (a ogni larghezza) */
.rail{width:64px}.rail .nav{font-size:0;gap:0;justify-content:center;padding:0;position:relative}.rail .nav .n,.rail .nav .rbd{display:none}
.rail .nav[href$="ripasso.html"]::after{content:"";position:absolute;top:7px;right:12px;width:7px;height:7px;border-radius:50%;background:var(--warn)}
.page{padding:16px}
.dev{display:flex;align-items:center;gap:6px;height:30px;margin:0 0 4px;padding:0 6px;color:var(--fg3);font:var(--small);overflow:hidden;white-space:nowrap}
.dev b{font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;margin-right:6px}
.dev a{color:var(--fg2);text-decoration:none;padding:3px 10px;border-radius:999px;border:1px solid transparent}
.dev a:hover{color:var(--fg);background:var(--hover)}
.dev a.on{color:var(--fg);background:var(--raised);border-color:var(--line2)}
.dev .sp{flex:1}
.win{position:relative;container-type:inline-size;container-name:win}
@media (min-width:1101px){.win{height:calc(100vh - 32px - 34px)}}
@media (max-width:1100px){.win{height:calc(100vh - 32px - 34px);min-height:600px}}
[data-st]:not(.on){display:none!important}
.kc{color:var(--c)}
.hb{position:relative}
.hb .bd{position:absolute;top:1px;right:0;min-width:15px;height:15px;padding:0 4px;border-radius:99px;background:var(--warn);color:#14100A;font:700 10px/15px var(--font);text-align:center;font-variant-numeric:tabular-nums}
.hb.on{background:var(--accent-soft);color:var(--accent)}
.vt{flex:1;min-width:0;min-height:0;display:flex;position:relative}
.tree{width:240px;flex:none;display:flex;flex-direction:column;min-height:0;padding:12px 8px 8px;border-right:1px solid var(--line);background:var(--bg)}
.th{display:flex;align-items:center;gap:6px;padding:0 4px 8px 8px}
.th h6{margin:0;flex:1;font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3)}
.th .ibtn{width:26px;height:26px}.th .ibtn .i{width:15px;height:15px}
.tf{display:flex;align-items:center;gap:7px;height:30px;margin:0 4px 8px;padding:0 8px;border-radius:var(--r-sm);background:var(--raised);border:1px solid var(--line);color:var(--fg3);font:var(--small)}
.tf .i{width:14px;height:14px}.tf span{flex:1}
.tl{flex:1;min-height:0;overflow:auto;display:flex;flex-direction:column;gap:1px}
.tr{position:relative;display:flex;align-items:center;gap:7px;height:28px;flex:none;padding:0 8px 0 calc(6px + var(--d,0)*16px);border-radius:var(--r-xs);color:var(--fg2);font:var(--small);white-space:nowrap}
.tr:hover{background:var(--hover);color:var(--fg)}
.tr .i{width:15px;height:15px}
.tr .ch{color:var(--fg3);width:13px;height:13px}.tr .sp0{width:13px;flex:none}
.tr .tn{flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis}
.tr .tc{color:var(--fg3);font-size:12px;font-variant-numeric:tabular-nums}
.tr.mat{color:var(--fg);font-weight:600;margin-top:4px}
.tr .dot{width:8px;height:8px;border-radius:50%;background:var(--c);flex:none}
.tr.sel{background:var(--accent-soft);color:var(--fg);font-weight:500;box-shadow:inset 2.5px 0 0 var(--accent)}
.tr.gh{color:var(--fg3);font-style:italic}.tr.gh .tn{font-style:italic}
.tr.dim{opacity:.55;text-decoration:line-through}
.tr .flag{display:inline-flex;align-items:center;justify-content:center;width:20px;height:18px;border-radius:99px;background:color-mix(in srgb,var(--warn) 16%,transparent);color:var(--warn);font:600 10.5px/1 var(--font)}
.tr .flag .i{width:11px;height:11px}
.tr.g1::after,.tr.g2::after{content:"";position:absolute;left:14px;top:0;bottom:0;width:1px;background:var(--line)}
.tr .nb{display:inline-block;min-width:16px;height:16px;padding:0 5px;border-radius:99px;background:color-mix(in srgb,var(--warn) 16%,transparent);color:var(--warn);font:600 10.5px/16px var(--font);text-align:center}
.tsep{height:1px;background:var(--line);margin:8px 6px 6px;flex:none}
.sheet{flex:1;min-width:0;min-height:0;margin:12px 12px 12px 12px;display:flex;flex-direction:column;background:var(--card-bg);border:1px solid var(--line);border-radius:var(--r-xl);box-shadow:inset 0 1px 0 var(--hl),var(--sh-card);overflow:hidden}
.sheet.nl{margin-left:12px}
.sh-top{display:flex;align-items:center;gap:8px;height:48px;flex:none;padding:0 10px 0 18px;border-bottom:1px solid var(--line)}
.sh-top .kn{display:flex;align-items:center;gap:8px;color:var(--fg2);font:var(--small)}
.sh-top .sp{flex:1}
.sh-top .cb{display:none}
.scroll{flex:1;min-height:0;overflow:auto;padding:24px 32px 28px}
.scroll>*+*{margin-top:14px}
.scroll h1{font:var(--display);letter-spacing:var(--display-ls);margin:0}
.scroll>.cal+h1{margin-top:20px}
.scroll p{font:var(--body);letter-spacing:var(--body-ls);color:var(--fg2);max-width:70ch}
.scroll p b{color:var(--fg);font-weight:500}
.wl{color:var(--accent);text-decoration:none;border-bottom:1px dotted color-mix(in srgb,var(--accent) 60%,transparent)}
.wl.gh{color:var(--fg3);border-bottom-style:dashed}
.meta{display:flex;flex-wrap:wrap;gap:8px;align-items:center}
.chip.k{background:var(--k-soft,var(--raised));color:var(--c);border-color:transparent}
.chip .i{width:12px;height:12px}
.chip.tg{background:transparent;border:1px solid var(--line2);color:var(--fg2)}
.chip.err{background:color-mix(in srgb,var(--err) var(--soft),transparent);color:var(--err);border-color:transparent}
.math{font-family:"STIX Two Math","Cambria Math","Latin Modern Math",Georgia,"Times New Roman",serif;font-size:1.08em;color:var(--fg)}
.math i{font-style:italic}.math sub{font-size:.68em;line-height:0}.math sup{font-size:.68em;line-height:0}
.fr{display:inline-flex;flex-direction:column;vertical-align:middle;text-align:center;margin:0 .15em;line-height:1.15}
.fr>span:first-child{border-bottom:1px solid currentColor;padding:0 .2em .06em}.fr>span:last-child{padding:.06em .2em 0}
.embed{display:flex;flex-direction:column;border-radius:var(--r-lg);background:var(--raised);border:1px solid var(--line2);box-shadow:inset 3px 0 0 var(--c,var(--k-nota));overflow:hidden}
.embed>header{display:flex;align-items:center;gap:8px;height:36px;padding:0 10px 0 16px;color:var(--fg2);font:var(--small)}
.embed>header b{color:var(--fg);font-weight:600}
.embed>header .sp{flex:1}
.embed>header .i{width:15px;height:15px}
.embed .bd2{padding:4px 16px 14px}
.plot{display:block;width:100%;height:auto}
.axt{font:400 7.2px var(--mono);fill:var(--fg2)}
.caret{display:inline-block;width:2px;height:1.1em;background:var(--accent);vertical-align:text-bottom;margin-left:1px}
.side{width:340px;flex:none;margin:12px 12px 12px 0;display:flex;flex-direction:column;background:var(--card-bg);border:1px solid var(--line);border-radius:var(--r-xl);box-shadow:inset 0 1px 0 var(--hl),var(--sh-card);overflow:hidden}
.side .seg{margin:10px 12px}
.side .lst{padding:0 12px 12px;display:flex;flex-direction:column;gap:6px;overflow:hidden}
.side h6{margin:8px 4px 2px;font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3)}
.lk{display:flex;flex-direction:column;gap:4px;padding:9px 10px;border-radius:var(--r-sm);background:var(--raised);border:1px solid var(--line)}
.lk .t1{display:flex;align-items:center;gap:7px;color:var(--fg);font:500 13px/1.2 var(--font)}
.lk .t2{color:var(--fg3);font:var(--small);font-size:12px}
.rl{display:inline-flex;align-items:center;gap:5px;height:20px;padding:0 8px;border-radius:var(--r-xs);background:color-mix(in srgb,var(--rc) var(--soft),transparent);color:var(--rc);font:600 11px/1 var(--font)}
.btn.sm{height:30px;padding:0 12px;font-size:12.5px}
.btn .i{width:15px;height:15px}
.btn.soft{background:var(--accent-soft);color:var(--accent);border-color:transparent}
.scrim{position:absolute;inset:0;background:var(--scrim);z-index:20;display:flex;justify-content:center}
@media (max-width:900px){
 .tree{position:absolute;z-index:10;left:0;top:0;bottom:0;transform:translateX(-101%);box-shadow:var(--sh-float);border-right:1px solid var(--line2)}
 .win.tree-open .tree{transform:none}
 .side{display:none}
 .sh-top .cb{display:grid}
 .scroll{padding:18px 18px 22px}
 .dev{padding:0}.dev b{display:none}
 .titlebar{gap:8px}.crumb{overflow:hidden;white-space:nowrap}.crumb a:first-child,.crumb a:first-child+svg{display:none}
 .sheet,.sheet.nl{margin:10px}
}
@media (prefers-reduced-motion:no-preference){.tree{transition:transform var(--d-base) var(--ease)}}
.still .tree{transition:none!important}
"""

RAIL = guscio.rail()

def titlebar(crumb, health=7, health_on=False):
    parts = []
    for k, c in enumerate(crumb):
        if k: parts.append(ic("chevron-right", "i sm"))
        parts.append(f"<b>{c}</b>" if k == len(crumb) - 1 else f'<a href="#">{c}</a>')
    return (f'<div class="titlebar"><div class="tb-brand"><div class="owl">{ic("sparkles")}</div><b>Athena</b></div>'
            f'<div class="tb-nav"><button class="ibtn" id="back" aria-label="Indietro (Alt+←)">{ic("arrow-left")}</button><button class="ibtn" id="fwd" aria-label="Avanti (Alt+→)">{ic("arrow-right")}</button></div>'
            f'<div class="crumb">{"".join(parts)}</div>'
            f'<div class="tb-right">{guscio.hbd("heart-pulse", on=health_on, n=health)}<button class="srch" aria-label="Cerca">{ic("search")}<span>Cerca o chiedi ad Athena</span><kbd>Ctrl K</kbd></button>'
            f'<button class="ibtn" id="theme" aria-label="Tema scuro o chiaro">{ic("moon").replace("<use ", "<use id=\"ti\" ")}</button><div class="avatar" title="Marco Rossi">MR</div></div></div>')

def trow(d, kind, label, count=None, sel=False, ghost=False, dim=False, flag=None, open_=None, mat=None, special=None):
    cls = ["tr"] + (["sel"] if sel else []) + (["gh"] if ghost else []) + (["dim"] if dim else [])
    if mat is not None: cls.append("mat")
    if d >= 2: cls.append("g2")
    elif d == 1: cls.append("g1")
    lead = ""
    if open_ is True: lead = ic("chevron-down", "i ch")
    elif open_ is False: lead = ic("chevron-right", "i ch")
    else: lead = '<span class="sp0"></span>'
    if mat is not None: icon = f'<span class="dot" style="--c:var(--s{mat})"></span>'
    elif kind == "folder": icon = ic("folder", "i fg3")
    elif special: icon = ic(special, "i")
    else: icon = kic(kind)
    tail = ""
    if flag: tail += f'<span class="flag" title="{flag}" aria-label="{flag}">{ic("triangle-alert")}</span>'
    if count is not None:
        tail += f'<span class="nb">{count}</span>' if special == "heart-pulse" else f'<span class="tc">{count}</span>'
    return f'<div class="{" ".join(cls)}" style="--d:{d}">{lead}{icon}<span class="tn">{label}</span>{tail}</div>'

def tree(rows, health_sel=False, trash_sel=False, empty=False):
    foot = (trow(0, "", "Segnalibri", guscio.SEGNALIBRI if not empty else None, special="bookmark") +
            trow(0, "", "Da sistemare", guscio.N_SISTEMARE if not empty else None, sel=health_sel, special="heart-pulse") +
            trow(0, "", "Cestino", guscio.CESTINO if not empty else None, sel=trash_sel, special="trash-2"))
    return (f'<aside class="tree" aria-label="Albero del vault"><div class="th"><h6>Quaderno</h6>'
            f'<button class="ibtn" aria-label="Nuova cartella">{ic("folder-plus")}</button><button class="ibtn" aria-label="Nuovo oggetto">{ic("plus")}</button></div>'
            f'<div class="tf">{ic("search")}<span>Filtra l’albero</span><kbd>/</kbd></div>'
            f'<div class="tl">{"".join(rows)}<div class="tsep"></div>{foot}</div></aside>')

def vault_rows(sel=None, flag_obj=None, ghost=True, empty=False):
    """Albero di Marco: ~300 oggetti (118 + 112 + 74). sel/flag_obj: titolo dell'oggetto selezionato / «da aggiornare»."""
    if empty:
        return [trow(0, "", "Analisi 1", 0, mat=0, open_=False), trow(0, "", "Fisica 1", 0, mat=1, open_=False), trow(0, "", "Geometria", 0, mat=2, open_=False)]
    def leaf(k, t, **kw):
        return trow(3, k, t, sel=(sel == t), flag=("Da aggiornare" if flag_obj == t else None), **kw)
    rows = [trow(0, "", "Analisi 1", guscio.CONTEGGI["Analisi 1"], mat=0, open_=False),
            trow(0, "", "Fisica 1", guscio.CONTEGGI["Fisica 1"], mat=1, open_=True),
            trow(1, "folder", "Cinematica", 24, open_=True),
            leaf("nota", "Moto parabolico"), leaf("grafico", "Traiettoria del proiettile"), leaf("eq", "Equazione della traiettoria"),
            leaf("formulario", "Cinematica"), leaf("svolti", "Esercizi svolti: moti piani"), leaf("esercizio", "Es. 4.2 Cannone"),
            trow(2, "folder", "Moti piani", 6, open_=False),
            trow(1, "folder", "Dinamica", 31, open_=False),
            trow(1, "folder", "Oscillazioni", 12, open_=True),
            leaf("sim", "Pendolo semplice"), leaf("grafico", "Oscillazione smorzata"), 
            trow(0, "", "Geometria", guscio.CONTEGGI["Geometria"], mat=2, open_=False)]
    return rows

def note_moto(caret=False):
    cur = '<span class="caret"></span>' if caret else ""
    return f"""<div class="scroll"><div class="meta"><span class="chip k k-nota">{kic("nota")}Nota</span><span class="chip tg">Fisica 1 › Cinematica</span><span class="chip tg">#fisica/cinematica</span><span class="chip tg">#balistica</span></div>
<h1>Moto parabolico</h1>
<p>Un proiettile lanciato con velocità <span class="math"><i>v</i><sub>0</sub></span> e angolo <span class="math"><i>θ</i></span> si muove di moto uniforme lungo <i>x</i> e uniformemente accelerato lungo <i>y</i>. Parto dalle <a class="wl" href="#">Leggi orarie</a> e dalla <a class="wl" href="#">Scomposizione vettoriale</a>.{cur}</p>
<div class="embed k-grafico" style="--c:var(--k-grafico)"><header>{kic("grafico")}<b>Traiettoria del proiettile</b><span class="chip">v₀ = 20 m/s · θ = 45°</span><span class="sp"></span>{ic("external-link")}</header><div class="bd2">{plot_traiettoria()}</div></div>
<p>Eliminando <span class="math"><i>t</i></span> dalle leggi orarie si ottiene l’equazione della traiettoria:</p>
<div class="embed k-eq" style="--c:var(--k-eq)"><header>{kic("eq")}<b>Equazione della traiettoria</b><span class="sp"></span>{ic("external-link")}</header><div class="bd2 math" style="font-size:19px;padding-top:10px">{MATH_TRAIETTORIA}</div></div>
<div class="embed k-nota" style="--c:var(--k-nota)"><header>{kic("nota")}<b>Componenti della velocità</b><span class="chip">sezione di «Cinematica 1D»</span><span class="sp"></span>{ic("external-link")}</header><div class="bd2"><p style="font-size:13.5px">Le componenti sono <span class="math"><i>v<sub>x</sub></i> = <i>v</i><sub>0</sub> cos<i>θ</i></span> e <span class="math"><i>v<sub>y</sub></i> = <i>v</i><sub>0</sub> sin<i>θ</i> − <i>g t</i></span>.</p></div></div></div>"""

def side_collegamenti():
    def lk(kind, title, rel, rc, extra):
        return f'<div class="lk"><div class="t1">{kic(kind)}{title}<span class="rl" style="--rc:var(--r-{rc})">{rel}</span></div><div class="t2">{extra}</div></div>'
    return f"""<aside class="side" aria-label="Pannello destro"><div class="seg" role="tablist"><button aria-pressed="false">Chat</button><button aria-pressed="true">Collegamenti</button><button aria-pressed="false">Grafo</button></div>
<div class="lst"><h6>Esce da questa nota (5)</h6>
{lk("grafico", "Traiettoria del proiettile", "incorpora", "incorpora", "Incorporato · v₀ = 20 m/s")}
{lk("eq", "Equazione della traiettoria", "incorpora", "incorpora", "Incorporato · sincronizzato")}
{lk("nota", "Scomposizione vettoriale", "richiede", "richiede", "«…parto dalla Scomposizione vettoriale»")}
<h6>Citata da (4)</h6>
{lk("esercizio", "Es. 4.2 Cannone", "applica", "applica", "✨ Calcolato dal CAS · stessa chiave canonica")}
{lk("sim", "Pendolo semplice", "vedi", "vedi", "«…confronta con il moto parabolico»")}
</div></aside>"""

def page(title, body_states, css, comment, states, default, extra_js=""):
    strip = ""
    js_states = ",".join(f'"{s}"' for s in states)
    return f"""<!doctype html>
<html lang="it" data-theme="dark">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title}</title>
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Geist:wght@400;500;600;700&family=Geist+Mono:wght@400;500;600&display=swap">
<style>
{HEAD_CSS}
{token_css()}
{COMMON_CSS}
{guscio.RAIL_CSS}
{css}
.still .dev{{display:none}}.still .win{{height:calc(100vh - 32px)}}
</style></head>
<body>
{sprite()}
{body_states}
<script>
(()=>{{
const $=(s,r=document)=>r.querySelector(s),$$=(s,r=document)=>[...r.querySelectorAll(s)];
const root=document.documentElement,tok=location.hash.slice(1).split(',').filter(Boolean),STATES=[{js_states}],DEF="{default}";
function setTheme(t){{root.dataset.theme=t;$$('#ti').forEach(u=>u.setAttribute('href',t==='light'?'#i-sun':'#i-moon'))}}
function show(st){{$$('[data-st]').forEach(e=>e.classList.toggle('on',e.dataset.st.split(' ').includes(st)));$$('.dev a').forEach(a=>a.classList.toggle('on',a.getAttribute('href')==='#'+st))}}
$$('#theme').forEach(b=>b.onclick=()=>setTheme(root.dataset.theme==='light'?'dark':'light'));
$$('#back').forEach(b=>b.onclick=()=>history.back());$$('#fwd').forEach(b=>b.onclick=()=>history.forward());
show(tok.find(t=>STATES.includes(t))||DEF);
addEventListener('hashchange',()=>{{const t=location.hash.slice(1).split(',');const s=t.find(x=>STATES.includes(x));if(s)show(s);if(t.includes('chiaro'))setTheme('light');if(t.includes('scuro'))setTheme('dark')}});
if(tok.includes('chiaro'))setTheme('light');
if(tok.includes('fermo'))root.classList.add('still');
if(tok.includes('cassetto'))$$('.win').forEach(w=>w.classList.add('tree-open'));
$$('.cb').forEach(b=>b.onclick=()=>b.closest('.win').classList.toggle('tree-open'));
{extra_js}
}})();
</script>
<!--
{comment}
-->
</body></html>
"""
