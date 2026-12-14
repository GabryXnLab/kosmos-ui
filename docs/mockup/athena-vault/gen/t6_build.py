"""Tavola 6: lavagna.html (lavagna di studio con card vive e frecce tipizzate)."""
import math, pathlib
from vault_common import *
from t5_build import svg_parabola, svg_pendolo, ring, NUM, THUMB_CSS
from t5_data import TPEND

OUT = pathlib.Path(__file__).resolve().parent.parent / "lavagna.html"
W, H = 1078, 742
# id: (x, y, w, h, tipo)  -- layout libero (A) e per prerequisiti (B)
SIZE = {"c1": (290, 156), "c2": (290, 156), "c3": (300, 136), "c4": (320, 230), "c5": (300, 118), "c6": (300, 190), "c7": (240, 92)}
KIND = {"c1": "nota", "c2": "nota", "c3": "eq", "c4": "grafico", "c5": "esercizio", "c6": "sim", "c7": "concetto"}
LAY = {
 "A": {"c1": (36, 62), "c2": (430, 60), "c3": (36, 300), "c4": (740, 250), "c5": (36, 520), "c6": (600, 520), "c7": (810, 62)},
 "B": {"c1": (24, 40), "c7": (24, 260), "c6": (24, 450), "c2": (384, 120), "c3": (744, 24), "c4": (722, 200), "c5": (744, 470)},
}
SEL = {"c2", "c3", "c4"}
# sorgente, porta, bersaglio, porta, relazione, origine, etichetta
EDGES = [
 ("c2", ("W", .5), "c1", ("E", .5), "richiede", "written", "richiede"),
 ("c2", ("S", .3), "c3", ("E", .5), "incorpora", "structural", "incorpora"),
 ("c2", ("E", .78), "c4", ("N", .3), "incorpora", "structural", "incorpora"),
 ("c5", ("N", .5), "c3", ("S", .5), "applica", "computed", "✨ applica (CAS)"),
 ("c5", ("E", .5), "c2", ("S", .72), "esempio", "written", "esempio-di"),
 ("c2", ("E", .25), "c7", ("W", .5), "caso", "written", "caso-di"),
 ("c6", ("N", .25), "c4", ("S", .5), "vedi", "written", "vedi"),
]

def port(box, p):
    x, y, w, h = box; side, t = p
    return {"N": (x + w * t, y, 0, -1), "S": (x + w * t, y + h, 0, 1), "W": (x, y + h * t, -1, 0), "E": (x + w, y + h * t, 1, 0)}[side]

def auto(a, b):
    ax, ay, aw, ah = a; bx, by, bw, bh = b
    if bx > ax + aw + 20: return ("E", .5), ("W", .5)
    if bx + bw < ax - 20: return ("W", .5), ("E", .5)
    return (("S", .5), ("N", .5)) if by > ay else (("N", .5), ("S", .5))

def edge_svg(e, boxes, manual):
    s, ps, t, pt, rel, org, lab = e
    if not manual: ps, pt = auto(boxes[s], boxes[t])
    x1, y1, dx1, dy1 = port(boxes[s], ps); x2, y2, dx2, dy2 = port(boxes[t], pt)
    d = max(40, math.hypot(x2 - x1, y2 - y1) * .42)
    c1 = (x1 + dx1 * d, y1 + dy1 * d); c2 = (x2 + dx2 * d, y2 + dy2 * d)
    mx = .125 * x1 + .375 * c1[0] + .375 * c2[0] + .125 * x2; my = .125 * y1 + .375 * c1[1] + .375 * c2[1] + .125 * y2
    wd = RELS[rel][3]
    dash = ' stroke-dasharray="6 4"' if org == "computed" else ' stroke-dasharray="3 4" stroke-linecap="round"' if rel == "esempio" else ' stroke-dasharray="2 4"' if rel == "vedi" else ""
    ms = f' marker-start="url(#ms-{rel})"' if rel in ("incorpora", "contraddice") else ""
    me = "" if rel == "vedi" else f' marker-end="url(#me-{rel})"'
    op = ".72" if org == "written" else ".9"
    path = f'<path d="M{x1:.1f} {y1:.1f}C{c1[0]:.1f} {c1[1]:.1f} {c2[0]:.1f} {c2[1]:.1f} {x2:.1f} {y2:.1f}" fill="none" stroke="var(--r-{rel})" stroke-width="{wd}" opacity="{op}"{dash}{ms}{me}/>'
    dot = f'<circle cx="{mx:.1f}" cy="{my:.1f}" r="2.5" fill="var(--r-applica)"/>' if org == "computed" else ""
    return path, dot, (mx, my, rel, lab, org)

