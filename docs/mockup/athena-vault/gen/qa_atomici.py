"""Tavola 4 (V-03): atomici.html. Equazione, grafico, simulazione come oggetti (resa, legenda, proprietà, «usata in»)."""
from qa_comune import *
import qa_plot as P

CSS = r"""
.obj{display:none}.obj.on{display:block}
body.ins .obj{display:block}
.osec{padding:18px 24px 22px;border-bottom:1px solid var(--line)}
.osec:last-child{border-bottom:0}
.ins-l{display:none;font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3);margin-bottom:10px}
body.ins .ins-l{display:block}
.oh{display:flex;flex-direction:column;gap:10px;margin-bottom:14px}
.oh .r1{display:flex;align-items:center;gap:10px;flex-wrap:wrap}
.oh h2{font:var(--heading);letter-spacing:var(--heading-ls)}
.oh .sub{font:var(--small);color:var(--fg3)}
.oh .r2{display:flex;gap:6px;flex-wrap:wrap}
.stage{position:relative;background:var(--bg);border:1px solid var(--line2);border-radius:var(--r-lg);min-height:116px;display:grid;place-items:center;padding:22px 16px;font-size:26px}
.stage .sw{position:absolute;right:10px;top:10px;margin:0;width:auto;height:auto}
.stage .dsl{position:absolute;left:14px;bottom:10px;font:11.5px/1 var(--mono);color:var(--fg3)}
.g75{display:grid;grid-template-columns:7fr 5fr;gap:14px;margin-top:14px}
.box h4{font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3);margin-bottom:8px}
.leg{display:flex;align-items:center;gap:9px;height:36px;border-bottom:1px solid var(--line)}
.leg:last-child{border-bottom:0}
.leg>.sy{width:28px;height:28px;border-radius:8px;background:var(--raised);display:grid;place-items:center;font-size:16px;color:var(--fg);flex:none}
.leg .nm{flex:1;min-width:0;font:13.5px/1.2 var(--font);overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.leg .un{font:500 12px/1 var(--mono);color:var(--fg2);background:var(--raised);border-radius:999px;padding:4px 8px;flex:none}
.leg .ro{font:11.5px/1 var(--font);color:var(--fg3);width:78px;text-align:right;flex:none}
.cond{display:flex;flex-wrap:wrap;gap:6px;background:var(--raised);border:1px solid var(--line);border-radius:var(--r-md);padding:10px}
.cond>span{background:var(--bg);border:1px solid var(--line);border-radius:999px;padding:4px 10px;font-size:14px}
.inv{display:flex;align-items:center;gap:8px;background:var(--raised);border:1px solid var(--line);border-radius:var(--r-sm);padding:7px 10px;margin-top:6px;min-height:40px}
.inv .f{flex:1;min-width:0;font-size:14px}.inv .tg{font:500 11px/1 var(--mono);color:var(--fg3);flex:none}
.usa{display:grid;grid-template-columns:1fr 1fr;gap:14px;margin-top:16px}
.usa .grp{margin:0}
.fig{background:var(--bg);border:1px solid var(--line2);border-radius:var(--r-lg);overflow:hidden}
.fig svg{display:block}
.params{display:flex;flex-direction:column;gap:12px;margin-top:12px;background:var(--raised);border:1px solid var(--line);border-radius:var(--r-md);padding:12px 14px}
.prow{display:grid;grid-template-columns:1fr 1fr;gap:22px}
.sl{display:flex;flex-direction:column;gap:7px}
.sl .t{display:flex;align-items:baseline;justify-content:space-between;font:500 13px/1 var(--font);color:var(--fg2)}
.sl .t b{font:600 13px/1 var(--mono);color:var(--fg)}
.trk{position:relative;height:18px}.trk::before{content:"";position:absolute;left:0;right:0;top:7px;height:4px;border-radius:2px;background:var(--line2)}
.trk i{position:absolute;left:0;top:7px;height:4px;border-radius:2px;background:var(--accent);width:var(--p)}
.trk u{position:absolute;top:2px;left:calc(var(--p) - 7px);width:14px;height:14px;border-radius:50%;background:var(--accent);box-shadow:0 0 0 3px var(--accent-soft),0 1px 2px #0006}
.sl .rg{display:flex;justify-content:space-between;font:10.5px/1 var(--mono);color:var(--fg3)}
.notes{margin-top:12px;font:var(--body);color:var(--fg2)}
.notes b{color:var(--fg)}
.tp{display:flex;align-items:center;gap:10px;height:44px;margin-top:10px;background:var(--raised);border:1px solid var(--line);border-radius:var(--r-md);padding:0 10px}
.tp .play{width:34px;height:34px;border-radius:50%;background:var(--accent);color:var(--onacc);display:grid;place-items:center;flex:none}
.tp .play .i{width:16px;height:16px}
.tp .scr{flex:1;min-width:60px}
.tp .tt{font:500 12.5px/1 var(--mono);color:var(--fg);white-space:nowrap}
.metrics{display:grid;grid-template-columns:repeat(4,1fr);gap:8px;margin-top:10px}
.mt{background:var(--raised);border:1px solid var(--line);border-radius:var(--r-md);padding:9px 12px;display:flex;flex-direction:column;gap:5px;min-width:0}
.mt span{font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3);white-space:nowrap}
.mt b{font:600 16px/1 var(--mono);font-variant-numeric:tabular-nums;color:var(--fg);white-space:nowrap}
.mt small{font:11px/1 var(--mono);color:var(--fg3)}
.pset{display:flex;flex-wrap:wrap;align-items:center;gap:6px}
.usa-sum{display:flex;align-items:center;gap:10px;margin-top:16px;padding:9px 12px;background:var(--raised);border:1px solid var(--line);border-radius:var(--r-md);font:var(--small);color:var(--fg2)}
.usa-sum .i{width:15px;height:15px;color:var(--fg3);flex:none}.usa-sum b{color:var(--fg)}.usa-sum a{margin-left:auto;color:var(--accent);white-space:nowrap}
@media (min-width:901px){.usa{display:none}}
@media (max-width:900px){.usa-sum{display:none}}
.sim-c{position:relative}
.sim-c .mini{position:absolute;right:10px;top:10px;width:230px;background:var(--surface);border:1px solid var(--line2);border-radius:var(--r-md);padding:4px 6px 2px}
.rp{display:none}.rp.on{display:block}
.pr-row{display:flex;justify-content:space-between;align-items:center;gap:8px;padding:7px 0;border-bottom:1px solid var(--line);font:13px/1.2 var(--font);min-width:0}
.pr-row span{color:var(--fg3);flex:none}.pr-row b{font-weight:500;color:var(--fg);text-align:right;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;min-width:0}
.pr-row b.m{font:500 11.5px/1.2 var(--mono)}
.gl2{background:var(--bg);border:1px solid var(--line);border-radius:var(--r-md);overflow:hidden}
.rtab .lc .l1 .tt{font-weight:500}
.tabs2{display:flex;gap:2px;padding:0 4px}
.rtab.on{display:block}
.num{font:600 11px/1 var(--mono);color:var(--fg3);width:14px;flex:none}
@media (max-width:900px){.g75,.usa,.prow{grid-template-columns:1fr}.metrics{grid-template-columns:1fr 1fr}.osec{padding:16px}.sim-c .mini{position:static;width:auto;margin:8px}}
"""


