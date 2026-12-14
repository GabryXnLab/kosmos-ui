"""Genera grafo-locale.html (V-03, Tavola 3): grafo locale radiale attorno a «Moto parabolico»."""
import json
import math
from pathlib import Path

from grafo_common import *  # noqa
import grafo as GG

OUT = Path(__file__).resolve().parents[1]
CX, CY, WW, HH = 522, 370, 1044, 740
RADII = {1: 115, 2: 225, 3: 325}
R1_ALT = 160
NR = {0: 22, 1: 13, 2: 9, 3: 6.5}

# (id, nome, tipo, profondità, genitore, angolo se profondità 1, padronanza, percorso)
FOC = ("f", "Moto parabolico", "nota", 0, None, None, 78, "Fisica 1 › Cinematica")
N = [
    ("a1", "Scomposizione vettoriale", "nota", 1, "f", 180, 71, "Geometria › Vettori"),
    ("a2", "Cinematica del punto", "nota", 1, "f", 227, 88, "Fisica 1 › Cinematica"),
    ("a3", "Formulario Cinematica", "formulario", 1, "f", 272, 93, "Fisica 1 › Cinematica"),
    ("a4", "Traiettoria del proiettile", "grafico", 1, "f", 322, 91, "Fisica 1 › Cinematica"),
    ("a5", "Lancio di un proiettile", "sim", 1, "f", 15, 66, "Fisica 1 › Cinematica"),
    ("a6", "Esercizio 4.2 · Il cannone", "esercizio", 1, "f", 62, 62, "Fisica 1 › Cinematica"),
    ("a7", "Equazione della traiettoria", "eq", 1, "f", 106, 84, "Fisica 1 › Cinematica"),
    ("a8", "Errori miei · Cinematica", "errori", 1, "f", 146, 40, "Fisica 1 › Cinematica"),
    ("b1", "Vettori nel piano", "nota", 2, "a1", None, 82, "Geometria › Vettori"),
    ("b2", "Prodotto scalare", "nota", 2, "a1", None, 76, "Geometria › Vettori"),
    ("b3", "Derivata prima", "nota", 2, "a2", None, 90, "Analisi 1 › Derivate"),
    ("b4", "Moto rettilineo uniforme", "nota", 2, "a2", None, 95, "Fisica 1 › Cinematica"),
    ("b5", "Spazio nel moto accelerato", "eq", 2, "a3", None, 87, "Fisica 1 › Cinematica"),
    ("b6", "Gittata al variare di θ", "grafico", 2, "a4", None, 74, "Fisica 1 › Cinematica"),
    ("b7", "Leggi orarie x(t), y(t)", "eq", 2, "a7", None, 80, "Fisica 1 › Cinematica"),
    ("b8", "Esercizio 4.5 · Gittata massima", "esercizio", 2, "a7", None, 58, "Fisica 1 › Cinematica"),
    ("b9", "Esercizi svolti · Cinematica", "svolti", 2, "a6", None, 69, "Fisica 1 › Cinematica"),
    ("b10", "Seno e coseno di θ", "nota", 2, "a8", None, 83, "Geometria › Vettori"),
    ("b11", "Secondo principio", "nota", 2, "a5", None, 72, "Fisica 1 › Dinamica"),
    ("c1", "Limite del rapporto incrementale", "nota", 3, "b3", None, 85, "Analisi 1 › Limiti e continuità"),
    ("c2", "Regole di derivazione", "nota", 3, "b3", None, 91, "Analisi 1 › Derivate"),
    ("c3", "Forza peso", "nota", 3, "b11", None, 79, "Fisica 1 › Dinamica"),
    ("c4", "Sistemi di riferimento", "nota", 3, "b11", None, 60, "Fisica 1 › Dinamica"),
    ("c5", "Mazzoldi, p. 41", "fonte", 3, "b2", None, None, "Fonte · Fisica 1"),
    ("c6", "Glossario · Vettori", "glossario", 3, "b1", None, 88, "Geometria › Vettori"),
    ("c7", "Moto uniformemente accelerato", "nota", 3, "b5", None, 94, "Fisica 1 › Cinematica"),
    ("c8", "Angoli e radianti", "nota", 3, "b10", None, 77, "Geometria › Vettori"),
    ("c9", "Resistenza dell'aria", "fantasma", 3, "b8", None, None, "Da creare · Fisica 1"),
]
# (da, a, relazione, origine)
E = [
    ("f", "a1", "richiede", "w"), ("f", "a2", "incorpora", "s"), ("f", "a3", "cita", "w"), ("f", "a4", "incorpora", "s"),
    ("a5", "f", "esempio", "w"), ("a6", "f", "applica", "c"), ("f", "a7", "incorpora", "s"), ("a8", "f", "contraddice", "w"),
    ("a1", "b1", "richiede", "w"), ("a1", "b2", "richiede", "w"), ("a2", "b3", "richiede", "w"), ("a2", "b4", "richiede", "w"),
    ("a3", "b5", "applica", "c"), ("a4", "b6", "vedi", "w"), ("a7", "b7", "deriva", "c"), ("b8", "a7", "applica", "c"),
    ("b9", "a6", "esempio", "w"), ("a8", "b10", "cita", "w"), ("a5", "b11", "richiede", "w"),
    ("b3", "c1", "richiede", "w"), ("b3", "c2", "richiede", "w"), ("c3", "b11", "caso", "w"), ("b11", "c4", "richiede", "w"),
    ("b2", "c5", "cita", "w"), ("b1", "c6", "cita", "w"), ("b5", "c7", "deriva", "c"), ("b10", "c8", "richiede", "w"), ("b8", "c9", "cita", "w"),
    ("a3", "a7", "applica", "c"), ("a4", "a7", "applica", "c"), ("b7", "b3", "richiede", "w"), ("c7", "b7", "vedi", "w"),
]
MP_EMBED = "§ Componenti della velocità"