def markers():
    def mk(i, w, h, rx, body, units="userSpaceOnUse"):
        return f'<marker id="{i}" markerUnits="{units}" markerWidth="{w}" markerHeight="{h}" refX="{rx}" refY="{h/2}" orient="auto-start-reverse">{body}</marker>'
    f = lambda r: f"fill:var(--r-{r});stroke:none"
    out = [
     mk("me-cita", 9, 10, 8, '<path d="M1 1L8 5L1 9" style="fill:none;stroke:var(--r-cita);stroke-width:1.4;stroke-linecap:round;stroke-linejoin:round"/>'),
     mk("me-incorpora", 9, 10, 8, f'<path d="M0 0.5L8 5L0 9.5Z" style="{f("incorpora")}"/>'),
     mk("ms-incorpora", 10, 10, 1, f'<path d="M1 5L5 1.5L9 5L5 8.5Z" style="{f("incorpora")}"/>'),
     mk("me-richiede", 12, 10, 11, f'<path d="M0 0.5L8 5L0 9.5Z" style="{f("richiede")}"/><rect x="9" y="0.5" width="2" height="9" style="{f("richiede")}"/>'),
     mk("me-applica", 10, 10, 9, f'<path d="M0 1.5L9 5L0 8.5Z" style="{f("applica")}"/>'),
     mk("me-deriva", 11, 10, 10, f'<path d="M0 1L5 5L0 9Z M4.5 1L9.5 5L4.5 9Z" style="{f("deriva")}"/>'),
     mk("me-caso", 10, 10, 9, '<path d="M1 1L9 5L1 9Z" style="fill:var(--desk);stroke:var(--r-caso);stroke-width:1.4;stroke-linejoin:round"/>'),
     mk("me-esempio", 8, 8, 6, f'<circle cx="4" cy="4" r="3" style="{f("esempio")}"/>'),
     mk("me-contraddice", 9, 10, 8, f'<path d="M0 0.5L8 5L0 9.5Z" style="{f("contraddice")}"/>'),
     mk("ms-contraddice", 9, 10, 8, f'<path d="M0 0.5L8 5L0 9.5Z" style="{f("contraddice")}"/>'),
    ]
    return '<svg width="0" height="0" style="position:absolute" aria-hidden="true"><defs>' + "".join(out) + "</defs></svg>"

# ---------------------------------------------------------------- card vive
def head(k, title, op=True):
    return (f'<header><span class="kic" style="--c:var(--k-{k})">{ic(KINDS[k][3], "i sm")}</span><div class="ht"><span class="ke">{KINDS[k][0]}</span><b>{title}</b></div>'
            + (f'<button class="ibtn op" title="Apri originale">{ic("arrow-up-right", "i xs")}</button>' if op else "") + "</header>")