def m(s):  # matematica inline
    return f'<span class="math">{s}</span>'


EQ = ('<i>y</i>(<i>x</i>) = <i>x</i> tan <i>θ</i> − <span class="frac"><span><i>g</i></span><span>2 <i>v</i><sub>0</sub><sup>2</sup> cos<sup>2</sup> <i>θ</i></span></span> <i>x</i><sup>2</sup>')


def used(kind, title, rel, note, origin="written", n=None):
    num = f'<span class="num">{n}</span>' if n else ""
    return (f'<div class="lc kd-{kind}"><div class="l1">{num}{kic(kind)}<span class="tt" title="{title}">{title}</span>{rel_chip(rel, origin)}</div>'
            f'<div class="proof" style="font-family:var(--font);font-size:12px;color:var(--fg2)">{note}</div></div>')


def sec_eq():
    leg = "".join(f'<div class="leg"><span class="sy math"><i>{s}</i></span><span class="nm">{n}</span><span class="un">{u}</span><span class="ro">{r}</span></div>'
                  for s, n, u, r in [("y", "Quota verticale", "m", "Dipendente"), ("x", "Distanza orizzontale", "m", "Indipendente"),
                                     ("θ", "Angolo di alzo", "rad", "Parametro"), ("v<sub>0</sub>", "Velocità iniziale", "m/s", "Parametro"),
                                     ("g", "Accelerazione di gravità", "m/s²", "Costante 9,81")])
    cond = ('<div class="cond"><span class="math"><i>v</i><sub>0</sub> &gt; 0</span><span class="math">cos <i>θ</i> ≠ 0 ⇔ <i>θ</i> ∈ (−<span class="frac"><span>π</span><span>2</span></span>, <span class="frac"><span>π</span><span>2</span></span>)</span>'
            '<span class="math"><i>a</i><sub>attrito</sub> = 0</span></div>')
    inv = lambda tg, f: f'<div class="inv"><span class="f math">{f}</span><button class="ibtn s" title="Incorpora questa forma" aria-label="Incorpora questa forma">{ic("copy","i")}</button></div>'
    invs = (inv("isola v₀", '<i>v</i><sub>0</sub> = <span class="frac"><span><i>x</i></span><span>cos <i>θ</i></span></span><span class="rad"><b>√</b><span><span class="frac"><span><i>g</i></span><span>2(<i>x</i> tan <i>θ</i> − <i>y</i>)</span></span></span></span>')
            + inv("y = 0", '<i>x</i><sub><i>G</i></sub> = <span class="frac"><span><i>v</i><sub>0</sub><sup>2</sup> sin 2<i>θ</i></span><span><i>g</i></span></span>')
            + inv("y<sub>max</sub>", '<i>H</i> = <span class="frac"><span><i>v</i><sub>0</sub><sup>2</sup> sin<sup>2</sup> <i>θ</i></span><span>2<i>g</i></span></span>'))
    u1 = (used("nota", "Moto parabolico", "incorpora", "Incorporata (§2)", "structural") + used("formulario", "Formulario Cinematica", "incorpora", "Riga #4 della tabella", "structural")
          + used("lavagna", "Lavagna · Moto 2D", "incorpora", "Card viva, parametri propri", "structural"))
    u2 = (used("esercizio", "Es. 4.2 Tiro del cannone", "applica", "✓ chiave canonica nel passo 3", "computed")
          + used("svolti", "Lancio dal balcone", "applica", "✓ forma inversa (isola v₀)", "computed"))
    u3 = used("nota", "Gittata e angolo ottimo", "cita", "«…dalla [[Equazione della traiettoria]]…»", "written")
    usum = (f'<div class="usa-sum">{ic("link","i")}<span><b>Usata in 6 oggetti del vault</b> · 3 incorporamenti, 2 applicazioni calcolate dal CAS, 1 citazione</span>'
            f'<a href="#p-right">Vedi il dettaglio nel pannello a destra →</a></div>')
    return f"""<section class="obj osec kd-eq" id="o-equazione"><div class="ins-l">A · Equazione</div>
<div class="oh"><div class="r1"><span class="kchip">{kic("eq")}Equazione</span><h2>Equazione della traiettoria</h2><span class="pill cas">{ic("shield-check","i")}Verificata simbolicamente dal CAS</span></div>
<div class="r2"><button class="btn s">{ic("pencil","i")}Modifica nell'editor matematico</button><button class="btn s">{ic("layers","i")}Crea carta «Isola variabile»</button><button class="btn s ghost">{ic("link","i")}Copia link [[…]]</button></div></div>
<div class="stage"><button class="btn xs sw">LaTeX / DSL</button><span class="math">{EQ}</span><span class="dsl">y = x*tan(th) − g*x^2/(2*v0^2*cos(th)^2)</span></div>
<div class="g75"><div class="box"><h4>Legenda dei simboli · 5</h4>{leg}</div>
<div class="box"><h4>Condizioni di validità</h4>{cond}<h4 style="margin-top:14px">Forme inverse calcolate dal CAS</h4>{invs}</div></div>
{usum}<div class="usa"><details class="grp" open><summary>{ic("chevron-down","i")}Incorporamenti strutturali<b>3</b></summary>{u1}</details>
<details class="grp cmp" open><summary>{ic("chevron-down","i")}✨ Applicazioni calcolate dal CAS<b>2</b></summary>{u2}</details>
<details class="grp" open><summary>{ic("chevron-down","i")}Citata<b>1</b></summary>{u3}</details></div></section>"""


