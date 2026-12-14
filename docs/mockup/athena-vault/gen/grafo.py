#!/usr/bin/env python3
"""Genera grafo-globale.html (V-03, Tavola 2). Uso: python3 gen/grafo.py  (scrive ../grafo-globale.html e ../grafo-locale.html)."""
import json
import math
import random
from collections import Counter, defaultdict
from pathlib import Path

import grafo_data as G
from grafo_common import *  # noqa

OUT = Path(__file__).resolve().parents[1]
W, H = G.W, G.H


def tw(s, size=12.5, k=.56):
    return len(s) * size * k


# ------------------------------------------------------------------------------------------------ dati derivati
def prepare():
    d = G.build()
    boxes, cent = G.layout(d)
    d["boxes"], d["cent"] = boxes, cent
    nodes, edges, by_id = d["nodes"], d["edges"], d["by_id"]
    rnd = random.Random(G.SEED + 5)
    mu = dict(fisica=.64, analisi=.77, geometria=.71)
    for nd in nodes:
        if not nd["real"]:
            nd["p"] = None
            continue
        p = max(.08, min(.99, rnd.gauss(mu[nd["m"]], .21)))
        nd["p"] = round(p * 100)
    mp = next(n for n in nodes if n["name"] == "Moto parabolico")
    mp["p"] = 78
    next(n for n in nodes if n["name"] == "Equazione della traiettoria")["p"] = 84
    next(n for n in nodes if n["name"] == "Traiettoria del proiettile")["p"] = 91
    d["mp"] = mp
    # frontiera: note con prerequisiti tutti solidi e padronanza ancora incompleta
    req = defaultdict(list)
    for e in edges:
        if e["rel"] == "richiede":
            req[e["a"]].append(e["b"])
    cand = [n for n in nodes if n["real"] and n["kind"] in ("nota", "esercizio") and n["p"] < 80 and req[n["id"]]
            and all((by_id[t]["p"] or 0) >= 80 for t in req[n["id"]] if by_id[t]["real"]) and n["id"] != mp["id"]]
    rnd2 = random.Random(G.SEED + 9)
    rnd2.shuffle(cand)
    d["frontiera"] = {n["id"] for n in cand[:5]}
    due = [n for n in nodes if n["real"] and n["kind"] in ("nota", "esercizio", "eq", "svolti", "schema", "glossario", "formulario")
           and 40 <= n["p"] < 92]
    rnd2.shuffle(due)
    d["due"] = {n["id"] for n in due[:13]}
    d["due"].add(mp["id"])
    # prerequisiti transitivi di Moto parabolico (richiede), con profondità
    depth, queue = {mp["id"]: 0}, [mp["id"]]
    while queue:
        u = queue.pop(0)
        for t in req[u]:
            if t not in depth:
                depth[t] = depth[u] + 1
                queue.append(t)
    d["pre"] = depth
    return d


def band(p):
    return "ok" if p >= 80 else "mid" if p >= 50 else "lo"


# ------------------------------------------------------------------------------------------------ SVG
def _hits(pts, rects):
    return sum(1 for x, y in pts if any(rx <= x <= rx + rw and ry <= y <= ry + rh for rx, ry, rw, rh in rects))


def edge_path(a, b, kind, sign, avoid=()):
    x1, y1, x2, y2 = a["x"], a["y"], b["x"], b["y"]
    dx, dy = x2 - x1, y2 - y1
    L = math.hypot(dx, dy) or 1
    ux, uy = dx / L, dy / L
    ra = a["r"] + 1.5
    rb = b["r"] + (3.5 if kind else 2.0)
    sx, sy = x1 + ux * ra, y1 + uy * ra
    ex, ey = x2 - ux * rb, y2 - uy * rb
    k = kind
    if k == "intra":
        return f"M{sx:.1f} {sy:.1f}L{ex:.1f} {ey:.1f}", ((sx + ex) / 2, (sy + ey) / 2)
    base = (.12 if k == "folder" else .2) * sign
    best = None
    for mult in (1, -1, 1.7, -1.7, 2.5, -2.5, 3.4, -3.4):   # l'arco gira attorno ai super-nodi (margine incluso nei rettangoli)
        bow = base * mult * L
        cx, cy = (x1 + x2) / 2 - uy * bow, (y1 + y2) / 2 + ux * bow
        pts = [((1 - t) ** 2 * sx + 2 * t * (1 - t) * cx + t * t * ex, (1 - t) ** 2 * sy + 2 * t * (1 - t) * cy + t * t * ey) for t in [i / 30 for i in range(1, 30)]]
        n = _hits(pts, avoid)
        if best is None or n < best[0]:
            best = (n, cx, cy)
        if n == 0:
            break
    _, cx, cy = best
    mx, my = .25 * sx + .5 * cx + .25 * ex, .25 * sy + .5 * cy + .25 * ey
    return f"M{sx:.1f} {sy:.1f}Q{cx:.1f} {cy:.1f} {ex:.1f} {ey:.1f}", (mx, my)