def layout(alt=False):
    pos = {"f": (CX, CY, 0)}
    byp = {}
    for n in N:
        byp.setdefault(n[4], []).append(n)
    ang = {"f": None}
    def place(n, a):
        d = n[3]
        r = (R1_ALT if (alt and d == 1) else RADII[d])
        pos[n[0]] = (CX + r * math.cos(math.radians(a)), CY + r * math.sin(math.radians(a)), a)
    for n in N:
        if n[3] == 1:
            place(n, n[5])
    for d, step in ((2, 24), (3, 17)):
        for pid, kids in byp.items():
            if pid in (None, "f") or kids[0][3] != d:
                continue
            base = pos[pid][2]
            k = len(kids)
            for i, n in enumerate(kids):
                place(n, base + (i - (k - 1) / 2) * step)
    return pos


def render(alt):
    pos = layout(alt)
    nodes = {n[0]: n for n in N + [FOC]}
    out = []
    rings = ""
    radii = [R1_ALT] if alt else [115, 225, 325]
    for i, r in enumerate(radii):
        dash = ("5 5", "3 6", "1.5 5")[i] if not alt else "5 5"
        op = ("line2", "line", "line")[i]
        rings += f'<circle class="gr gr{i + 1}" cx="{CX}" cy="{CY}" r="{r}" style="stroke-dasharray:{dash}"/>'
    names = {1: "1 · diretti 8", 2: "2 · indiretti 11", 3: "3 · contesto 9"}
    for i, r in enumerate(radii):
        a = math.radians(300)
        x, y = CX + r * math.cos(a), CY + r * math.sin(a)
        t = names[i + 1] if not alt else names[1]
        w = len(t) * 6.3 + 14
        rings += f'<g class="rl d{i + 1}"><rect x="{x - w / 2:.1f}" y="{y - 9:.1f}" width="{w:.1f}" height="18" rx="9"/><text x="{x:.1f}" y="{y + 4:.1f}" text-anchor="middle">{t}</text></g>'
    out.append(f'<g class="rings">{rings}</g>')
    es = []
    chips = []
    for a, b, rel, o in E:
        da, db = nodes[a][3], nodes[b][3]
        xa, ya, _ = pos[a]
        xb, yb, _ = pos[b]
        ra, rb = NR[da] + 2, NR[db] + 4.5
        dx, dy = xb - xa, yb - ya
        L = math.hypot(dx, dy)
        ux, uy = dx / L, dy / L
        sx, sy, ex, ey = xa + ux * ra, ya + uy * ra, xb - ux * rb, yb - uy * rb
        extra = ""
        tree = nodes[b][4] == a or nodes[a][4] == b
        if tree:
            path = f"M{sx:.1f} {sy:.1f}L{ex:.1f} {ey:.1f}"
            mx, my = (sx + ex) / 2, (sy + ey) / 2
        else:
            bow = .22 * L
            cx_, cy_ = (xa + xb) / 2 - uy * bow, (ya + yb) / 2 + ux * bow
            path = f"M{sx:.1f} {sy:.1f}Q{cx_:.1f} {cy_:.1f} {ex:.1f} {ey:.1f}"
            mx, my = .25 * sx + .5 * cx_ + .25 * ex, .25 * sy + .5 * cy_ + .25 * ey
        if o == "c":
            extra += f'<circle class="cd" cx="{mx:.1f}" cy="{my:.1f}" r="2.5"/>'
        if rel == "contraddice":
            extra += f'<path class="xx" d="M{mx - 3.5:.1f} {my - 3.5:.1f}l7 7m0-7l-7 7"/>'
        dmax = max(da, db)
        es.append(f'<g class="e r-{rel} o-{o} dd{dmax}" data-a="{a}" data-b="{b}" data-r="{rel}" data-o="{o}" data-d="{dmax}"><path d="{path}"/>{extra}</g>')
        if "f" in (a, b) and da + db == 1:
            lab = REL_NAME[rel] if o != "c" else "✨ " + REL_NAME[rel]
            w = len(lab) * 6.2 + 14
            t = .62   # le pillole slittano verso l'esterno per non ammassarsi attorno al nodo focale
            if tree:
                mx, my = sx + (ex - sx) * t, sy + (ey - sy) * t
            else:
                mx, my = (1 - t) ** 2 * sx + 2 * t * (1 - t) * cx_ + t * t * ex, (1 - t) ** 2 * sy + 2 * t * (1 - t) * cy_ + t * t * ey
            chips.append(f'<g class="rc r-{rel} dd1" data-a="{a}" data-b="{b}" data-r="{rel}" data-o="{o}"><rect x="{mx - w / 2:.1f}" y="{my - 9:.1f}" width="{w:.1f}" height="18" rx="9"/>'
                         f'<text x="{mx:.1f}" y="{my + 4:.1f}" text-anchor="middle">{lab}</text></g>')
    out.append(f'<g class="edges">{"".join(es)}</g>')
    ns = []
    for nid, name, kind, d, par, _a, p, path in [FOC] + N:
        x, y, a = pos[nid]
        r = NR[d]
        cls = f"n k-{kind} d{d}" + (f" b-{GG.band(p)}" if p is not None else "") + (" fc0" if d == 0 else "")
        halo = ""
        ring = ""
        if p is not None:
            rr = r + 4
            C = 2 * math.pi * rr
            ring = (f'<g class="rg"><circle class="trk" cx="{x:.1f}" cy="{y:.1f}" r="{rr}" style="stroke-width:{3 if d < 2 else 2.4}px"/>'
                    f'<circle class="arc" cx="{x:.1f}" cy="{y:.1f}" r="{rr}" style="stroke-width:{3 if d < 2 else 2.4}px" stroke-dasharray="{C * p / 100:.1f} {C:.1f}" transform="rotate(-90 {x:.1f} {y:.1f})"/></g>')
        sh = shape(kind, x, y, r)
        halo = f'<circle class="halo h2" cx="{x:.1f}" cy="{y:.1f}" r="{r + 9}"/><circle class="halo h1" cx="{x:.1f}" cy="{y:.1f}" r="{r + 5}"/>'
        size = {0: 14, 1: 13, 2: 12.5, 3: 12}[d]
        cw = len(name) * size * .57 + 12
        if d == 0:
            lx, ly, anchor = x + r + 10, y - 4, "start"
        else:
            c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
            gap = r + 9
            if c > .35:
                lx, ly, anchor = x + gap, y + 4.5, "start"
            elif c < -.35:
                lx, ly, anchor = x - gap, y + 4.5, "end"
            else:
                lx, ly, anchor = x, (y - gap + 1 if s < 0 else y + gap + 10), "middle"
        lw = cw
        rx = lx if anchor == "start" else lx - lw + 6 if anchor == "end" else lx - lw / 2
        lab = (f'<g class="lb d{d}"><rect x="{rx - 6 + (0 if anchor != "end" else 0):.1f}" y="{ly - 12.5:.1f}" width="{lw:.1f}" height="17.5" rx="4"/>'
               f'<text x="{lx:.1f}" y="{ly:.1f}" text-anchor="{anchor}">{name}</text></g>')
        if kind == "fantasma":
            ring = ""
        title = f"{name} · {KIND_NAME[kind]}" + (f" · {p}%" if p is not None else "") + f" · {path}"
        ns.append(f'<g class="{cls}" data-id="{nid}" data-d="{d}" data-k="{kind}" data-n="{name}" data-t="{KIND_NAME[kind]}" data-pa="{path}"'
                  + (f' data-p="{p}"' if p is not None else "") + f' tabindex="0"><title>{title}</title>{halo}{ring}{sh}{lab}</g>')
    out.append(f'<g class="nodes">{"".join(ns)}</g>')
    out.append(f'<g class="rcs">{"".join(chips)}</g>')
    return "".join(out)