def slider(lab, val, lo, hi, p):
    return f'<div class="sl"><div class="t"><span>{lab}</span><b>{val}</b></div><div class="trk" style="--p:{p}%"><i></i><u></u></div><div class="rg"><span>{lo}</span><span>{hi}</span></div></div>'


def sec_graf():
    return f"""<section class="obj osec kd-grafico" id="o-grafico"><div class="ins-l">B · Grafico</div>
<div class="oh"><div class="r1"><span class="kchip">{kic("grafico")}Grafico 2D</span><h2>Traiettoria del proiettile</h2><span class="pill cas">{ic("check","i")}Calcolato dal motore</span></div>
<div class="r2"><button class="btn s pri">{ic("maximize-2","i")}Apri nell'area grafica</button><button class="btn s">{ic("link","i")}Copia link [[…]]</button><button class="btn s ghost">{ic("pencil","i")}Modifica la DSL</button></div></div>
<div class="fig">{P.big_graph()}</div>
<div class="params"><div class="prow">{slider("<i class='math'>v</i><sub style='font-size:10px'>0</sub> velocità iniziale","20,0 m/s","5","50",33)}{slider("<i class='math'>θ</i> angolo di alzo","45,0°","5°","85°",50)}</div>
<div class="ns">I documenti che incorporano questo grafico possono sovrascrivere <span class="math"><i>v</i><sub>0</sub></span> e <span class="math"><i>θ</i></span> senza alterare questo file.</div></div>
<div class="notes"><b>Note e osservazioni.</b> La parabola di sicurezza (tratteggio oro) è l'inviluppo di tutte le traiettorie con <span class="math"><i>v</i><sub>0</sub></span> = 20 m/s: ogni punto sopra di essa è irraggiungibile, qualunque sia <span class="math"><i>θ</i></span>.</div></section>"""