def render_world(d):
    nodes, edges, by_id, folders, boxes, cent = d["nodes"], d["edges"], d["by_id"], d["folders"], d["boxes"], d["cent"]
    deg = d["deg"]
    closed = {n for n, f in folders.items() if f["closed"]}
    out = []
    # --- involucri delle materie e intestazioni
    hullsvg = []
    for m, (x, y, w, h) in G.HULLS.items():
        tot = sum(1 for n in nodes if n["m"] == m and n["real"])
        label = f"{G.MATERIA_NAME[m].upper()} · {tot} oggetti"
        pw = tw(label, 11.5, .64) + 34
        hullsvg.append(
            f'<g class="hull m-{m}" data-m="{m}"><rect class="hr" x="{x}" y="{y}" width="{w}" height="{h}" rx="28"/>'
            f'<g class="hh"><rect x="{x + 12}" y="{y + 9}" width="{pw:.0f}" height="26" rx="13"/><circle cx="{x + 26}" cy="{y + 22}" r="4.5"/>'
            f'<text x="{x + 38}" y="{y + 26}">{label}</text></g>'
            f'<g class="hb" role="button" tabindex="0" data-m="{m}"><rect x="{x + 12 + pw + 8:.0f}" y="{y + 9}" width="86" height="26" rx="13"/>'
            f'<text x="{x + 12 + pw + 51:.0f}" y="{y + 26}" text-anchor="middle">− Comprimi</text></g></g>')
    out.append("".join(hullsvg))
    # --- riquadri delle cartelle
    fb = []
    for fname, (bx, by, bw, bh) in boxes.items():
        f = folders[fname]
        lab = f'{fname.upper()} · {f["n"]}'
        if tw(lab, 10.5, .68) > bw - 14:
            lab = f'{fname.upper()[:max(4, int((bw - 40) / 7.3))].rstrip()}… · {f["n"]}'
        fb.append(f'<g class="fb m-{f["m"]}" data-m="{f["m"]}" data-f="{fname}"><rect x="{bx:.0f}" y="{by:.0f}" width="{bw:.0f}" height="{bh:.0f}" rx="12"/>'
                  f'<text x="{bx + 10:.0f}" y="{by + 14:.0f}">{lab}</text></g>')
    out.append("".join(fb))
    # --- archi
    d["savoid"] = []
    for fname_, f_ in folders.items():
        if f_["closed"]:
            cx_, cy_ = cent[fname_]
            wd_ = max(128, tw(fname_, 12.5, .56) + 56)
            d["savoid"].append((cx_ - wd_ / 2 - 14, cy_ - 18 - 14, wd_ + 5 + 28, 36 + 5 + 28))
    esvg, adj = [], defaultdict(set)
    agg = defaultdict(lambda: Counter())
    for e in edges:
        a, b = by_id[e["a"]], by_id[e["b"]]
        adj[e["a"]].add(e["b"])
        adj[e["b"]].add(e["a"])
        ca, cb = a["f"] in closed, b["f"] in closed
        if ca or cb:
            ua = "F:" + a["f"] if ca else a["id"]
            ub = "F:" + b["f"] if cb else b["id"]
            if ua != ub:
                agg[tuple(sorted((ua, ub)))][e["rel"]] += 1
            continue
        if a["f"] == b["f"]:
            kind, cls = "intra", "ea"
        elif a["m"] == b["m"]:
            kind, cls = "folder", "ed"
        else:
            kind, cls = "inter", "ec"
        if kind != "inter" and e["rel"] in ("richiede", "incorpora") and kind != "intra":
            cls = "eb"
        elif kind == "intra" and e["rel"] in ("richiede", "incorpora"):
            cls = "eb"
        sign = 1 if int(e["a"][1:]) % 2 else -1
        path, (mx, my) = edge_path(a, b, kind if kind != "intra" else "intra", sign, d["savoid"])
        extra = ""
        if e["o"] == "c":
            extra += f'<circle class="cd" cx="{mx:.1f}" cy="{my:.1f}" r="2.5"/>'
        if e["rel"] == "contraddice":
            extra += f'<path class="xx" d="M{mx - 3:.1f} {my - 3:.1f}l6 6m0-6l-6 6"/>'
        esvg.append(f'<g class="e {cls} r-{e["rel"]} o-{e["o"]}" data-a="{e["a"]}" data-b="{e["b"]}" data-r="{e["rel"]}" data-o="{e["o"]}">'
                    f'<path d="{path}"/>{extra}</g>')
    # archi aggregati verso i super-nodi (spessore ∝ ln(peso))
    ad = []
    for (ua, ub), cnt in agg.items():
        def pos(u):
            if u.startswith("F:"):
                return cent[u[2:]], 20
            n = by_id[u]
            return (n["x"], n["y"]), n["r"] + 2
        (xa, ya), ra = pos(ua)
        (xb, yb), rb = pos(ub)
        dx, dy = xb - xa, yb - ya
        L = math.hypot(dx, dy) or 1
        ux, uy = dx / L, dy / L
        bow = .1 * L
        cx, cy = (xa + xb) / 2 - uy * bow, (ya + yb) / 2 + ux * bow
        rel = cnt.most_common(1)[0][0]
        w = sum(cnt.values())
        ad.append(f'<path class="ad r-{rel}" data-ea="{ua}" data-eb="{ub}" data-r="{rel}" style="stroke-width:{1 + 1.15 * math.log(1 + w):.1f}px" '
                  f'd="M{xa + ux * ra:.1f} {ya + uy * ra:.1f}Q{cx:.1f} {cy:.1f} {xb - ux * rb:.1f} {yb - uy * rb:.1f}"><title>{w} collegamenti aggregati</title></path>')
    out.append(f'<g class="edges">{"".join(esvg)}{"".join(ad)}</g>')
    # --- archi aggregati fra cartelle (solo per le materie compresse)
    fag = defaultdict(Counter)
    for e in edges:
        a, b = by_id[e["a"]], by_id[e["b"]]
        if a["f"] != b["f"]:
            fag[tuple(sorted((a["f"], b["f"])))][e["rel"]] += 1
    ags = []
    for (fa, fb_), cnt in fag.items():
        (xa, ya), (xb, yb) = cent[fa], cent[fb_]
        w = sum(cnt.values())
        rel = cnt.most_common(1)[0][0]
        ags.append(f'<path class="ag r-{rel}" data-ma="{folders[fa]["m"]}" data-mb="{folders[fb_]["m"]}" data-fa="{fa}" data-fb="{fb_}" '
                   f'style="stroke-width:{1 + 1.15 * math.log(1 + w):.1f}px" d="M{xa:.1f} {ya:.1f}L{xb:.1f} {yb:.1f}"/>')
    out.append(f'<g class="aggs">{"".join(ags)}</g>')
    # --- super-nodi (cartelle chiuse + varianti per le materie compresse)
    sns = []
    for fname, f in folders.items():
        cx, cy = cent[fname]
        label = fname
        wd = max(128, tw(label, 12.5, .56) + 56)
        cls = "sn" + ("" if f["closed"] else " alt")
        sns.append(f'<g class="{cls} m-{f["m"]}" data-m="{f["m"]}" data-f="{fname}" data-id="F:{fname}" tabindex="0">'
                   f'<rect class="b2" x="{cx - wd / 2 + 5:.1f}" y="{cy - 18 + 5:.1f}" width="{wd:.0f}" height="36" rx="9"/>'
                   f'<rect class="b1" x="{cx - wd / 2 + 2.5:.1f}" y="{cy - 18 + 2.5:.1f}" width="{wd:.0f}" height="36" rx="9"/>'
                   f'<rect class="b0" x="{cx - wd / 2:.1f}" y="{cy - 18:.1f}" width="{wd:.0f}" height="36" rx="9"/>'
                   f'<text class="sl" x="{cx - wd / 2 + 12:.1f}" y="{cy + 4.5:.1f}">{label}</text>'
                   f'<text class="sc" x="{cx + wd / 2 - 10:.1f}" y="{cy + 4.5:.1f}" text-anchor="end">{f["n"]}</text>'
                   f'<title>{label} · {f["n"]} oggetti (cartella chiusa) · clic per espandere</title></g>')
    out.append(f'<g class="supers">{"".join(sns)}</g>')
    # --- nodi
    obst = []   # cerchi per le etichette
    nsvg = []
    for nd in nodes:
        if nd["f"] in closed:
            continue
        x, y, r, k = nd["x"], nd["y"], nd["r"], nd["kind"]
        obst.append((x, y, r + 3))
    rank = sorted([n for n in nodes if n["f"] not in closed and n["real"]], key=lambda n: -deg[n["id"]])
    placed, labelled = [], {}
    # ostacoli rettangolari: intestazioni di involucri e cartelle
    rects = []
    for m, (x, y, w, h) in G.HULLS.items():
        rects.append((x + 8, y + 6, 260, 32))
    for fname, (bx, by, bw, bh) in boxes.items():
        rects.append((bx + 6, by + 2, tw(fname.upper() + " · 00", 10.5, .66) + 8, 16))
        if folders[fname]["closed"]:
            cx, cy = cent[fname]
            rects.append((cx - 90, cy - 22, 190, 46))

    def hit(r1, r2):
        return not (r1[0] + r1[2] <= r2[0] or r2[0] + r2[2] <= r1[0] or r1[1] + r1[3] <= r2[1] or r2[1] + r2[3] <= r1[1])

    def try_place(nd, text, size, extra_obst=(), cands=None):
        w, h = tw(text, size, .58) + 12, 17
        x, y, r = nd["x"], nd["y"], nd["r"]
        opts = []
        for ex in (0, 7, 14, 22, 30, 40, 52, 66):
            opts += [(x + r + 5 + ex, y - h / 2), (x - r - 5 - ex - w, y - h / 2), (x - w / 2, y - r - 6 - ex - h), (x - w / 2, y + r + 6 + ex),
                     (x + r + 3 + ex, y - r - h - ex / 2), (x - r - 3 - ex - w, y - r - h - ex / 2), (x + r + 3 + ex, y + r + ex / 2), (x - r - 3 - ex - w, y + r + ex / 2)]
        for bx, by in opts:
            box = (bx, by, w, h)
            if bx < 4 or by < 4 or bx + w > W - 4 or by + h > H - 4:
                continue
            fx, fy, fw, fh = boxes[nd["f"]]   # l'etichetta sta dentro la cartella del suo nodo, sotto l'intestazione
            if bx < fx + 4 or bx + w > fx + fw - 4 or by < fy + 20 or by + h > fy + fh - 4:
                continue
            if any(hit(box, p) for p in placed) or any(hit(box, q) for q in rects):
                continue
            if any(hit(box, (ox - orr, oy - orr, 2 * orr, 2 * orr)) for ox, oy, orr in obst if (ox, oy) != (x, y)):
                continue
            placed.append(box)
            return box
        return None

    nlab = 0
    prio = [n for n in rank if n["name"] in ("Moto parabolico", "Derivata prima", "Formulario Cinematica", "Secondo principio")]
    for nd in prio + [n for n in rank if n not in prio]:
        if nlab >= 18:
            break
        box = try_place(nd, nd["name"], 12.5)
        if box:
            labelled[nd["id"]] = box
            nlab += 1
    flags = {}
    for nd in [n for n in nodes if n["kind"] == "concetto"]:
        box = try_place(nd, "＋ " + nd["name"], 11.5)
        if box:
            flags[nd["id"]] = box
    d["labelled"] = labelled
    for nd in nodes:
        if nd["f"] in closed:
            continue
        x, y, r, k = nd["x"], nd["y"], nd["r"], nd["kind"]
        p = nd["p"]
        cls = f'n k-{k} m-{nd["m"]}' + (" fr" if nd["id"] in d["frontiera"] else "") + (" due" if nd["id"] in d["due"] else "")
        if p is not None:
            cls += f" b-{band(p)}"
        f = folders[nd["f"]]
        path = f'{G.MATERIA_NAME[nd["m"]]} › {nd["f"]}'
        title = f'{nd["name"]} · {KIND_NAME[k]}' + (f' · {p}%' if p is not None else "") + f" · {path}"
        halo = f'<circle class="halo h2" cx="{x:.1f}" cy="{y:.1f}" r="{r + 8:.1f}"/><circle class="halo h1" cx="{x:.1f}" cy="{y:.1f}" r="{r + 4:.1f}"/>'
        ring = ""
        if p is not None:
            rr = r + (3.2 if r >= 6 else 2.6)
            C = 2 * math.pi * rr
            sw = 2.5 if r >= 6 else 2
            ring = (f'<g class="rg"><circle class="trk" cx="{x:.1f}" cy="{y:.1f}" r="{rr:.1f}" style="stroke-width:{sw}px"/>'
                    f'<circle class="arc" cx="{x:.1f}" cy="{y:.1f}" r="{rr:.1f}" style="stroke-width:{sw}px" stroke-dasharray="{C * p / 100:.1f} {C:.1f}" '
                    f'transform="rotate(-90 {x:.1f} {y:.1f})"/></g>'
                    f'<circle class="dr" cx="{x:.1f}" cy="{y:.1f}" r="{rr + 1:.1f}"/>')
            if nd["id"] in d["frontiera"]:
                ring += (f'<circle class="fr1" cx="{x:.1f}" cy="{y:.1f}" r="{rr + 3.4:.1f}"/><circle class="fr2" cx="{x:.1f}" cy="{y:.1f}" r="{rr + 6.6:.1f}"/>')
        sh = shape(k, x, y, r)
        lab = ""
        if nd["id"] in labelled:
            bx, by, w, h = labelled[nd["id"]]
            lab = (f'<g class="lb"><rect x="{bx:.1f}" y="{by:.1f}" width="{w:.1f}" height="{h}" rx="4"/>'
                   f'<text x="{bx + 6:.1f}" y="{by + 12.6:.1f}">{nd["name"]}</text></g>')
        if nd["id"] in flags:
            bx, by, w, h = flags[nd["id"]]
            lab += (f'<g class="flag"><rect x="{bx:.1f}" y="{by:.1f}" width="{w:.1f}" height="{h}" rx="4"/>'
                    f'<text x="{bx + 6:.1f}" y="{by + 12.2:.1f}">＋ {nd["name"]}</text></g>')
        # etichetta per l'evidenziazione (visibile solo nel vicinato di un nodo in hover)
        hw = tw(nd["name"], 12.5, .58) + 12
        hx = x + r + 5 if x + r + 5 + hw < W - 4 else x - r - 5 - hw
        hl = (f'<g class="hl"><rect x="{hx:.1f}" y="{y - 8.5:.1f}" width="{hw:.1f}" height="17" rx="4"/>'
              f'<text x="{hx + 6:.1f}" y="{y + 4.1:.1f}">{nd["name"]}</text></g>')
        nsvg.append(f'<g class="{cls}" id="{nd["id"]}" data-id="{nd["id"]}" data-k="{k}" data-m="{nd["m"]}" data-f="{nd["f"]}" '
                    f'data-n="{nd["name"]}" data-t="{KIND_NAME[k]}" data-pa="{path}"' + (f' data-p="{p}"' if p is not None else "") + f' tabindex="0">'
                    f'<title>{title}</title>{halo}{ring}{sh}{lab}{hl}</g>')
    out.append(f'<g class="nodes">{"".join(nsvg)}</g>')
    return "".join(out), adj