CSS = GG.CSS + r"""
.lmain{flex:1;min-width:0;display:flex;gap:12px;padding:12px;overflow:hidden;position:relative}
.tree{width:240px;flex:none;background:var(--bg);border:1px solid var(--line);border-radius:var(--r-xl);padding:10px 8px;display:flex;flex-direction:column;gap:2px;overflow:auto}
.tree h6{margin:8px 8px 6px;font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3);display:flex;align-items:center;gap:8px}
.tree h6 i{width:8px;height:8px;border-radius:50%;background:var(--m)}
.tr{display:flex;align-items:center;gap:8px;height:28px;padding:0 8px;border-radius:var(--r-xs);color:var(--fg2);font:var(--small);position:relative;white-space:nowrap}
.tr:hover{background:var(--hover);color:var(--fg)}
.tr .i{width:15px;height:15px;color:var(--k)}
.tr .n{margin-left:auto;color:var(--fg3);font:500 11px/1 var(--mono)}
.tr.f1{padding-left:24px}.tr.f2{padding-left:40px}
.tr.sel{background:var(--accent-soft);color:var(--fg);font-weight:500}
.tr.sel::before{content:"";position:absolute;left:0;top:5px;bottom:5px;width:2.5px;border-radius:2px;background:var(--accent)}
.tr .ch{width:12px;height:12px;color:var(--fg3);flex:none}
.lpanel{flex:1;min-width:0;display:flex;flex-direction:column;gap:10px}
.lbar{flex:none;display:flex;align-items:center;gap:10px;flex-wrap:wrap;padding:7px 12px;background:var(--card-bg);border:1px solid var(--line);border-radius:var(--r-lg);box-shadow:inset 0 1px 0 var(--hl),var(--sh-card);min-height:46px}
.fchip{display:inline-flex;align-items:center;gap:8px;height:30px;padding:0 12px 0 8px;border-radius:999px;background:var(--k-nota-soft);border:1px solid color-mix(in srgb,var(--k-nota) 40%,transparent);font:600 13px/1 var(--font)}
.fchip .i{width:15px;height:15px;color:var(--k-nota)}
.lbl{font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3)}
.depth{position:relative;display:inline-flex;align-items:center;justify-content:space-between;width:148px;height:32px;padding:0 10px;border-radius:999px;background:var(--raised);border:1px solid var(--line)}
.depth::before{content:"";position:absolute;left:18px;right:18px;top:15px;height:2px;background:var(--line2)}
.depth .fill{position:absolute;left:18px;top:15px;height:2px;background:var(--accent);width:calc((var(--dv) - 1) * 50% * (112 / 130))}
.depth button{position:relative;width:22px;height:22px;border-radius:50%;background:var(--bg);border:1.5px solid var(--line2);font:600 11px/1 var(--mono);color:var(--fg2)}
.depth button[aria-pressed=true],.depth button.on{border-color:var(--accent);color:var(--accent);background:color-mix(in srgb,var(--accent) 22%,var(--raised))}
.depth button.cur{background:var(--accent);color:var(--onacc);border-color:var(--accent)}
.rfl{display:inline-flex;gap:6px;flex-wrap:wrap}
.rfl button{display:inline-flex;align-items:center;gap:6px;height:26px;padding:0 10px;border-radius:999px;background:var(--raised);border:1px solid var(--line);font:500 12px/1 var(--font);color:var(--fg2)}
.rfl button i{width:10px;height:2px;background:var(--r);display:inline-block}
.rfl button[aria-pressed=true]{background:var(--float);color:var(--fg);border-color:var(--line2)}
.rfl button[aria-pressed=false]{opacity:.45}
.lcv{flex:1;min-height:0}
.gr{fill:none;stroke:var(--line2);stroke-width:1.2}.gr2{stroke:var(--line2)}.gr3{stroke:var(--line2);opacity:.8}
.rl rect{fill:var(--bg);stroke:var(--line2)}.rl text{fill:var(--fg2);font:600 11px/1 var(--font);letter-spacing:.03em}
.rc rect{fill:var(--bg);stroke:var(--r);stroke-opacity:.6}.rc text{fill:var(--r);font:600 11px/1 var(--font)}
.rc{pointer-events:none}
.e path{stroke-width:1.6px;opacity:.78}
.e.dd1 path{stroke-width:2px;opacity:.9}
.e{pointer-events:none}.lcv svg#g .e.r-incorpora path{marker-end:url(#m-incorpora);marker-start:url(#m-incorpora-s)}
.lb rect{fill:var(--bg);stroke:var(--line2)}
.lb.d0 text{font-size:14px;font-weight:700}.lb.d1 text{font-size:13px}.lb.d2 text{font-size:12.5px}.lb.d3 text{font-size:12px;fill:var(--fg);font-weight:500}
.n .rg{display:inline}.fc0 .sh{stroke:var(--k);stroke-width:2.5;fill:var(--k-nota-soft)}
.n.k-fantasma .lb text{fill:var(--fg3);font-style:italic}
.n.off,.e.off,.rc.off{display:none}
.sp .rc{opacity:.32}.sp .n{opacity:.32}.sp .n.hi{opacity:1}.sp .e.hi~*{}
.sp .e{opacity:.1}.sp .e.hi{opacity:1}
.hc.lhc{width:348px}
.depthnote{position:absolute;left:12px;bottom:12px;display:flex;gap:10px;align-items:center;padding:8px 12px;border-radius:var(--r-md);background:var(--float);border:1px solid var(--line2);font:var(--small);color:var(--fg2);box-shadow:var(--sh-card)}
.depthnote .lsh{margin-right:2px}
.treebtn{display:none}
@media (max-width:900px){
 .lmain{padding:8px}
 .tree{display:none;position:absolute;left:8px;top:8px;bottom:8px;z-index:9;box-shadow:var(--sh-float);background:var(--float)}
 .tree.open{display:flex}
 .treebtn{display:inline-flex}
 .depth{width:132px}.lbar .lbl{display:none}
 .depthnote{display:none}
}
"""