def sec_sim():
    svg, th, v, T = P.pendulum()
    mt = "".join(f'<div class="mt"><span>{a}</span><b>{b}</b><small>{c}</small></div>' for a, b, c in
                 [("Periodo T", "2,198 s", "2π√(L/g)"), ("Pulsazione ω", "2,859 rad/s", "√(g/L)"), ("Velocità v(t)", f"{v:.3f} m/s".replace(".", ","), "t = 1,25 s"), ("Energia E", "0,201 J", "conservata")])
    ps = ("".join(f'<span class="pill mono">{x}</span>' for x in ["m = 0,50 kg", "g = 9,81 m/s²"])
          + f'<span class="sp" style="flex:1"></span><button class="btn xs ghost" title="Reimposta i valori predefiniti">{ic("rotate-ccw","i")}Reimposta</button>')
    pr = (f'<div class="params"><div class="prow">{slider("<i class=\'math\'>L</i> lunghezza","1,20 m","0,1 m","5,0 m",22)}'
          f'{slider("<i class=\'math\'>θ</i><sub style=\'font-size:10px\'>0</sub> angolo iniziale","15,0°","1°","80°",18)}</div>'
          f'<div class="ns">I valori cambiano il periodo <span class="math"><i>T</i></span> e l’energia <span class="math"><i>E</i></span> in tempo reale; il file originale resta intatto finché non salvi.</div>'
          f'<div class="pset">{ps}</div></div>')
    return f"""<section class="obj osec kd-sim" id="o-simulazione"><div class="ins-l">C · Simulazione</div>
<div class="oh"><div class="r1"><span class="kchip">{kic("sim")}Simulazione fisica</span><h2>Pendolo semplice <span class="math" style="font-size:18px;color:var(--fg2)">(<i>L</i> = 1,2 m)</span></h2></div>
<div class="sub">Oscillazioni armoniche e grandi angoli</div>
<div class="r2"><button class="btn s pri">{ic("maximize-2","i")}Apri nel laboratorio fisico</button><button class="btn s">{ic("link","i")}Copia link [[…]]</button></div></div>
<div class="fig sim-c">{svg}<div class="mini">{P.theta_plot()}</div></div>
<div class="tp"><button class="play" aria-label="Riproduci">{ic("play","i")}</button><button class="ibtn s" aria-label="Passo indietro">{ic("skip-back","i")}</button><button class="ibtn s" aria-label="Passo avanti">{ic("skip-forward","i")}</button><button class="ibtn s" aria-label="Azzera">{ic("rotate-ccw","i")}</button>
<div class="scr"><div class="trk" style="--p:25%"><i></i><u></u></div></div><span class="tt">t = 1,25 s / 5,00 s</span><div class="seg"><button aria-pressed="false">0,5×</button><button aria-pressed="true">1×</button><button aria-pressed="false">2×</button></div></div>
<div class="metrics">{mt}</div>{pr}
<div class="notes ns" style="margin-top:10px">Vettori disegnati dal motore: tensione <b style="color:var(--s0)">T</b>, peso <b style="color:var(--s6)">mg</b> con componenti radiale e tangenziale, velocità <b style="color:var(--s2)">v</b>. A t = 1,25 s la sfera è a −13,6° e risale verso il centro.</div></section>"""