# ------------------------------------------------------------------------------------------------ miniature curate
def parabola_mini():
    g, v0, th = 9.81, 14.0, math.radians(55)
    xs = [i * 0.25 for i in range(0, 80)]
    pts = []
    for x in xs:
        y = x * math.tan(th) - g * x * x / (2 * v0 * v0 * math.cos(th) ** 2)
        if y < 0:
            break
        pts.append((x, y))
    xm, ym = pts[-1][0], max(p[1] for p in pts)
    sx, sy = 280 / xm, 56 / ym
    pl = " ".join(f"{20 + x * sx:.1f},{70 - y * sy:.1f}" for x, y in pts)
    return (f'<svg viewBox="0 0 320 84" width="100%" height="84"><path d="M20 70H306M20 70V6" class="ax"/><polyline points="{pl}" class="cv"/>'
            f'<circle cx="{20 + pts[0][0] * sx:.1f}" cy="{70 - pts[0][1] * sy:.1f}" r="3" class="pt"/>'
            f'<text x="302" y="82" text-anchor="end" class="axl">x (m)</text><text x="26" y="12" class="axl">y (m)</text></svg>')


MINI = {
    "Moto parabolico": '<div class="mf"><span class="math"><i>y</i> = <i>x</i> tan <i>θ</i> − <i>g x</i>² / (2 <i>v</i>₀² cos² <i>θ</i>)</span></div>'
                       '<div class="mn">incorpora «Traiettoria del proiettile», «Equazione della traiettoria» e la sezione «Componenti della velocità»</div>',
    "Equazione della traiettoria": '<div class="mf"><span class="math"><i>y</i> = <i>x</i> tan <i>θ</i> − <i>g x</i>² / (2 <i>v</i>₀² cos² <i>θ</i>)</span></div>',
    "Traiettoria del proiettile": "@parabola",
    "Pendolo semplice": '<svg viewBox="0 0 320 84" width="100%" height="84"><path d="M160 6V8" class="ax"/><line x1="160" y1="8" x2="214" y2="58" class="ax"/><path d="M160 54A46 46 0 0 1 182 48" class="ax" style="stroke-dasharray:3 3"/><circle cx="214" cy="60" r="8" class="pt"/><path d="M118 8H202" class="ax"/><text x="172" y="40" class="axl">θ</text><text x="196" y="30" class="axl">L = 1,2 m</text></svg>',
}