def body(cid):
    if cid == "c1":
        return head("nota", "Scomposizione vettoriale") + ('<p class="ex">' + M("v_x = v_0 cosθ") + ' · ' + M("v_y = v_0 sinθ - g t") + '</p>'
                '<div class="foot">' + ring(92) + '<span class="mt">Padronanza <b>92%</b> · 2 blocchi</span><span class="tag">#vettori</span></div>')
    if cid == "c2":
        return head("nota", "Moto parabolico") + ('<p class="ex">Il moto si scompone in un moto uniforme lungo <i>x</i> e uno uniformemente accelerato lungo <i>y</i>…</p>'
                '<div class="embs">' + kchip("grafico", "Traiettoria") + kchip("eq", "Equazione") + '</div>'
                '<div class="foot">' + ring(78) + '<span class="mt">Padronanza <b>78%</b></span><span class="tag">#cinematica</span></div>')
    if cid == "c3":
        return head("eq", "Equazione della traiettoria") + ('<div class="eqbig">' + M("y = x tanθ - F(g x^2;2 v_0^2 cos^2θ)") + '</div>'
                '<div class="foot"><span class="cas">' + ic("check", "i xs") + 'CAS</span><span class="mt">2 forme inverse · ' + M("g = F(2 v_0^2 cos^2θ (x tanθ - y);x^2)").replace('class="math"', 'class="math sm"') + '</span>' + ring(84) + '</div>')
    if cid == "c4":
        return head("grafico", "Traiettoria del proiettile") + ('<div class="plot">' + svg_parabola(292, 118) + '</div>'
                '<div class="sl"><span>' + M("v_0") + '<b>20 m/s</b></span><span class="trk"><i style="width:40%"></i><u style="left:40%"></u></span><span>' + M("θ") + '<b>45°</b></span><span class="trk"><i style="width:50%"></i><u style="left:50%"></u></span></div>'
                '<div class="vtx">Vertice H (20,4 ; 10,2) m · gittata 40,8 m</div>')
    if cid == "c5":
        return head("esercizio", "Es. 4.2 Tiro del cannone") + ('<p class="ex">Dati: ' + M("v_0 = 50 m/s") + ', ' + M("θ = 30°") + ', ' + M("h = 40 m") + '</p>'
                '<div class="foot"><span class="cas">' + ic("check", "i xs") + 'Svolgimento verificato · 4 passi</span></div>')
    if cid == "c6":
        return head("sim", "Pendolo semplice (L = 1,2 m)") + ('<div class="plot">' + svg_pendolo(292, 108) + '</div>'
                '<div class="foot"><button class="play">' + ic("play", "i xs") + 'Play</button><span class="mt">T = ' + NUM(TPEND, 3) + ' s · θ₀ = 24°</span></div>')
    return head("concetto", "Composizione dei moti") + ('<div class="foot"><span class="cov">' + ring(71, 30, 12) + '</span><span class="mt">Concetto presidiato · <b>71%</b><br>4 oggetti lo coprono</span></div>')

def cards(layout, skip):
    out = []
    for cid, (x, y) in LAY[layout].items():
        if cid in skip: continue
        w, h = SIZE[cid]; k = KIND[cid]
        cls = "bcard sel" if cid in SEL else "bcard"
        hand = "".join(f'<i class="hd {s}"></i>' for s in "nsew") if cid in SEL else ""
        out.append(f'<article class="{cls}" id="{cid}" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px;--c:var(--k-{k})">{body(cid)}{hand}</article>')
    return "".join(out)