def tabs_row(n):
    return ('<div class="rtabs"><div class="seg" role="tablist">'
            f'<button data-t="a" aria-pressed="true">Usata in<b>{n}</b></button><button data-t="b" aria-pressed="false">Proprietà</button><button data-t="c" aria-pressed="false">Grafo locale</button></div></div>')


def props(rows, extra=""):
    return '<div class="grp"><div class="hint" style="margin:4px 0 4px;text-transform:uppercase;font:var(--eyebrow);letter-spacing:var(--eyebrow-ls)">Proprietà</div>' + "".join(
        f'<div class="pr-row"><span>{a}</span><b class="{c}">{b}</b></div>' for a, b, c in rows) + extra + "</div>"


def gl(center, nbrs):
    import math
    cx, cy, o = 158, 120, [f'<svg viewBox="0 0 316 240" width="100%" style="display:block">']
    o.append(f'<ellipse cx="{cx}" cy="{cy}" rx="72" ry="86" fill="none" stroke="var(--line)"/>')
    pos = []
    for i, (k, lab, rel, d, og) in enumerate(nbrs):
        a = -math.pi / 2 + 2 * math.pi * i / len(nbrs) + .3
        pos.append((cx + 70 * math.cos(a), cy + 84 * math.sin(a)))
    for (k, lab, rel, d, og), (x, y) in zip(nbrs, pos):
        o.append(edge(x, y, cx, cy, rel, og, 12, 8) if d == "in" else edge(cx, cy, x, y, rel, og, 8, 12))
    for (k, lab, rel, d, og), (x, y) in zip(nbrs, pos):
        o.append(node(k, round(x, 1), round(y, 1), 7.5))
        an = "end" if x < cx - 6 else ("start" if x > cx + 6 else "middle")
        o.append(f'<text x="{x+(-11 if an=="end" else 11 if an=="start" else 0):.1f}" y="{y+(4 if an!="middle" else (-11 if y<cy else 19)):.1f}" text-anchor="{an}" font-size="10.5" font-family="Geist,sans-serif" fill="var(--fg2)" stroke="var(--bg)" stroke-width="3.5" paint-order="stroke">{lab}</text>')
    o.append(f'<circle cx="{cx}" cy="{cy}" r="14" fill="none" stroke="var(--accent)" stroke-width="2"/>' + node(center[0], cx, cy, 10)
             + f'<text x="{cx}" y="{cy+30}" text-anchor="middle" font-size="11" font-weight="600" font-family="Geist,sans-serif" fill="var(--fg)" stroke="var(--bg)" stroke-width="3.5" paint-order="stroke">{center[1]}</text></svg>')
    return f'<div class="gl2">{"".join(o)}</div>'


