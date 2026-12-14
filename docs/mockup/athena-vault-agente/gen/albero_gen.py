#!/usr/bin/env python3
"""Albero delle conoscenze (VA-05): grafo dei prerequisiti, livelli, posizioni e stati.

Deterministico: livelli = cammino più lungo dalle radici (prerequisiti sopra), due corsie per materia
(Analisi 1 a sinistra, Fisica 1 a destra), ordine nella riga per baricentro dei prerequisiti (4 passate).
Stato del nodo dalla padronanza p (soglie come MASTERY_*: >= 0,80 superato, >= 0,50 quasi, altrimenti fragile;
None = non visto). Frontiera = non superato con tutti i prerequisiti superati. Cammino verso l'obiettivo =
antenati non superati dell'obiettivo, in ordine topologico.
Uso: python3 gen/albero_gen.py  (scrive albero.html da gen/albero-sorgente.html)
"""
import json, math, pathlib, re

A, F = "analisi", "fisica"
# id: (nome, materia, prerequisiti, padronanza, incertezza, verificato il)
C = {
 1: ("Numeri reali", A, [], .93, .04, "2 ott"),
 2: ("Funzioni reali", A, [1], .9, .05, None),
 4: ("Successioni", A, [1], .84, .06, None),
 3: ("Funzioni elementari", A, [2], .88, .05, None),
 5: ("Limiti", A, [2, 4], .86, .06, "21 ott"),
 6: ("Continuità", A, [5], .85, .06, None),
 16: ("Serie numeriche", A, [4, 5], .31, .12, None),
 17: ("Numeri complessi", A, [1, 3], .55, .11, None),
 7: ("Derivata", A, [5, 6], .89, .05, "18 nov"),
 12: ("Integrale definito", A, [5, 6], .82, .07, None),
 8: ("Regole di derivazione", A, [7, 3], .91, .04, None),
 9: ("Teoremi di Rolle e Lagrange", A, [7, 6], .81, .08, None),
 13: ("Teorema fondamentale", A, [12, 7], .72, .09, None),
 10: ("Studio di funzione", A, [8, 9], .42, .13, None),
 11: ("Polinomio di Taylor", A, [8, 9], .62, .1, None),
 14: ("Integrazione per parti", A, [13, 8], .38, .12, None),
 15: ("Integrali impropri", A, [14, 5], None, None, None),
 18: ("EDO del primo ordine", A, [14], None, None, None),
 19: ("EDO lineari del 2° ordine", A, [18, 17], None, None, None),
 21: ("Grandezze e unità", F, [], .95, .03, "30 set"),
 22: ("Vettori e componenti", F, [21, 3], .87, .05, None),
 23: ("Cinematica 1D", F, [22, 7], .88, .05, "19 nov"),
 24: ("Moto parabolico", F, [23, 22], .83, .06, "20 nov"),
 25: ("Moto circolare", F, [23, 3], .66, .1, None),
 26: ("Leggi di Newton", F, [23], .84, .06, None),
 27: ("Forze: peso, attrito, molla", F, [26], .71, .09, None),
 28: ("Piano inclinato", F, [27, 22], .58, .11, None),
 29: ("Lavoro ed energia cinetica", F, [27, 13], .45, .13, None),
 38: ("Statica", F, [27], None, None, None),
 30: ("Conservazione dell'energia", F, [29], None, None, None),
 32: ("Oscillatore armonico", F, [27, 19, 25], None, None, None),
 31: ("Quantità di moto e urti", F, [26, 30], None, None, None),
 33: ("Pendolo semplice", F, [32, 11], None, None, None),
 34: ("Gravitazione", F, [25, 30], None, None, None),
 37: ("Oscillatore smorzato", F, [32, 19], None, None, None),
 35: ("Corpo rigido", F, [31, 25], None, None, None),
 36: ("Momento angolare", F, [35], None, None, None),
}
GOAL, SEL, MENU = 32, 27, 32
SOGLIA, QUASI = .80, .50

def stato(p):
    return "nv" if p is None else "ok" if p >= SOGLIA else "mid" if p >= QUASI else "lo"

lvl = {}
def L(i):
    if i not in lvl:
        lvl[i] = 0 if not C[i][2] else 1 + max(L(j) for j in C[i][2])
    return lvl[i]
for i in C: L(i)
NL = max(lvl.values()) + 1
st = {i: stato(C[i][3]) for i in C}
front = {i for i in C if st[i] != "ok" and all(st[j] == "ok" for j in C[i][2])}
anc = set()
def up(i):
    for j in C[i][2]:
        if j not in anc and st[j] != "ok":
            anc.add(j); up(j)
up(GOAL)
path = sorted(anc, key=lambda i: (lvl[i], i)) + [GOAL]
pathset = set(path)

# posizioni: corsie per materia, righe per livello
ROW, TOP, LANE = 60, 58, {A: (40, 640), F: (700, 1250)}
rows = {(m, l): [i for i in C if C[i][1] == m and lvl[i] == l] for m in (A, F) for l in range(NL)}
x = {}
def place():
    for (m, l), ids in rows.items():
        a, b = LANE[m]; w = (b - a) / max(len(ids), 1)
        for k, i in enumerate(ids):
            x[i] = a + w * (k + .5) - 60
place()
for _ in range(4):
    for key, ids in rows.items():
        ids.sort(key=lambda i: (sum(x[j] for j in C[i][2]) / len(C[i][2]) if C[i][2] else x[i], i))
    place()
y = {i: TOP + lvl[i] * ROW for i in C}

def esc(s): return s.replace("&", "&amp;").replace("'", "&#39;")
R = 11
out = ['<g class="lv">']
for l in range(NL):
    yy = TOP + l * ROW
    out.append(f'<line class="lvl" x1="18" x2="1250" y1="{yy}" y2="{yy}"/><text class="lvn" x="6" y="{yy+4}">{l}</text>')