def world(layout="A", skip=(), proof=False, ghost=False):
    boxes = {c: (*LAY[layout][c], *SIZE[c]) for c in LAY[layout]}
    paths, dots, pills = [], [], []
    for e in EDGES:
        if e[0] in skip or e[2] in skip: continue
        p, d, (mx, my, rel, lab, org) = edge_svg(e, boxes, layout == "A")
        paths.append(p); dots.append(d)
        col = f"var(--r-{rel})"
        pills.append(f'<span class="epill{" calc" if org == "computed" else ""}" style="left:{mx:.0f}px;top:{my:.0f}px;--rc:{col}"{" id=\"calc\"" if org == "computed" else ""}>{lab}</span>')
    grp = ""
    if layout == "A":
        grp = f'<div class="group" style="left:20px;top:16px;width:322px;height:214px"><span>{ic("square-dashed", "i xs")}Gruppo 1 · Prerequisiti vettoriali</span></div>'
    pop = ""
    if proof:
        pop = ('<div class="proof" style="left:222px;top:452px"><div class="pr-h"><span class="cas gold">' + ic("sparkles", "i xs") + 'Calcolato dal CAS</span><b>applica</b></div>'
               '<p>Chiave canonica coincidente: ' + M("y - x tanθ + F(g x^2;2 v_0^2 cos^2θ) = 0") + '</p><p class="mut">Usata nel passo 2 dell\'esercizio 4.2. Origine: calcolata, non scritta.</p>'
               '<div class="pr-f"><button class="mb">Apri passo 2</button><button class="mb">Rendi esplicito [[…]]</button></div></div>')
    gh = ""
    if ghost:
        gh = f'<div class="ghost" style="left:600px;top:520px;width:300px;height:190px"><span>{kind_icon("sim")}Pendolo semplice</span><em>Rilascia per inserire una card viva</em></div>'
    return (f'<div class="world" data-l="{layout}"><svg class="edges" width="{W}" height="{H}" viewBox="0 0 {W} {H}">{"".join(paths)}{"".join(dots)}</svg>{grp}{cards(layout, skip)}{"".join(pills)}{pop}{gh}</div>')

def minimap(layout):
    s = 88 / H
    r = "".join(f'<i style="left:{x*s:.1f}px;top:{y*s:.1f}px;width:{SIZE[c][0]*s:.1f}px;height:{SIZE[c][1]*s:.1f}px;background:var(--k-{KIND[c]})"></i>' for c, (x, y) in LAY[layout].items())
    return f'<div class="mm"><div class="mmap">{r}<u></u></div><div class="zoom"><button class="ibtn" title="Riduci">{ic("minus","i xs")}</button><b id="zv">100%</b><button class="ibtn" title="Ingrandisci">{ic("plus","i xs")}</button><button class="ibtn" title="Adatta (0)">{ic("scan","i xs")}</button></div></div>'

def toolbar():
    rels = [("richiede", "richiede"), ("applica", "applica"), ("deriva", "deriva-da"), ("esempio", "esempio-di")]
    return ('<div class="tbar"><button class="ibtn" title="Albero (Ctrl+\\)" id="ttree">' + ic("panel-left", "i") + '</button><span class="sepv"></span>'
            '<div class="tfull"><button class="tb on">' + ic("mouse-pointer-2", "i xs") + 'Seleziona<kbd>V</kbd></button><button class="tb">' + ic("plus", "i xs") + 'Oggetto<kbd>O</kbd></button>'
            '<button class="tb">' + ic("square-dashed", "i xs") + 'Gruppo<kbd>G</kbd></button><button class="tb" id="conn">' + ic("arrow-up-right", "i xs") + 'Connettore' + ic("chevron-down", "i xs") + '<kbd>C</kbd></button>'
            '<button class="tb">' + ic("sticky-note", "i xs") + 'Nota</button></div>'
            '<button class="tb tcomp">' + ic("plus", "i xs") + 'Aggiungi' + ic("chevron-down", "i xs") + '</button><span class="sp"></span>'
            '<button class="btn sm" id="disp">' + ic("git-merge", "i xs") + '<span class="lg">Disponi per prerequisiti</span><span class="sh">Disponi</span></button>'
            '<button class="btn sm ask">' + ic("message-square", "i xs") + '<span class="lg">Chiedi al tutor sulla selezione</span><span class="sh">Chiedi</span> (3)</button></div>')