def right():
    eq_a = (f'<details class="grp" open><summary>{ic("chevron-down","i")}Incorporamenti strutturali<b>3</b></summary>'
            + used("nota", "Moto parabolico", "incorpora", "Incorporata (§2)", "structural", 1) + used("formulario", "Formulario Cinematica", "incorpora", "Riga #4 della tabella", "structural", 2)
            + used("lavagna", "Lavagna · Moto 2D", "incorpora", "Card viva, parametri propri", "structural", 3) + '</details>'
            + f'<details class="grp cmp" open><summary>{ic("chevron-down","i")}✨ Calcolati dal CAS<b>2</b></summary>'
            + used("esercizio", "Es. 4.2 Tiro del cannone", "applica", "✓ chiave canonica nel passo 3", "computed", 4) + used("svolti", "Lancio dal balcone", "applica", "✓ forma inversa (isola v₀)", "computed", 5) + '</details>'
            + f'<details class="grp" open><summary>{ic("chevron-down","i")}Citata<b>1</b></summary>' + used("nota", "Gittata e angolo ottimo", "cita", "«…dalla [[Equazione della traiettoria]]…»", "written", 6) + '</details>')
    eq_p = props([("Dominio", "Cinematica 2D", ""), ("Chiave CAS", "y−x*tan(th)+g*x^2/…", "m"), ("Padronanza", "84%", ""), ("Carte generate", "3 attive", ""), ("Modificata", "oggi, 10:42", "")],
                 f'<button class="btn s acc" style="margin-top:10px">{ic("layers","i")}Genera carta «Isola v₀»</button>')
    eq_c = gl(("eq", "Eq. traiettoria"), [("nota", "Moto parabolico", "incorpora", "in", "structural"), ("formulario", "Formulario", "incorpora", "in", "structural"),
                                          ("lavagna", "Lavagna 2D", "incorpora", "in", "structural"), ("esercizio", "Es. 4.2", "applica", "in", "computed"),
                                          ("svolti", "Lancio balcone", "applica", "in", "computed"), ("nota", "Leggi orarie", "deriva", "out", "written")])
    gr_a = (f'<details class="grp" open><summary>{ic("chevron-down","i")}Incorporamenti<b>2</b></summary>'
            + used("nota", "Moto parabolico", "incorpora", "Parametri propri: v₀ = 20 m/s, θ = 45°", "structural", 1) + used("lavagna", "Lavagna · Moto 2D", "incorpora", "Card viva sincronizzata", "structural", 2) + '</details>'
            + f'<details class="grp" open><summary>{ic("chevron-down","i")}Illustra<b>1</b></summary>' + used("esercizio", "Es. 4.2 Tiro del cannone", "esempio", "Il grafico mostra il caso a 45°", "written", 3) + '</details>')
    gr_p = props([("Dominio", "Cinematica 2D", ""), ("Funzioni", "2 · y(x), inviluppo", ""), ("Parametri", "v₀, θ", "m"), ("Calcolato da", "athena-math", "m"), ("Padronanza", "71%", "")])
    gr_c = gl(("grafico", "Traiettoria"), [("nota", "Moto parabolico", "incorpora", "in", "structural"), ("lavagna", "Lavagna 2D", "incorpora", "in", "structural"),
                                           ("esercizio", "Es. 4.2", "esempio", "in", "written"), ("eq", "Eq. traiettoria", "deriva", "out", "written")])
    si_a = (f'<details class="grp" open><summary>{ic("chevron-down","i")}Incorporamenti<b>2</b></summary>'
            + used("nota", "Oscillazioni e pendolo", "incorpora", "Parametro proprio: L = 1,0 m", "structural", 1) + used("lavagna", "Lavagna · Ripasso oscillazioni", "incorpora", "Card viva, L = 1,2 m", "structural", 2) + '</details>'
            + f'<details class="grp" open><summary>{ic("chevron-down","i")}Illustra<b>1</b></summary>' + used("esercizio", "Es. 7.3 Periodo del pendolo", "esempio", "Verifica numerica di T", "written", 3) + '</details>')
    si_p = props([("Dominio", "Oscillazioni", ""), ("Motore", "mathesis-mech", "m"), ("Integratore", "RK4, Δt = 5 ms", "m"), ("Parametri", "L, θ₀, m, g", "m"), ("Padronanza", "62%", "")])
    si_c = gl(("sim", "Pendolo semplice"), [("nota", "Oscillazioni", "incorpora", "in", "structural"), ("lavagna", "Lavagna rip.", "incorpora", "in", "structural"),
                                            ("esercizio", "Es. 7.3", "esempio", "in", "written"), ("eq", "T = 2π√(L/g)", "deriva", "out", "written")])
    pan = lambda o, n, a, p, c: (f'<div class="rp" data-o="{o}">{tabs_row(n)}<div class="rtab on" data-p="a">{a}</div><div class="rtab" data-p="b">{p}</div><div class="rtab" data-p="c">{c}</div></div>')
    return ('<section class="pane p-right" id="p-right" aria-label="Pannello destro">' + pan("equazione", 6, eq_a, eq_p, eq_c)
            + pan("grafico", 3, gr_a, gr_p, gr_c) + pan("simulazione", 3, si_a, si_p, si_c) + '</section>')