out.append('</g><g class="lanes">')
out.append(f'<text class="lane-h m-analisi" x="40" y="22"><tspan class="dot">●</tspan> Analisi 1</text>'
           f'<text class="lane-h m-fisica" x="700" y="22"><tspan class="dot">●</tspan> Fisica 1</text>'
           f'<line class="lane-sep" x1="670" x2="670" y1="34" y2="{TOP+(NL-1)*ROW+24}"/></g><g class="edges">')
for i in C:
    for j in C[i][2]:
        x1, y1, x2, y2 = x[j], y[j] + R + 2, x[i], y[i] - R - 4
        my = (y1 + y2) / 2
        cls = ["e"]
        if i in pathset and j in pathset: cls.append("ep")
        if st[j] != "ok": cls.append("eweak")
        out.append(f'<path class="{" ".join(cls)}" data-a="{j}" data-b="{i}" d="M{x1:.1f} {y1:.1f}C{x1:.1f} {my:.1f} {x2:.1f} {my:.1f} {x2:.1f} {y2:.1f}"/>')
out.append('</g><g class="nodes">')
CIRC = 2 * math.pi * (R + 4)
for i in C:
    nome, m, pre, p, u, ver = C[i]
    cls = ["n", f"s-{st[i]}", f"m-{m}"]
    if i in front: cls.append("fr")
    if i in pathset: cls.append("pa")
    if i == GOAL: cls.append("goal")
    if i == SEL: cls.append("sel")
    if ver: cls.append("ver")
    pp = "" if p is None else f"{p:.2f}".replace(".", ",")
    g = [f'<g class="{" ".join(cls)}" data-id="{i}" data-n="{esc(nome)}" data-p="{pp}" tabindex="0" transform="translate({x[i]:.1f} {y[i]})">']
    if i == GOAL:
        g.append(f'<rect class="goalf" x="{-R-9}" y="{-R-9}" width="{2*R+18+150}" height="{2*R+18+6}" rx="{R+9}"/><g class="goalt"><rect x="{R+6}" y="{-R-19}" width="138" height="18" rx="9"/><text x="{R+75}" y="{-R-6.5}">OBIETTIVO · 12 GEN</text></g>')
    g.append(f'<circle class="fr2" r="{R+10.5}"/><circle class="fr1" r="{R+7.5}"/>')
    g.append(f'<circle class="trk" r="{R+4}"/>')
    if p is not None:
        g.append(f'<circle class="arc" r="{R+4}" transform="rotate(-90)" stroke-dasharray="{CIRC*p:.1f} {CIRC:.1f}"/>')
    g.append(f'<circle class="unk" r="{R+4}"/>')
    g.append(f'<circle class="core" r="{R}"/>')
    if i in pathset:
        g.append(f'<g class="step"><circle r="8" cx="{-R-12}" cy="{-R-4}"/><text x="{-R-12}" y="{-R-0.6}">{path.index(i)+1}</text></g>')
    if ver:
        g.append(f'<g class="seal" transform="translate({R*.8:.1f} {R*.8:.1f})"><circle r="6"/><path d="M-2.8 0.2l1.9 1.9 3.6-3.8"/></g>')
    lab = nome if len(nome) <= 22 else nome[:21] + "…"
    g.append(f'<text class="lb" x="{R+9}" y="-1">{esc(lab)}</text>')
    sub = ("non visto" if p is None else pp) + (f" · verificato il {ver}" if ver else "")
    g.append(f'<text class="lb2" x="{R+9}" y="12">{sub}</text>')
    g.append('</g>')
    out.append("".join(g))
out.append('</g>')
svg = "\n".join(out)
H = TOP + (NL - 1) * ROW + 36
px = [x[i] for i in pathset]; py = [y[i] for i in pathset]
meta = {"vb": f"0 0 1270 {H}", "vbm": f"655 {min(py)-60:.0f} 615 {max(py)-min(py)+130:.0f}",
        "path": [C[i][0] for i in path], "front": sorted(C[i][0] for i in front),
        "counts": {k: sum(1 for i in C if st[i] == k) for k in ("ok", "mid", "lo", "nv")}, "n": len(C), "levels": NL}
here = pathlib.Path(__file__).resolve().parent
src = (here / "albero-sorgente.html").read_text()
A_, k_, m_ = 0.05, 200, 0.5; w_ = math.sqrt(k_ / m_)
xt = " ".join(f"{40+t/0.8*550:.1f},{95-A_*math.cos(w_*t)/0.06*80:.1f}" for t in (0.8*j/160 for j in range(161)))
part = lambda n: (here / n).read_text()
html = src.replace("/*@BASE*/", part("albero-base.css")).replace("/*@STILE*/", part("albero-stile.css")).replace("<!--@ICONE-->", part("albero-icone.svg")).replace("/*@JS*/", part("albero.js")).replace("@XT@", xt)
html = html.replace("<!--@GRAFO-->", svg).replace("@VB@", meta["vb"]).replace("@VBM@", meta["vbm"])
(here.parent / "albero.html").write_text(html)
# numeri della verifica (chiavi del motore, riprodotte qui): q3 a = (F - mu m g)/m, q4 x = m g / k, q5 v = sqrt(mu_s g r)
meta["verifica"] = {"q3_a": round((50 - .30*12*9.81)/12, 3), "q4_x_cm": round(.5*9.81/200*100, 3), "q5_v_kmh": round(math.sqrt(.6*9.81*40)*3.6, 2),
                    "credito": round((1+1+1.5+1.5+2*.6)/7, 3), "T_osc": round(2*math.pi/w_, 4)}
print(json.dumps(meta, ensure_ascii=False, indent=1))