def conn_menu():
    rows = [("richiede", "richiede", "Dipendenza propedeutica"), ("applica", "applica", "Usa un'equazione o un teorema"), ("deriva", "deriva-da", "Dimostrazione, passaggio"),
            ("esempio", "esempio-di", "Illustra una nota"), ("incorpora", "incorpora", "Trasclusione ![[…]]"), ("caso", "caso-di", "Caso particolare di"),
            ("cita", "cita", "Link discorsivo"), ("contraddice", "contraddice", "Disaccordo con la fonte"), ("vedi", "vedi", "Vedi anche (senza verso)")]
    items = ""
    for r, l, d in rows:
        da = ' stroke-dasharray="3 4"' if r == "esempio" else ' stroke-dasharray="2 4"' if r == "vedi" else ""
        mk = "" if r == "vedi" else f' marker-end="url(#me-{r})"'
        ms = ' marker-start="url(#ms-incorpora)"' if r == "incorpora" else ""
        items += (f'<div class="cm-i{" on" if r == "richiede" else ""}"><svg width="54" height="14" viewBox="0 0 54 14"><path d="M4 7H48" stroke="var(--r-{r})" stroke-width="{RELS[r][3]}" fill="none"{da}{mk}{ms}/></svg><b style="color:var(--r-{r})">{l}</b><span>{d}</span></div>')
    return f'<div class="cmenu" id="cmenu"><div class="cm-h">Relazione predefinita del connettore</div>{items}</div>'

def empty_canvas():
    return ('<div class="empty"><svg viewBox="0 0 220 120" width="220" height="120" aria-hidden="true"><rect x="10" y="14" width="200" height="92" rx="16" fill="none" stroke="var(--line2)" stroke-width="1.5" stroke-dasharray="6 5"/>'
            '<rect x="34" y="34" width="62" height="40" rx="8" fill="none" stroke="var(--fg3)" stroke-width="1.6"/><rect x="122" y="52" width="62" height="40" rx="8" fill="none" stroke="var(--fg3)" stroke-width="1.6" stroke-dasharray="4 4"/>'
            '<path d="M96 54C108 54 110 72 122 72" fill="none" stroke="var(--accent)" stroke-width="1.8" marker-end="url(#me-richiede)"/></svg>'
            '<h3>La lavagna è vuota</h3><p>Trascina un oggetto dall\'albero (grafico, equazione, nota, simulazione, concetto) o premi <kbd>O</kbd>. Le card restano collegate all\'originale: se lo modifichi, qui si aggiorna.</p>'
            '<div class="ea"><button class="btn pri sm">' + ic("plus", "i xs") + 'Inserisci oggetto</button><button class="btn sm">Parti da «Moto parabolico»</button></div></div>')