TREE = [
    ("fisica", "Fisica 1", [
        ("Cinematica", 24, [("nota", "Moto parabolico", True), ("grafico", "Traiettoria del proiettile", False), ("eq", "Equazione della traiettoria", False),
                            ("formulario", "Formulario Cinematica", False), ("sim", "Lancio di un proiettile", False), ("esercizio", "Esercizio 4.2 · Il cannone", False)]),
        ("Dinamica", 31, None), ("Lavoro ed energia", 17, None), ("Oscillazioni", 14, None), ("Onde", 16, None), ("Termodinamica", 16, None)]),
    ("analisi", "Analisi 1", [("Limiti e continuità", 20, None), ("Derivate", 26, None), ("Integrali", 18, None)]),
    ("geometria", "Geometria", [("Vettori", 16, None), ("Matrici e sistemi", 20, None)]),
]


def tree_html():
    o = []
    for m, name, folders in TREE:
        o.append(f'<h6 class="m-{m}"><i></i>{name}</h6>')
        for f in folders:
            fn, cnt, items = f
            ch = "chevron-down" if items else "chevron-right"
            o.append(f'<div class="tr f1">{ic(ch, "ch")}{ic("folder")}{fn}<span class="n">{cnt}</span></div>')
            for k, t, sel in items or []:
                o.append(f'<div class="tr f2 k-{k}{" sel" if sel else ""}">{ic(KIND_ICON[k])}{t}</div>')
    return "".join(o)