def tree():
    r = [section("--s1", "Fisica 1", 118), row(1, "folder", "Cinematica", '<span class="ct">24</span>', folder=True),
         row(2, "nota", "Moto parabolico", ring(78)), row(2, "grafico", "Traiettoria del proiettile", "", "", 'data-obj="grafico"'),
         row(2, "eq", "Equazione della traiettoria", ring(84), "", 'data-obj="equazione"'), row(2, "formulario", "Formulario Cinematica"),
         row(2, "esercizio", "Es. 4.2 Tiro del cannone"), row(1, "folder", "Oscillazioni", '<span class="ct">19</span>', folder=True),
         row(2, "sim", "Pendolo semplice", "", "", 'data-obj="simulazione"'), row(2, "nota", "Moto armonico", ring(62)),
         row(1, "folder", "Dinamica", '<span class="ct">31</span>', folder=False), section("--s0", "Analisi 1", 112, False), section("--s2", "Geometria", 74, False)]
    f = ('<div class="tree-f">' f'<div class="tr">{ic("bookmark","i")}<span class="lb">Segnalibri</span><span class="ct">4</span></div>'
         f'<div class="tr">{ic("activity","i")}<span class="lb">Da sistemare</span><span class="rbd2">7</span></div>'
         f'<div class="tr">{ic("trash-2","i")}<span class="lb">Cestino</span><span class="ct">3</span></div></div>')
    head = (f'<div class="tree-h"><div class="tfilter">{ic("search","i")}<span>Filtra 304 oggetti…</span></div><button class="ibtn s" aria-label="Nuovo">{ic("plus","i")}</button><button class="ibtn s" aria-label="Ordina">{ic("arrow-down-up","i")}</button></div>')
    return f'<section class="pane p-tree" id="p-tree" aria-label="Albero del vault">{head}<div class="tree">{"".join(r)}</div>{f}</section>'