CSS = THUMB_CSS + """
.maintabs{display:none}
.lv{flex:1;min-width:0;min-height:0;display:flex;flex-direction:column;background:var(--desk);border:1px solid var(--line);border-radius:var(--r-xl);overflow:hidden;position:relative;box-shadow:inset 0 1px 0 var(--hl)}
.tbar{display:flex;align-items:center;gap:6px;height:46px;margin:8px;padding:0 8px;background:var(--card-bg);border:1px solid var(--line);border-radius:var(--r-lg);box-shadow:inset 0 1px 0 var(--hl),var(--sh-card);flex:none;position:relative;z-index:3}
.sepv{width:1px;height:20px;background:var(--line2);margin:0 4px}.tfull{display:flex;gap:2px}.tb.tcomp{display:none}
.tb{display:inline-flex;align-items:center;gap:6px;height:32px;padding:0 10px;border-radius:var(--r-sm);color:var(--fg2);font:500 12.5px/1 var(--font)}.tb:hover{background:var(--hover);color:var(--fg)}.tb.on{background:var(--accent-soft);color:var(--accent)}
.tb kbd{display:none}.tb,.btn.sm{white-space:nowrap}.tbar .sp{flex:1}
.btn.sm{height:32px;padding:0 12px;font-size:12.5px;gap:6px}.btn.sm .i{width:14px;height:14px}.i.xs{width:13px;height:13px;flex:none}
.btn.ask{background:var(--accent-soft);color:var(--accent);border-color:var(--accent)}.btn .sh{display:none}
.canvas{position:relative;flex:1;min-height:0;overflow:hidden}.canvas>svg.grid{position:absolute;inset:0;width:100%;height:100%}
.world{position:absolute;left:0;top:0;width:1078px;height:742px;transform-origin:0 0;display:none}.world.on{display:block}
.edges{position:absolute;left:0;top:0;overflow:visible}
.group{position:absolute;border-radius:28px;border:1.5px dashed color-mix(in srgb,var(--s0) 45%,transparent);background:color-mix(in srgb,var(--s0) 5%,transparent)}
.group span{position:absolute;left:18px;top:-11px;display:inline-flex;align-items:center;gap:6px;padding:0 10px;height:22px;border-radius:999px;background:var(--desk);border:1px solid color-mix(in srgb,var(--s0) 40%,transparent);color:var(--fg2);font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;font-size:10.5px}
.bcard{position:absolute;background:var(--surface);border:1px solid var(--line2);border-top:3px solid var(--c);border-radius:var(--r-lg);box-shadow:inset 0 1px 0 var(--hl),var(--sh-card);padding:10px 12px 10px;display:flex;flex-direction:column;gap:7px;overflow:visible}
.bcard.sel{outline:2px solid var(--accent);outline-offset:-1px;box-shadow:0 0 0 4px var(--accent-soft),var(--sh-card)}
.hd{position:absolute;width:8px;height:8px;border-radius:50%;background:var(--surface);border:2px solid var(--accent)}.hd.n{left:calc(50% - 4px);top:-5px}.hd.s{left:calc(50% - 4px);bottom:-5px}.hd.w{top:calc(50% - 4px);left:-5px}.hd.e{top:calc(50% - 4px);right:-5px}
.bcard header{display:flex;align-items:center;gap:8px}.kic{display:grid;place-items:center;width:24px;height:24px;border-radius:7px;color:var(--c);background:color-mix(in srgb,var(--c) var(--soft),transparent);flex:none}
.ht{display:flex;flex-direction:column;min-width:0;flex:1}.ht .ke{font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--c);font-size:10px;line-height:12px}.ht b{font:600 13px/1.25 var(--font);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.ibtn.op{width:24px;height:24px;border-radius:7px}
.ex{margin:0;font:400 12.5px/1.5 var(--font);color:var(--fg2);display:-webkit-box;-webkit-line-clamp:3;-webkit-box-orient:vertical;overflow:hidden}.ex .math{color:var(--fg)}
.embs{display:flex;gap:6px;flex-wrap:wrap}.foot{display:flex;align-items:center;gap:8px;margin-top:auto;font:12px/1.2 var(--font);color:var(--fg2)}.foot .mt{flex:1;min-width:0}.mt b{color:var(--fg)}.tag{color:var(--fg3);font-size:12px}
.eqbig{flex:1;display:grid;place-items:center;font-size:17px;color:var(--fg)}.math.sm{font-size:12px}
.plot{background:var(--bg);border-radius:var(--r-sm);border:1px solid var(--line);overflow:hidden;flex:1;min-height:0}
.sl{display:grid;grid-template-columns:auto 1fr auto 1fr;align-items:center;gap:8px;font:12px/1 var(--font);color:var(--fg2)}.sl span:not(.trk){display:flex;gap:5px;align-items:baseline}.sl b{color:var(--fg);font-weight:600;font-variant-numeric:tabular-nums}
.trk{position:relative;height:4px;border-radius:2px;background:var(--raised)}.trk i{position:absolute;left:0;top:0;bottom:0;border-radius:2px;background:var(--k-grafico)}.trk u{position:absolute;top:-4px;width:12px;height:12px;border-radius:50%;background:var(--fg);margin-left:-6px;box-shadow:0 0 0 2px var(--surface)}
.vtx{font:500 11px var(--mono);color:var(--fg3)}
.play{display:inline-flex;align-items:center;gap:5px;height:26px;padding:0 11px;border-radius:999px;background:var(--k-sim);color:var(--onacc);font:700 11.5px/1 var(--font)}.play .i{fill:currentColor}
.pr{position:relative;display:inline-grid;place-items:center;flex:none}.pr svg{width:100%;height:100%}.pr b{position:absolute;font:600 9.5px/1 var(--font);color:var(--fg)}
.cas{display:inline-flex;align-items:center;gap:4px;height:20px;padding:0 8px;border-radius:999px;font:600 10.5px/1 var(--font);color:var(--ok);background:color-mix(in srgb,var(--ok) var(--soft),transparent)}.cas.gold{color:var(--gold);background:color-mix(in srgb,var(--gold) var(--soft),transparent)}
.epill{position:absolute;transform:translate(-50%,-50%);display:inline-flex;align-items:center;height:20px;padding:0 8px;border-radius:999px;background:var(--float);border:1px solid var(--rc);color:var(--rc);font:600 11px/1 var(--mono);white-space:nowrap}
.epill.calc{box-shadow:0 0 0 3px color-mix(in srgb,var(--gold) 14%,transparent)}
:root[data-theme=light] .lv{--desk:#E8EDF5;--r-applica:#7D5705;--r-vedi:#4B5465}
:root[data-theme=light] .edges path{stroke-width:1.9px;opacity:1}
:root[data-theme=light] .epill{color:var(--fg);background:var(--surface);border-color:var(--rc)}
:root[data-theme=light] .group{border-color:color-mix(in srgb,var(--s0) 75%,transparent);background:color-mix(in srgb,var(--s0) 8%,transparent)}
.proof{position:absolute;width:318px;padding:12px 14px;border-radius:var(--r-md);background:var(--float);border:1px solid var(--line2);box-shadow:inset 0 1px 0 var(--hl),var(--sh-float);display:flex;flex-direction:column;gap:8px;z-index:5;font:var(--small)}
.proof p{margin:0;color:var(--fg2)}.proof .math{color:var(--fg);font-size:13px}.pr-h{display:flex;justify-content:space-between;align-items:center}.pr-h b{font:600 12px var(--mono);color:var(--r-applica)}.pr-f{display:flex;gap:6px}.mut{color:var(--fg3)}
.mb{display:inline-flex;align-items:center;height:24px;padding:0 10px;border-radius:999px;background:var(--raised);border:1px solid var(--line2);font:600 11px/1 var(--font);color:var(--fg2)}
.mm{position:absolute;right:12px;bottom:12px;width:150px;padding:6px;background:var(--float);border:1px solid var(--line2);border-radius:var(--r-md);box-shadow:inset 0 1px 0 var(--hl),var(--sh-card);z-index:3;display:flex;flex-direction:column;gap:4px}
.mmap{position:relative;height:88px;background:var(--bg);border-radius:10px;overflow:hidden}.mmap i{position:absolute;border-radius:2px;opacity:.85}.mmap u{position:absolute;inset:2px;border:1.5px solid var(--accent);border-radius:4px}
.zoom{display:flex;align-items:center;justify-content:space-between}.zoom b{font:600 11.5px var(--font);font-variant-numeric:tabular-nums}.zoom .ibtn{width:24px;height:22px}
.ghost{position:absolute;border:2px dashed var(--accent);border-radius:var(--r-lg);background:var(--accent-soft);display:flex;flex-direction:column;align-items:center;justify-content:center;gap:6px;color:var(--fg);font:600 13px var(--font)}.ghost span{display:flex;gap:6px;align-items:center}.ghost em{font:var(--small);font-style:normal;color:var(--accent)}
.cmenu{display:none;position:absolute;left:228px;top:62px;width:330px;padding:8px;border-radius:var(--r-md);background:var(--float);border:1px solid var(--line2);box-shadow:inset 0 1px 0 var(--hl),var(--sh-float);z-index:8;flex-direction:column;gap:1px}
.cm-h{font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3);padding:6px 8px;font-size:10.5px}
.cm-i{display:grid;grid-template-columns:58px 92px 1fr;align-items:center;height:30px;padding:0 8px;border-radius:var(--r-xs);font:var(--small)}.cm-i:hover,.cm-i.on{background:var(--hover)}.cm-i b{font:600 12px var(--mono)}.cm-i span{color:var(--fg3);font-size:12px}
.show-menu .cmenu{display:flex}
.empty{position:absolute;inset:0;display:none;flex-direction:column;align-items:center;justify-content:center;text-align:center;gap:10px;padding:0 24px}.empty.on{display:flex}.empty h3{font:var(--title);margin:4px 0 0}.empty p{max-width:52ch;color:var(--fg2);font:var(--body);margin:0}.ea{display:flex;gap:8px;margin-top:6px}
.dropnote{position:absolute;left:50%;top:14px;transform:translateX(-50%);padding:7px 14px;border-radius:999px;background:var(--float);border:1px solid var(--accent);color:var(--accent);font:600 12px var(--font);z-index:4;display:none}.dragging .dropnote{display:block}
@media (max-width:900px){
 .tfull,.tbar .lg{display:none}.btn .sh{display:inline}.tbar #ttree{display:none}.mm{width:auto;flex-direction:row;align-items:center;padding:4px 8px;right:8px;bottom:8px}.mmap{display:none}
 .world{transform:scale(.72)}.cmenu{left:84px}.tb.tcomp{display:inline-flex}
}
"""