JS = r"""
const svg=$('#g'),cv=$('#cv');let N,E,RC,adj,inc;
const st={depth:3,rel:'tutte'};
function build(){const g=$(st.depth===1?'#vg1':'#vg3');N={};adj={};inc={};E=$$('.e',g);RC=$$('.rc',g);$$('.n',g).forEach(n=>N[n.dataset.id]=n);
 E.forEach(e=>{const a=e.dataset.a,b=e.dataset.b;(adj[a]=adj[a]||new Set()).add(b);(adj[b]=adj[b]||new Set()).add(a);(inc[a]=inc[a]||[]).push(e);(inc[b]=inc[b]||[]).push(e)})}
function view(){svg.querySelectorAll('.v').forEach(v=>v.style.display=(v.dataset.v==='1'&&st.depth===1)||(v.dataset.v==='3'&&st.depth!==1)?'':'none');build()}
function apply(){
 const ok=id=>+N[id].dataset.d<=st.depth,live=e=>{const d=e.dataset;const r=st.rel==='tutte'||(st.rel==='cas'?d.o==='c':d.r===st.rel);return r};
 $$('.n').forEach(n=>n.classList.toggle('off',+n.dataset.d>st.depth));
 E.forEach(e=>e.classList.toggle('off',!(ok(e.dataset.a)&&ok(e.dataset.b))||!live(e)));
 RC.forEach(e=>e.classList.toggle('off',!(ok(e.dataset.a)&&ok(e.dataset.b))||!live(e)));
 $$('.gr2,.d2.rl').forEach(x=>x.style.display=st.depth>=2?'':'none');$$('.gr3,.d3.rl').forEach(x=>x.style.display=st.depth>=3?'':'none');
 $$('.depth button').forEach(b=>{b.classList.toggle('on',+b.dataset.v<=st.depth);b.classList.toggle('cur',+b.dataset.v===st.depth)});
 $('.depth').style.setProperty('--dv',st.depth);$('#dnote').textContent=st.depth===1?'Distanza 1 · 8 oggetti':st.depth===2?'Distanza 1-2 · 19 oggetti':'Distanza 1-3 · 28 oggetti';
}
$$('.depth button').forEach(b=>b.onclick=()=>{st.depth=+b.dataset.v;view();apply()});
$$('.rfl button').forEach(b=>b.onclick=()=>{st.rel=b.dataset.r;$$('.rfl button').forEach(x=>x.setAttribute('aria-pressed',x===b));apply()});
const hc=$('#hc');let pinned=null,tmr=0;
const RELN={cita:'cita',incorpora:'incorpora',richiede:'richiede',applica:'applica',deriva:'deriva-da',caso:'caso-di',esempio:'esempio-di',contraddice:'contraddice',vedi:'vedi'};
function spot(id){svg.classList.add('sp');N[id].classList.add('hi');(adj[id]||[]).forEach(o=>N[o].classList.add('hi'));(inc[id]||[]).forEach(e=>e.classList.add('hi'))}
function unspot(){svg.classList.remove('sp');$$('.hi').forEach(x=>x.classList.remove('hi'));hc.classList.remove('on')}
function card(id){const n=N[id],d=n.dataset;const es=(inc[id]||[]).filter(e=>!e.classList.contains('off'));const f=es.find(e=>(e.dataset.a==='f'||e.dataset.b==='f')&&id!=='f');
 const p=d.p?+d.p:null,mini=(window.MINI||{})[d.n]||'';
 const fo=f?(f.dataset.a===id?`${RELN[f.dataset.r]} Moto parabolico`:`${f.dataset.r==='incorpora'?'incorporata in':'è '+RELN[f.dataset.r]+' da'} Moto parabolico`):'Oggetto fuoco';
 const cas=f&&f.dataset.o==='c';
 hc.innerHTML=`<div class="hd"><span class="tile sm k-${d.k}" style="--c:var(--k)"><svg class="i" aria-hidden="true"><use href="#i-${window.ICON[d.k]}"/></svg></span>
  <div class="tt"><b>${d.n}</b><span>${d.pa}</span></div>${p!==null?`<div class="ring pr" style="--c:var(--${p>=80?'ok':p>=50?'gold':'err'});--p:${p}"><svg viewBox="0 0 52 52"><circle class="bg" cx="26" cy="26" r="21"/><circle class="fg" cx="26" cy="26" r="21" style="stroke-dasharray:132;stroke-dashoffset:${132-132*p/100}"/></svg><b>${p}%</b></div>`:''}</div>
  ${mini?`<div class="mini">${mini}</div>`:''}
  <div class="rel">Relazione col fuoco: <b>${fo}</b>${cas?' · <span class="ok">✓ Verificata dal CAS</span>':''}<br><span class="fg3">${es.length} collegamenti visibili · ${d.t}</span></div>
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
$('#treebtn').onclick=()=>$('#tree').classList.toggle('open');
function fit(){svg.setAttribute('viewBox',innerWidth<=900?'172 14 700 712':'0 0 1044 740')}
fit();addEventListener('resize',fit);
// ancore: #chiaro #scuro #fermo | #profondita-1 #profondita-2 | #hover (Equazione) #hover-grafico | #filtro (solo archi calcolati) #albero
if(flag('profondita-1'))st.depth=1;else if(flag('profondita-2'))st.depth=2;
if(flag('filtro')){st.rel='cas';$$('.rfl button').forEach(x=>x.setAttribute('aria-pressed',x.dataset.r==='cas'))}
view();apply();
if(flag('albero'))$('#tree').classList.add('open');
if(flag('hover')){const id=flag('hover-grafico')?'a4':(flag('hover-nota')?'f':'a7');pinned=id;spot(id);card(id)}
"""