# ------------------------------------------------------------------------------------------------ pagina
CSS = r"""
:root{--hullmix:4%}
:root[data-theme=light]{--hullmix:4%}
.math{font-family:"STIX Two Math","Cambria Math","Latin Modern Math",Georgia,"Times New Roman",serif;font-style:normal;font-size:1.08em}
.math i{font-style:italic}
.gmain{flex:1;min-width:0;display:flex;flex-direction:column;gap:12px;padding:12px;overflow:hidden}
.gbar,.sbar{flex:none;display:flex;align-items:center;gap:10px;padding:0 12px;background:var(--card-bg);border:1px solid var(--line);
  border-radius:var(--r-lg);box-shadow:inset 0 1px 0 var(--hl),var(--sh-card)}
.gbar{min-height:48px}.sbar{min-height:42px;gap:12px}
.sf{display:flex;align-items:center;gap:8px;height:32px;width:240px;flex:none;padding:0 10px;border-radius:var(--r-sm);background:var(--raised);border:1px solid var(--line);color:var(--fg3)}
.sf input{flex:1;min-width:0;background:none;border:0;outline:0;font:var(--small);color:var(--fg)}
.sf input::placeholder{color:var(--fg3)}
.sf .i{width:15px;height:15px}
.vs{width:1px;height:22px;background:var(--line2);flex:none}
.sp{flex:1}
.mc{display:inline-flex;align-items:center;gap:7px;height:28px;padding:0 11px;border-radius:999px;background:var(--raised);border:1px solid var(--line);font:500 12.5px/1 var(--font);color:var(--fg)}
.mc i{width:9px;height:9px;border-radius:50%;background:var(--m)}
.mc b{font:500 11.5px/1 var(--mono);color:var(--fg3);font-variant-numeric:tabular-nums}
.mc[aria-pressed=false]{opacity:.42}
.mc:hover{border-color:var(--line2)}
.m-fisica{--m:var(--s-fisica)}.m-analisi{--m:var(--s-analisi)}.m-geometria{--m:var(--s-geometria)}
.btn.sm{height:30px;padding:0 12px;font-size:12.5px}
.btn.sm .i{width:14px;height:14px}
.gbody{flex:1;min-height:0;display:flex;gap:12px;position:relative}
.legend{width:256px;flex:none;background:var(--card-bg);border:1px solid var(--line);border-radius:var(--r-xl);box-shadow:inset 0 1px 0 var(--hl),var(--sh-card);
  padding:12px;display:flex;flex-direction:column;gap:6px;overflow:auto}
.legend h5{margin:8px 2px 2px;font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3);display:flex;justify-content:space-between}
.legend h5:first-of-type{margin-top:2px}
.lt{display:flex;gap:6px}
.lt .seg{flex:1}.lt .seg button{flex:1;padding:5px 8px}
.lgrid{display:grid;grid-template-columns:1fr 1fr;gap:5px}
.lc{display:flex;align-items:center;gap:6px;height:26px;padding:0 7px;border-radius:7px;background:var(--raised);border:1px solid transparent;font:500 12px/1 var(--font);color:var(--fg);min-width:0;text-align:left}
.lc span{flex:1;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.lc b{font:500 11px/1 var(--mono);color:var(--fg3);font-variant-numeric:tabular-nums}
.lc:hover{border-color:var(--line2)}
.lc[aria-pressed=false]{opacity:.38;border:1px dashed var(--line2);background:transparent}
.lsh{flex:none;overflow:visible}
.lsh .sh{fill:var(--k);stroke:none}.lsh .dk{stroke:var(--raised);fill:none;stroke-width:1}.lsh .dk.f{fill:var(--raised)}
.lsh .ring-c{fill:none;stroke:var(--k);stroke-width:1.5;stroke-dasharray:2.4 1.6}
.lsh .ghost{fill:none;stroke:var(--fg3);stroke-width:1.3;stroke-dasharray:2 2}
.lr{display:flex;align-items:center;gap:8px;height:24px;padding:0 6px;border-radius:7px;font:500 12px/1 var(--font);color:var(--fg2);text-align:left;width:100%;border:1px solid transparent}
.lr span{flex:1}.lr b{font:500 11px/1 var(--mono);color:var(--fg3);font-variant-numeric:tabular-nums}
.lr:hover{background:var(--hover);color:var(--fg)}
.lr[aria-pressed=false]{opacity:.38;text-decoration:line-through}
.lr svg{flex:none}
.lr .smp{stroke:var(--r);fill:none;stroke-linecap:round}
.lr.cas span{color:var(--gold)}
.cv{position:relative;flex:1;min-width:0;background:var(--desk);border:1px solid var(--line);border-radius:var(--r-xl);overflow:hidden;box-shadow:inset 0 1px 0 var(--hl)}
.cv>svg#g{position:absolute;inset:0;width:100%;height:100%;display:block}
.sbar .seg button{white-space:nowrap}
.sbar .seg b{font:500 11px/1 var(--mono);color:var(--fg3);margin-left:5px;font-variant-numeric:tabular-nums}
.slg{display:none;align-items:center;gap:14px;flex-wrap:wrap;font:var(--small);color:var(--fg2)}
.slg.on{display:flex}
.slg i{display:inline-block;width:10px;height:10px;border-radius:50%;margin-right:6px;vertical-align:-1px}
.slg i.ok{background:var(--ok)}.slg i.mid{background:var(--gold)}.slg i.lo{background:var(--err)}
.slg i.dsh{background:none;border:1.5px dashed var(--warn)}
.slg i.dbl{background:none;border:1.5px solid var(--accent);box-shadow:0 0 0 2px var(--bg),0 0 0 3.5px var(--accent)}
.slg i.wr{background:none;border:2px solid var(--warn)}
.slg b{font-weight:600;color:var(--fg);font-variant-numeric:tabular-nums}
/* controlli sulla tela */
.zoom{position:absolute;right:12px;bottom:12px;display:flex;gap:6px;align-items:center}
.zoom .grp{display:flex;align-items:center;background:var(--float);border:1px solid var(--line2);border-radius:999px;box-shadow:inset 0 1px 0 var(--hl),var(--sh-card);padding:2px}
.zoom .grp .ibtn{width:28px;height:28px;border-radius:50%}
.zoom .grp span{font:500 12px/1 var(--mono);color:var(--fg2);padding:0 4px;font-variant-numeric:tabular-nums}
.lgbtn{display:none;position:absolute;left:10px;top:10px;z-index:6;height:32px;padding:0 12px;gap:8px;align-items:center;border-radius:999px;background:var(--float);border:1px solid var(--line2);
  box-shadow:inset 0 1px 0 var(--hl),var(--sh-card);font:600 12.5px/1 var(--font);color:var(--fg)}
.lgbtn .i{width:15px;height:15px}
.offhint{display:none;position:absolute;right:10px;top:10px;height:30px;padding:0 12px;align-items:center;gap:8px;border-radius:999px;background:var(--float);border:1px solid var(--line2);font:500 12px/1 var(--font);color:var(--fg2)}
.legend.min{width:44px;padding:8px 6px;overflow:hidden}.legend.min>*:not(.lh){display:none}
.lh{display:flex;align-items:center;justify-content:space-between}
.lh .ibtn{width:26px;height:26px}
.legend.min .lh{flex-direction:column;gap:10px}
.legend.min .lh .t{display:none}
/* mondo SVG */
#g text{font-family:var(--font)}
.hull .hr{fill:color-mix(in srgb,var(--m) var(--hullmix),transparent);stroke:color-mix(in srgb,var(--m) 24%,transparent);stroke-width:1}
.hull .hh rect{fill:color-mix(in srgb,var(--m) 16%,var(--desk));stroke:color-mix(in srgb,var(--m) 34%,transparent)}
.hull .hh circle{fill:var(--m)}
.hull .hh text{fill:var(--fg);font:600 11.5px/1 var(--font);letter-spacing:.05em}
.hull .hb{cursor:pointer}.hull .hb rect{fill:transparent;stroke:var(--line2)}.hull .hb:hover rect{fill:var(--hover)}
.hull .hb text{fill:var(--fg2);font:500 11.5px/1 var(--font)}
.fb rect{fill:none;stroke:var(--line);stroke-width:1}
.fb text{fill:var(--fg3);font:600 10.5px/1 var(--font);letter-spacing:.06em}
.e path{fill:none;stroke:var(--r);stroke-linecap:round}
.e.ea path{stroke-width:1.1px;opacity:.32}
.e.eb path{stroke-width:1.6px;opacity:.55}
.e.ed path{stroke-width:1.2px;opacity:.42}
.e.ec path{stroke-width:1.8px;opacity:.65}
.e.o-c path{stroke-dasharray:6 4}
.e.r-esempio path{stroke-dasharray:3 4}.e.r-contraddice path{stroke-dasharray:4 3}.e.r-vedi path{stroke-dasharray:2 4}
.e .cd{fill:var(--r)}
.e .xx{stroke:var(--r);stroke-width:1.6;fill:none;opacity:1}
.ad{fill:none;stroke:var(--r);opacity:.5;stroke-linecap:round}
.ag{fill:none;stroke:var(--r);opacity:.5;display:none}
.e,.ad{pointer-events:none}
.arrows .e.r-cita path{marker-end:url(#m-cita)}
.arrows .e.r-incorpora path{marker-end:url(#m-incorpora);marker-start:url(#m-incorpora-s)}
.arrows .e.r-richiede path{marker-end:url(#m-richiede)}
.arrows .e.r-applica path{marker-end:url(#m-applica)}
.arrows .e.r-deriva path{marker-end:url(#m-deriva)}
.arrows .e.r-caso path{marker-end:url(#m-caso)}
.arrows .e.r-esempio path{marker-end:url(#m-esempio)}
.arrows .e.r-contraddice path{marker-end:url(#m-contraddice);marker-start:url(#m-contraddice)}
.n .sh{fill:var(--k);stroke:var(--desk);stroke-width:1.5;stroke-linejoin:round}
:root[data-theme=light] .n .sh{stroke:color-mix(in srgb,var(--k) 45%,#0B1020);stroke-width:1.3}
.n .dk{fill:none;stroke:var(--desk);stroke-width:1.1}.n .dk.f{fill:var(--desk);stroke:none}
.n:not(.hub) .sh{fill-opacity:1}
.n .ring-c{fill:var(--desk);stroke:var(--warn);stroke-width:1.8;stroke-dasharray:4 3}
.n .ghost{fill:none;stroke:var(--fg3);stroke-width:1.5;stroke-dasharray:3 3;opacity:.85}
.n{cursor:pointer;outline:none}
.n:focus-visible .sh{stroke:var(--accent);stroke-width:2.5}
.halo{display:none;fill:var(--k)}.halo.h1{opacity:.22}.halo.h2{opacity:.09}
.n:hover .halo,.n.fc .halo{display:inline}
.n:hover .sh,.n.fc .sh{stroke:var(--fg);stroke-width:2.2}
.rg,.dr,.fr1,.fr2{display:none}
.lp .rg{display:inline}
.rg .trk{fill:none;stroke:var(--raised)}
.rg .arc{fill:none;stroke-linecap:butt}
.b-ok .arc{stroke:var(--ok)}.b-mid .arc{stroke:var(--gold)}.b-lo .arc{stroke:var(--err)}
.fr1,.fr2{fill:none;stroke:var(--accent);stroke-width:1.8}
.lp .fr1,.lp .fr2{display:inline}
.dr{fill:none;stroke:var(--warn);stroke-width:2.4}
.l-due .due .dr{display:inline}
.lb,.hl,.flag{pointer-events:none}
.lb rect,.hl rect{fill:var(--bg);stroke:var(--line2);stroke-width:1}
.lb text,.hl text{fill:var(--fg);font:600 12.5px/1 var(--font)}
.hl{display:none}.hl rect{stroke:var(--accent);stroke-width:1}
.flag{display:none}.flag rect{fill:var(--bg);stroke:var(--warn);stroke-dasharray:3 2}.flag text{fill:var(--warn);font:600 11.5px/1 var(--font)}
.l-man .flag{display:inline}.l-man .lb{display:none}
.l-man .n:not(.k-concetto):not(.k-fantasma){opacity:.3}.l-man .e,.l-man .ad{opacity:.25}
.l-man .k-concetto .ring-c{stroke-width:2.2}
.l-none .k-concetto .ring-c{stroke:var(--k)}
.sn .b2{fill:var(--bg);stroke:color-mix(in srgb,var(--m) 50%,transparent)}.sn .b1{fill:var(--surface);stroke:color-mix(in srgb,var(--m) 70%,transparent)}
.sn .b0{fill:var(--raised);stroke:var(--m);stroke-width:1.5}
.sn .b2,.sn .b1,.sn .b0{stroke-width:1.5}
.sn .sl{fill:var(--fg);font:600 12.5px/1 var(--font)}.sn .sc{fill:var(--fg2);font:600 12px/1 var(--mono)}
.sn{cursor:pointer}
.sn.alt{display:none}
.cm-fisica .hull.m-fisica~*,.x{}
/* spotlight */
.sp .n{opacity:.14}.sp .n.hi{opacity:1}.sp .e,.sp .ad{opacity:.1}.sp .e.hi{opacity:1}
.sp .e.hi path{stroke-width:2.5px;opacity:1}
.sp .n.hi .hl{display:inline}.sp .n.hi .lb{display:none}.sp .n.fc .hl rect{stroke-width:1.6;fill:var(--float)}.sp .n.hi .hl text{font-size:12.5px}
.sp .sn,.sp .fb,.sp .hull{opacity:.35}
.l-pre .n:not(.pq){opacity:.16}.l-pre .e:not(.pq),.l-pre .ad{opacity:.07}.l-pre .e.pq path{stroke-width:2.4px;opacity:1}
.l-pre .n.pq .hl{display:inline}.l-pre .n.pq .lb{display:none}
.l-due .n:not(.due){opacity:.22}.l-due .e,.l-due .ad{opacity:.35}
.off{display:none}
.mq{opacity:.12!important}
.n.hid,.e.hid,.ad.hid,.sn.hid,.fb.hid,.ag.hid{display:none}
.collapsed-fisica .n[data-m=fisica],.collapsed-fisica .fb[data-m=fisica]{display:none}
/* hover card */
.hc{position:absolute;z-index:8;width:348px;padding:14px;border-radius:var(--r-lg);background:var(--float);border:1px solid var(--line2);box-shadow:inset 0 1px 0 var(--hl),var(--sh-float);display:none;flex-direction:column;gap:10px}
.hc.on{display:flex}
.hc::before{content:"";position:absolute;top:var(--ay,28px);width:12px;height:12px;background:var(--float);border:1px solid var(--line2);transform:rotate(45deg)}
.hc.r::before{left:-7px;border-right:0;border-top:0}.hc.l::before{right:-7px;border-left:0;border-bottom:0}
.hc .hd{display:flex;align-items:center;gap:10px}
.hc .tt{flex:1;min-width:0}.hc .tt b{display:block;font:600 14.5px/1.25 var(--font);color:var(--fg);letter-spacing:-.005em}
.hc .tt span{font:var(--small);color:var(--fg3);font-size:12px}
.hc .pr{--c:var(--ok);--p:78;width:32px;height:32px}.hc .pr b{font-size:10px}
.hc .pr circle{stroke-width:4}
.hc .mini{height:84px;background:var(--bg);border:1px solid var(--line);border-radius:var(--r-sm);display:flex;flex-direction:column;justify-content:center;padding:6px 10px;overflow:hidden}
.hc .mini .mf{font-size:14.5px;color:var(--fg);text-align:center}.hc .mini .mn{font:11.5px/1.35 var(--font);color:var(--fg3);margin-top:6px;text-align:center}
.hc .mini svg{display:block}.hc .mini .ax{stroke:var(--fg2);stroke-width:1.2;fill:none}.hc .mini .cv{fill:none;stroke:var(--k-grafico);stroke-width:2;stroke-linejoin:round;position:static;background:none;border:0;border-radius:0;box-shadow:none;overflow:visible}
.hc .mini .pt{fill:var(--k-sim)}.hc .mini .axl{fill:var(--fg2);font:11px var(--font)}
.hc .rel{font:12px/1.4 var(--font);color:var(--fg2)}.hc .rel b{color:var(--fg);font-weight:600}.hc .rel .ok{color:var(--ok)}
.hc .rel .chips{display:flex;gap:5px;flex-wrap:wrap;margin-top:6px}
.hc .rel .chips span{display:inline-flex;align-items:center;gap:5px;height:20px;padding:0 8px;border-radius:999px;background:var(--raised);border:1px solid var(--line);font:500 11px/1 var(--font)}
.hc .rel .chips i{width:8px;height:2px;background:var(--r);display:inline-block}
.hc .act{display:flex;gap:6px}
.hc .act .btn{height:28px;font-size:12px;padding:0 10px}.hc .act .btn .i{width:13px;height:13px}
.empty{position:absolute;inset:0;display:none;flex-direction:column;align-items:center;justify-content:center;gap:10px;text-align:center;z-index:5;background:var(--desk)}
.empty.on{display:flex}
.empty .tile{width:52px;height:52px;border-radius:16px;--c:var(--fg2)}
.empty b{font:var(--title);letter-spacing:var(--title-ls)}.empty p{margin:0;color:var(--fg2);font:var(--body);max-width:340px}
.boot{position:absolute;inset:0;display:none;z-index:4;align-items:center;justify-content:center;pointer-events:none}
.boot.on{display:flex}
.boot svg{position:absolute;inset:0;width:100%;height:100%}
.boot svg circle{fill:none;stroke:var(--line2);stroke-dasharray:3 5}
.boot .bd{position:relative;display:inline-flex;align-items:center;gap:8px;height:32px;padding:0 14px;border-radius:999px;background:var(--float);border:1px solid var(--line2);box-shadow:var(--sh-card);font:500 13px/1 var(--font);color:var(--fg2)}
.boot .bd .i{color:var(--accent);width:15px;height:15px}
.cv.calc #wrap{opacity:.18}
.kb{display:inline-flex;align-items:center;gap:6px}
@media (max-width:900px){
 .gmain{padding:8px;gap:8px}
 .gbar{flex-wrap:wrap;padding:6px 10px;row-gap:6px}
 .sf{width:100%;order:0}.gbar .vs,.gbar #lay,.gbar .tut,.gbar .sp{display:none}
 .mc{height:26px;padding:0 9px}
 .gbar .adatta{margin-left:auto}
 .legend{display:none;position:absolute;left:0;top:44px;z-index:7;width:256px;max-height:calc(100% - 52px);box-shadow:var(--sh-float)}
 .legend.open{display:flex}
 .lgbtn{display:inline-flex}.offhint{display:inline-flex}
 .sbar{flex-wrap:wrap;padding:6px 10px;row-gap:6px}
 .sbar .seg{overflow-x:auto;max-width:100%}.sbar .seg button{padding:5px 9px;font-size:12px}
 .zoom .grp span{display:none}
 .hc{width:300px}
}
"""