def doc():
    bar = (f'<div class="obar"><button class="btn s dr-btn" data-drawer="d-tree">{ic("menu","i")}Albero</button>'
           f'<span class="kchip" id="kc"></span><span class="st" id="sv">Oggetti atomici · Equazione · Grafico · Simulazione</span><span class="sp"></span>'
           f'<span class="acts"><div class="seg" id="oseg"><button data-o="equazione">Equazione</button><button data-o="grafico">Grafico</button><button data-o="simulazione">Simulazione</button><button data-o="insieme">Insieme</button></div>'
           f'<button class="btn s dr-btn" data-drawer="d-right">{ic("link","i")}Usata in</button></span></div>')
    return f'<section class="pane p-doc" id="p-doc" aria-label="Oggetto atomico">{bar}<div class="sheet">{sec_eq()}{sec_graf()}{sec_sim()}</div></section>'


JS = r"""
const NAMES={equazione:['Equazione della traiettoria','eq','sigma','Equazione'],grafico:['Traiettoria del proiettile','grafico','line-chart','Grafico 2D'],simulazione:['Pendolo semplice','sim','orbit','Simulazione']};
function show(o){const ins=o==='insieme',cur=ins?'equazione':o;document.body.classList.toggle('ins',ins);
 $$('.obj').forEach(x=>x.classList.toggle('on',x.id==='o-'+cur));$$('.rp').forEach(x=>x.classList.toggle('on',x.dataset.o===cur));
 $$('#oseg button').forEach(b=>b.setAttribute('aria-pressed',b.dataset.o===o));
 $$('.tr[data-obj]').forEach(t=>t.classList.toggle('sel',t.dataset.obj===cur));
 const n=NAMES[cur],k=$('#kc');k.className='kchip kd-'+n[1];k.innerHTML='<svg class="i" aria-hidden="true"><use href="#i-'+n[2]+'"/></svg>'+n[3];
 $('#crumb').innerHTML=['Quaderno','Fisica 1',cur==='simulazione'?'Oscillazioni':'Cinematica'].map(x=>'<a href="#">'+x+'</a>').join('<svg class="i sm"><use href="#i-chevron-right"/></svg>')+'<svg class="i sm"><use href="#i-chevron-right"/></svg><b>'+(ins?'Oggetti atomici':n[0])+'</b>';}
$$('#oseg button').forEach(b=>b.onclick=()=>show(b.dataset.o));
$$('.tr[data-obj]').forEach(t=>t.onclick=()=>show(t.dataset.obj));
$$('.rp .seg button').forEach(b=>b.onclick=()=>{const rp=b.closest('.rp');$$('.seg button',rp).forEach(x=>x.setAttribute('aria-pressed',x===b));$$('.rtab',rp).forEach(x=>x.classList.toggle('on',x.dataset.p===b.dataset.t))});
const start=['equazione','grafico','simulazione','insieme'].find(x=>h.includes(x))||'insieme';show(start);
if(h.includes('proprieta'))$$('.rp.on .seg button')[1].click();if(h.includes('grafo-mini'))$$('.rp.on .seg button')[2].click();
"""


def build():
    main = tree() + doc() + right()
    html = page("Athena · Oggetti atomici", "qa_atomici.py", CSS, ["Quaderno", "Fisica 1", "Cinematica", "Oggetti atomici"], main, JS)
    write("atomici.html", html)


if __name__ == "__main__":
    build()