JS = """
const tok=h.slice(1).split(',');const st=tok.find(t=>['lavagna','prova','connettore','disponi','trascinamento','vuota'].includes(t))||'lavagna';
const cv=$('.canvas'),wA=$('.world[data-l=A]'),wB=$('.world[data-l=B]'),wG=$('.world[data-l=G]'),wP=$('.world[data-l=P]');
function layout(w){$$('.world').forEach(x=>x.classList.toggle('on',x===w));$('.empty').classList.toggle('on',false)}
layout(st==='disponi'?wB:st==='prova'?wP:st==='trascinamento'?wG:wA);
if(st==='vuota'){$$('.world').forEach(x=>x.classList.remove('on'));$('.empty').classList.add('on');$('.mm').style.display='none'}
if(st==='connettore')win.classList.add('show-menu');
if(st==='trascinamento')win.classList.add('dragging');
$('#conn').onclick=()=>win.classList.toggle('show-menu');
$('#disp').onclick=()=>layout(wA.classList.contains('on')?wB:wA);
$('#ttree').onclick=()=>{const t=$('.tree');t.style.display=t.style.display==='none'?'':'none'};
function zoom(){const s=getComputedStyle($('.world.on')||wA).transform;const z=s==='none'?1:parseFloat(s.split('(')[1]);$('#zv').textContent=Math.round(z*100)+'%'}
zoom();addEventListener('resize',zoom);
"""

def build():
    grid = '<svg class="grid" aria-hidden="true"><defs><pattern id="dots" width="24" height="24" patternUnits="userSpaceOnUse"><circle cx="1" cy="1" r="1" style="fill:var(--line2)"/></pattern></defs><rect width="100%" height="100%" fill="url(#dots)"/></svg>'
    lv = ('<div class="lv">' + toolbar() + conn_menu() + '<div class="canvas">' + grid + world("A") + world("B").replace('data-l="B"', 'data-l="B"') +
          world("A", skip=("c6",), ghost=True).replace('data-l="A"', 'data-l="G"') + world("A", proof=True).replace('data-l="A"', 'data-l="P"') + empty_canvas() +
          '<div class="dropnote">Trascina sulla lavagna · rilascia per inserire</div>' + minimap("A") + '</div></div>')
    tr = tree_html("lv")
    cr = crumb("Quaderno", "Fisica 1", "Cinematica", "!Lavagna «Sintesi Moto del Proiettile»")
    out = page("Athena vault · Tavola 6 · Lavagna", cr, tr, lv, CSS, JS, extra_body=markers())
    OUT.write_text(out); print(OUT, len(out))

if __name__ == "__main__":
    build()