JS = r"""
const svg=$('#g'),cv=$('#cv'),N={},S={};
$$('.n').forEach(n=>N[n.dataset.id]=n);$$('.sn').forEach(s=>S[s.dataset.id]=s);
const E=$$('.e'),AD=$$('.ad'),AG=$$('.ag'),adj={},inc={};
E.forEach(e=>{const a=e.dataset.a,b=e.dataset.b;(adj[a]=adj[a]||new Set()).add(b);(adj[b]=adj[b]||new Set()).add(a);(inc[a]=inc[a]||[]).push(e);(inc[b]=inc[b]||[]).push(e)});
const MP=window.MP;
const st={k:new Set(),r:new Set(),m:new Set(),cas:true,comp:new Set(),layer:'pad',q:''};
const isOff=id=>id.startsWith('F:')?st.m.has(S[id].dataset.m):N[id].classList.contains('off');
function apply(){
 let vis=0;
 $$('.n').forEach(n=>{const d=n.dataset;const off=st.k.has(d.k)||st.m.has(d.m)||st.comp.has(d.m);n.classList.toggle('off',off);if(!off)vis++;
  n.classList.toggle('mq',!!st.q&&!off&&!d.n.toLowerCase().includes(st.q))});
 $$('.sn').forEach(s=>{const m=s.dataset.m,alt=s.classList.contains('alt');s.classList.toggle('off',st.m.has(m)||(alt?!st.comp.has(m):st.comp.has(m)&&false))});
 $$('.fb').forEach(f=>f.classList.toggle('off',st.m.has(f.dataset.m)||st.comp.has(f.dataset.m)));
 $$('.hull').forEach(h=>{h.classList.toggle('off',st.m.has(h.dataset.m))});
 E.forEach(e=>{const d=e.dataset;e.classList.toggle('off',st.r.has(d.r)||(!st.cas&&d.o==='c')||isOff(d.a)||isOff(d.b))});
 AD.forEach(e=>{const d=e.dataset;e.classList.toggle('off',st.r.has(d.r)||isOff(d.ea)||isOff(d.eb)||(!d.ea.startsWith('F:')&&false))});
 AG.forEach(e=>{const d=e.dataset;e.classList.toggle('off',!(st.comp.has(d.ma)&&st.comp.has(d.mb))||st.r.has(d.r))});
 $$('.hb text').forEach(t=>{t.textContent=st.comp.has(t.parentNode.dataset.m)?'+ Espandi':'− Comprimi'});
 $('#empty').classList.toggle('on',vis===0);
}
// legenda dei tipi e delle relazioni: clic filtra, Alt+clic isola
$$('.lc').forEach(b=>b.onclick=ev=>{const k=b.dataset.k;
 if(ev.altKey){const all=$$('.lc').map(x=>x.dataset.k);st.k=new Set(all.filter(x=>x!==k))}
 else st.k.has(k)?st.k.delete(k):st.k.add(k);syncLegend();apply()});
$$('.lr').forEach(b=>b.onclick=()=>{if(b.dataset.o){st.cas=!st.cas}else{const r=b.dataset.r;st.r.has(r)?st.r.delete(r):st.r.add(r)}syncLegend();apply()});
$$('.mc').forEach(b=>b.onclick=()=>{const m=b.dataset.m;st.m.has(m)?st.m.delete(m):st.m.add(m);syncLegend();apply()});
function syncLegend(){
 $$('.lc').forEach(b=>b.setAttribute('aria-pressed',!st.k.has(b.dataset.k)));
 $$('.lr').forEach(b=>b.setAttribute('aria-pressed',b.dataset.o?st.cas:!st.r.has(b.dataset.r)));
 $$('.mc').forEach(b=>b.setAttribute('aria-pressed',!st.m.has(b.dataset.m)));
 const hidden=st.k.size+st.r.size+st.m.size+(st.cas?0:1);$('#fcount').textContent=hidden?'('+hidden+')':'';
}
const reset=()=>{st.k.clear();st.r.clear();st.m.clear();st.comp.clear();st.cas=true;st.q='';$('#q').value='';syncLegend();apply()};
$('#reset').onclick=reset;$('#tutti').onclick=reset;$('#rip').onclick=reset;
$('#attivi').onclick=()=>{st.k=new Set(['fantasma','concetto']);syncLegend();apply()};
$('#q').oninput=e=>{st.q=e.target.value.trim().toLowerCase();apply()};
$$('.hb').forEach(b=>b.onclick=()=>{const m=b.dataset.m;st.comp.has(m)?st.comp.delete(m):st.comp.add(m);apply()});
$$('.sn').forEach(s=>s.onclick=()=>{const m=s.dataset.m;if(st.comp.has(m)){st.comp.delete(m);apply()}});
// strati di studio
const layers={nessuno:'l-none',padronanza:'lp l-pad',prerequisiti:'l-pre',scadenza:'l-due',manca:'l-man'};
function setLayer(l){st.layer=l;svg.setAttribute('class',(layers[l]||'lp l-pad')+(l==='prerequisiti'?' arrows':''));
 $$('.sbar .seg button').forEach(b=>b.setAttribute('aria-pressed',b.dataset.l===l));$$('.slg').forEach(x=>x.classList.toggle('on',x.dataset.l===l));
 if(l==='prerequisiti'){Object.keys(window.PRE).forEach(id=>N[id]&&N[id].classList.add('pq'));
  E.forEach(e=>{const a=window.PRE[e.dataset.a],b=window.PRE[e.dataset.b];if(e.dataset.r==='richiede'&&a!==undefined&&b!==undefined)e.classList.add('pq')});
  N[MP].classList.add('fc')}else{$$('.pq').forEach(x=>x.classList.remove('pq'));N[MP].classList.remove('fc')}}
$$('.sbar .seg button').forEach(b=>b.onclick=()=>setLayer(b.dataset.l));
// spotlight e scheda di anteprima
const hc=$('#hc');let pinned=null,tmr=0;
function spot(id){svg.classList.add('sp','arrows');N[id].classList.add('fc','hi');(adj[id]||[]).forEach(o=>N[o]&&N[o].classList.add('hi'));(inc[id]||[]).forEach(e=>e.classList.add('hi'))}
function unspot(){svg.classList.remove('sp');if(st.layer!=='prerequisiti')svg.classList.remove('arrows');$$('.hi').forEach(x=>x.classList.remove('hi'));$$('.fc').forEach(x=>{if(!(st.layer==='prerequisiti'&&x===N[MP]))x.classList.remove('fc')});hc.classList.remove('on')}
const RELN={cita:'cita',incorpora:'incorpora',richiede:'richiede',applica:'applica',deriva:'deriva-da',caso:'caso-di',esempio:'esempio-di',contraddice:'contraddice',vedi:'vedi'};
function card(id){const n=N[id],d=n.dataset;const es=inc[id]||[];const cnt={};es.forEach(e=>cnt[e.dataset.r]=(cnt[e.dataset.r]||0)+1);
 const p=d.p?+d.p:null,mini=(window.MINI||{})[d.n]||'';
 const chips=Object.entries(cnt).sort((a,b)=>b[1]-a[1]).slice(0,4).map(([r,c])=>`<span class="r-${r}"><i></i>${RELN[r]} ${c}</span>`).join('');
 const cas=es.filter(e=>e.dataset.o==='c').length;
 hc.innerHTML=`<div class="hd"><span class="tile sm k-${d.k}" style="--c:var(--k);"><svg class="i" aria-hidden="true"><use href="#i-${window.ICON[d.k]}"/></svg></span>
  <div class="tt"><b>${d.n}</b><span>${d.pa}</span></div>${p!==null?`<div class="ring pr" style="--c:var(--${p>=80?'ok':p>=50?'gold':'err'});--p:${p}"><svg viewBox="0 0 52 52"><circle class="bg" cx="26" cy="26" r="21"/><circle class="fg" cx="26" cy="26" r="21" style="stroke-dasharray:132;stroke-dashoffset:${132-132*p/100}"/></svg><b>${p}%</b></div>`:''}</div>
  ${mini?`<div class="mini">${mini}</div>`:''}
  <div class="rel"><b>${es.length} collegamenti</b> · ${d.t}${cas?` · <span class="ok">✓ ${cas} calcolat${cas>1?'i':'o'} dal CAS</span>`:''}<div class="chips">${chips}</div></div>
  <div class="act"><button class="btn sm pri"><svg class="i" aria-hidden="true"><use href="#i-external-link"/></svg>Apri</button><button class="btn sm"><svg class="i" aria-hidden="true"><use href="#i-crosshair"/></svg>Centra qui</button><button class="btn sm ghost"><svg class="i" aria-hidden="true"><use href="#i-copy"/></svg>Copia link</button></div>`;
 hc.classList.add('on');
 const nr=n.querySelector('.sh').getBoundingClientRect(),cr=cv.getBoundingClientRect(),w=hc.offsetWidth,h=hc.offsetHeight;
 const ncx=nr.left+nr.width/2-cr.left,ncy=nr.top+nr.height/2-cr.top,gap=nr.width/2+22;
 const left=ncx+gap+w>cr.width-8;          // niente spazio a destra: la scheda si ribalta a sinistra del nodo
 let x=left?ncx-gap-w:ncx+gap,y=ncy-34;
 x=Math.max(8,x);y=Math.max(8,Math.min(y,cr.height-h-8));
 hc.classList.toggle('l',left);hc.classList.toggle('r',!left);hc.style.setProperty('--ay',Math.max(14,Math.min(h-26,ncy-y-6))+'px');
 hc.style.left=x+'px';hc.style.top=y+'px'}
$$('.n').forEach(n=>{n.onmouseenter=()=>{if(pinned)return;clearTimeout(tmr);spot(n.dataset.id);tmr=setTimeout(()=>card(n.dataset.id),400)};
 n.onmouseleave=()=>{if(pinned)return;clearTimeout(tmr);unspot()};n.onfocus=n.onmouseenter;n.onblur=n.onmouseleave});
$('#legbtn').onclick=()=>$('#legend').classList.toggle('open');
$('#legmin').onclick=()=>$('#legend').classList.toggle('min');
function fit(){svg.setAttribute('viewBox',innerWidth<=900?'0 -40 650 724':'0 0 1052 684')}
fit();addEventListener('resize',fit);
// ancore: #chiaro #scuro #fermo | #padronanza #nessuno #prerequisiti #scadenza #manca | #hover #hover-grafico #filtro #vuoto #calcolo #cerca #comprimi #legenda
const byName=n=>Object.values(N).find(x=>x.dataset.n===n);
setLayer(flag('nessuno')?'nessuno':flag('prerequisiti')?'prerequisiti':flag('scadenza')?'scadenza':flag('manca')?'manca':'padronanza');
if(flag('filtro')){st.k=new Set(['svolti','errori','glossario','tempo','vista','lavagna','disegno','fantasma','concetto','schema']);st.r=new Set(['cita','vedi','esempio','caso']);st.cas=true}
if(flag('vuoto')){st.k=new Set($$('.lc').map(x=>x.dataset.k))}
if(flag('cerca')){$('#q').value='traiettoria';st.q='traiettoria'}
if(flag('comprimi')){st.comp.add('geometria')}
syncLegend();apply();
if(flag('calcolo'))cv.classList.add('calc'),$('#boot').classList.add('on');
if(flag('legenda'))$('#legend').classList.add('open');
if(flag('hover')){const id=flag('hover-grafico')?byName('Traiettoria del proiettile').dataset.id:MP;pinned=id;spot(id);card(id)}
"""