def build(d):
    minis = dict(GG.MINI)
    minis["Traiettoria del proiettile"] = GG.parabola_mini()
    minis["Equazione della traiettoria"] = GG.MINI["Equazione della traiettoria"]
    v3, v1 = render(False), render(True)
    # lo script lavora su un solo set di nodi: la variante a profondità 1 riposiziona solo i nodi del primo anello
    body_svg = f'<g class="v" id="vg3" data-v="3">{v3}</g><g class="v" id="vg1" data-v="1" style="display:none">{v1}</g>'
    rfl = ("".join(f'<button data-r="{r}" aria-pressed="{"true" if r == "tutte" else "false"}">' + (f'<i class="r-{r}"></i>' if r not in ("tutte", "cas") else "") + t + "</button>"
                   for r, t in (("tutte", "Tutte"), ("richiede", "richiede"), ("incorpora", "incorpora"), ("cas", "✨ calcolate CAS"))))
    body = f"""<main class="main lmain">
 <aside class="tree" id="tree" aria-label="Albero del vault">{tree_html()}</aside>
 <section class="lpanel">
  <div class="lbar">
   <button class="btn sm ghost treebtn" id="treebtn">{ic("menu")}Albero</button>
   <button class="btn sm ghost">{ic("arrow-left")}Torna alla nota</button>
   <span class="lbl">Fuoco</span><span class="fchip">{ic("file-text")}Moto parabolico</span>
   <span class="vs"></span><span class="lbl">Profondità</span>
   <div class="depth" role="group" aria-label="Profondità"><span class="fill"></span><button data-v="1">1</button><button data-v="2">2</button><button data-v="3">3</button></div>
   <span class="vs"></span><span class="lbl">Relazioni</span><div class="rfl">{rfl}</div>
   <span class="sp"></span><button class="btn sm">{ic("crosshair")}Anelli</button>
  </div>
  <section class="cv lcv" id="cv" aria-label="Grafo locale di Moto parabolico">
   <svg id="g" viewBox="0 0 {WW} {HH}" preserveAspectRatio="xMidYMid meet" class="arrows" role="img" aria-label="Grafo locale radiale, 28 oggetti attorno a Moto parabolico">{body_svg}</svg>
   <div class="depthnote">{legend_shape("nota")}<span id="dnote"></span><span class="fg3">· layout stabile: cambiare profondità non sposta gli anelli interni</span></div>
   <div class="zoom"><div class="grp"><button class="ibtn" aria-label="Riduci">{ic("minus")}</button><span>100%</span><button class="ibtn" aria-label="Ingrandisci">{ic("plus")}</button></div></div>
   <div class="hc" id="hc" role="dialog" aria-label="Anteprima"></div>
  </section>
 </section>
</main></div>"""
    js = f"window.ICON={json.dumps(KIND_ICON)};window.MINI={json.dumps(minis, ensure_ascii=False)};\n" + JS
    crumb = (f'<a href="quaderno.html">Quaderno</a>{ic("chevron-right", "i sm")}<a href="#">Fisica 1</a>{ic("chevron-right", "i sm")}'
             f'<a href="#">Cinematica</a>{ic("chevron-right", "i sm")}<b>Moto parabolico</b><span class="fg3">· Grafo locale</span>')
    html = page("Athena · Grafo locale (V-03, Tavola 3)", crumb, CSS, body, js)
    (OUT / "grafo-locale.html").write_text(html, encoding="utf-8")
    return dict(bytes=len(html), nodes=len(N) + 1, edges=len(E))