def build_page(d):
    nodes, edges, folders = d["nodes"], d["edges"], d["folders"]
    world, adj = render_world(d)
    kc = Counter(n["kind"] for n in nodes)
    rc = Counter(e["rel"] for e in edges)
    n_cas = sum(1 for e in edges if e["o"] == "c")
    mc = Counter(n["m"] for n in nodes if n["real"])
    real = [n for n in nodes if n["real"]]
    bands = Counter(band(n["p"]) for n in real)
    n_obj = len(real)
    # legenda dei tipi
    chips = []
    for k, name, *_ in KINDS:
        if k == "fonte":
            continue
        short = KIND_SHORT.get(k, name)
        chips.append(f'<button class="lc k-{k}" data-k="{k}" aria-pressed="true" title="{name}">{legend_shape(k)}<span>{short}</span><b>{kc[k]}</b></button>')
    rels = []
    for r, name, *_ in RELS:
        dash = REL_DASH[r]
        da = f' stroke-dasharray="{dash}"' if dash != "none" else ""
        rels.append(f'<button class="lr r-{r}" data-r="{r}" aria-pressed="true"><svg width="30" height="10" viewBox="0 0 30 10"><path class="smp" d="M1 5H27" stroke-width="{REL_W[r]}"{da}'
                    f'{" marker-end=" + chr(34) + "url(#m-" + r + ")" + chr(34) if r != "vedi" else ""}/></svg><span>{name}</span><b>{rc[r]}</b></button>')
    rels.append(f'<button class="lr cas r-applica" data-o="c" aria-pressed="true"><svg width="30" height="10" viewBox="0 0 30 10"><path class="smp" d="M1 5H27" stroke-width="1.8" stroke-dasharray="6 4"/>'
                f'<circle cx="14" cy="5" r="2.2" fill="var(--r)"/></svg><span>✨ calcolati dal CAS</span><b>{n_cas}</b></button>')
    mchips = "".join(f'<button class="mc m-{m}" data-m="{m}" aria-pressed="true"><i></i>{G.MATERIA_NAME[m]}<b>{mc[m]}</b></button>' for m in G.HULLS)
    pre = d["pre"]
    npre = len(pre) - 1
    layer_btns = [("nessuno", "Nessuno", ""), ("padronanza", "Padronanza", ""), ("prerequisiti", "Prerequisiti", ""),
                  ("scadenza", "In scadenza", len(d["due"])), ("manca", "Ciò che manca", kc["concetto"])]
    seg = "".join(f'<button data-l="{l}" aria-pressed="{"true" if l == "padronanza" else "false"}">{t}' + (f'<b>{c}</b>' if c != "" else "") + "</button>" for l, t, c in layer_btns)
    slg = (
        f'<div class="slg on" data-l="padronanza"><span><i class="ok"></i>≥ 80% Solido <b>{bands["ok"]}</b></span><span><i class="mid"></i>50–79% In corso <b>{bands["mid"]}</b></span>'
        f'<span><i class="lo"></i>&lt; 50% Fragile <b>{bands["lo"]}</b></span><span><i class="dsh"></i>Senza appunti <b>{kc["concetto"]}</b></span>'
        f'<span><i class="dbl"></i>Frontiera oggi <b>{len(d["frontiera"])}</b></span></div>'
        f'<div class="slg" data-l="nessuno"><span>Colore e forma dicono il tipo di oggetto; nessun anello di studio.</span></div>'
        f'<div class="slg" data-l="prerequisiti"><span><i class="dbl"></i>Fuoco: <b>Moto parabolico</b></span><span>Catena dei prerequisiti (<span class="r-richiede" style="color:var(--r)">richiede</span>): <b>{npre}</b> oggetti, profondità <b>{max(pre.values())}</b></span></div>'
        f'<div class="slg" data-l="scadenza"><span><i class="wr"></i>Da ripassare <b>{len(d["due"])}</b></span><span>oggi <b>6</b> · domani <b>5</b> · entro 7 giorni <b>3</b></span></div>'
        f'<div class="slg" data-l="manca"><span><i class="dsh"></i>Concetti della scaletta del corso senza oggetti <b>{kc["concetto"]}</b></span><span>Nodi fantasma <b>{kc["fantasma"]}</b> (link [[…]] da creare)</span></div>')
    minis = dict(MINI)
    minis["Traiettoria del proiettile"] = parabola_mini()
    body = f"""<main class="main gmain">
 <div class="gbar">
  <label class="sf">{ic("search")}<input id="q" type="text" placeholder="Cerca nodo o formula…" aria-label="Cerca nel grafo"></label>
  <span class="vs"></span>
  <div class="kb" role="group" aria-label="Materie">{mchips}</div>
  <span class="sp"></span>
  <div class="seg" id="lay" aria-label="Disposizione"><button aria-pressed="true">Costellazioni stabili</button><button aria-pressed="false">Gerarchico prerequisiti</button><button aria-pressed="false">Cronologico</button></div>
  <button class="btn sm tut">{ic("message")}Chiedi al tutor</button>
  <button class="btn sm adatta">{ic("maximize")}Adatta</button>
 </div>
 <div class="gbody">
  <aside class="legend" id="legend" aria-label="Legenda e filtri">
   <div class="lh"><span class="eyebrow t t-eyebrow fg3">Legenda e filtri <span id="fcount"></span></span><button class="ibtn" id="legmin" aria-label="Comprimi la legenda">{ic("panel-left")}</button></div>
   <div class="lt"><div class="seg"><button id="tutti" aria-pressed="true">Tutti</button><button id="attivi" aria-pressed="false">Solo attivi</button></div><button class="ibtn" id="reset" aria-label="Azzera i filtri" title="Azzera">{ic("rotate-ccw")}</button></div>
   <h5>Tipi di oggetto <span>{len(chips)}</span></h5>
   <div class="lgrid">{"".join(chips)}</div>
   <h5>Relazioni e origine</h5>
   {"".join(rels)}
  </aside>
  <section class="cv" id="cv" aria-label="Grafo globale del vault">
   <svg id="g" viewBox="0 0 {W} {H}" preserveAspectRatio="xMidYMid meet" role="img" aria-label="Grafo globale: {len(nodes)} nodi, {len(edges)} collegamenti"><g id="wrap">{world}</g></svg>
   <button class="lgbtn" id="legbtn">{ic("menu")}Legenda &amp; filtri<span class="fg3">({len(chips) + len(rels)})</span>{ic("chevron-down")}</button>
   <div class="offhint">Geometria fuori vista {ic("arrow-right")}</div>
   <div class="zoom"><div class="grp"><button class="ibtn" aria-label="Riduci">{ic("minus")}</button><span>100%</span><button class="ibtn" aria-label="Ingrandisci">{ic("plus")}</button></div><button class="ibtn" style="background:var(--float);border:1px solid var(--line2);border-radius:50%;width:32px;height:32px" aria-label="Adatta alla vista">{ic("focus")}</button></div>
   <div class="hc" id="hc" role="dialog" aria-label="Anteprima"></div>
   <div class="empty" id="empty"><span class="tile">{ic("filter")}</span><b>Nessun nodo con questi filtri</b><p>Il filtro è troppo stretto: nessun oggetto del vault corrisponde. Togli un tipo o una materia dalla legenda.</p><button class="btn pri" id="rip">Ripristina tutti i filtri</button></div>
   <div class="boot" id="boot"><svg viewBox="0 0 {W} {H}" preserveAspectRatio="xMidYMid meet"><circle cx="526" cy="342" r="90"/><circle cx="526" cy="342" r="170"/><circle cx="526" cy="342" r="250"/><circle cx="526" cy="342" r="330"/></svg><span class="bd">{ic("refresh-cw")}Calcolo disposizione stabile… 42 ms</span></div>
  </section>
 </div>
 <div class="sbar"><span class="t-eyebrow fg3" style="white-space:nowrap">Strato</span><div class="seg" role="group" aria-label="Strato di studio">{seg}</div>{slg}</div>
</main></div>"""
    js = (f"window.MP='{d['mp']['id']}';window.PRE={json.dumps(pre)};window.ICON={json.dumps(KIND_ICON)};window.MINI={json.dumps(minis, ensure_ascii=False)};\n" + JS)
    crumb = (f'<a href="quaderno.html">Quaderno</a>{ic("chevron-right", "i sm")}<b>Grafo globale</b>'
             f'<span class="fg3">{n_obj} oggetti · {len(edges)} collegamenti</span>')
    html = page("Athena · Grafo globale (V-03, Tavola 2)", crumb, CSS, body, js)
    (OUT / "grafo-globale.html").write_text(html, encoding="utf-8")
    return dict(nodes=len(nodes), objs=n_obj, edges=len(edges), bytes=len(html), labels=len(d["labelled"]))


if __name__ == "__main__":
    d = prepare()
    print(build_page(d))
    try:
        import grafo_locale
        print(grafo_locale.build(d))
    except ModuleNotFoundError:
        pass
