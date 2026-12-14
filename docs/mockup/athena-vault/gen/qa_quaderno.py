"""Tavola 1 (V-03): quaderno.html. Albero 240 px · nota «Moto parabolico» con tre incorporamenti · pannello destro a schede."""
import math
from qa_comune import *
import qa_plot as P

CSS = r"""
.note-wrap{max-width:680px;margin:0 auto;padding:20px 28px 28px}
.note-wrap h1{font:var(--display);letter-spacing:var(--display-ls);margin:0 0 8px}
.props{display:flex;flex-wrap:wrap;gap:6px;align-items:center;padding:6px 0 14px;border-bottom:1px solid var(--line);margin-bottom:12px}
.props .al{font:12.5px/1 var(--font);color:var(--fg3);margin-left:4px}
.props .pr{display:inline-flex;align-items:center;gap:6px}
.pr .mr{margin:0;transform:rotate(-90deg);width:16px;height:16px}
.note-wrap p{font:var(--body);letter-spacing:var(--body-ls);margin:10px 0;color:var(--fg)}
.wl{display:inline-flex;align-items:center;gap:5px;height:22px;padding:0 7px;border-radius:6px;vertical-align:1px;white-space:nowrap;font:500 13px/1 var(--font);
  background:color-mix(in srgb,var(--k-nota) 12%,transparent);border:1px solid color-mix(in srgb,var(--k-nota) 28%,transparent);color:var(--fg)}
.wl .i{width:12px;height:12px}.wl em{font:500 10.5px/1 var(--mono);font-style:normal;color:var(--rc)}
.wl.gh{background:transparent;border:1px dashed var(--fg3);color:var(--fg2)}
.wl.fn{background:color-mix(in srgb,var(--k-fonte) 12%,transparent);border-color:color-mix(in srgb,var(--k-fonte) 30%,transparent)}
.embed{--k-target:var(--kc);background:var(--raised);border:1px solid var(--line2);border-left:3px solid var(--kc);border-radius:var(--r-lg);overflow:hidden;margin:14px 0;transition:border-color var(--d-fast)}
.embed:hover{border-color:color-mix(in srgb,var(--kc) 45%,var(--line2));border-left-color:var(--kc)}
.embed-h{display:flex;align-items:center;gap:8px;min-height:36px;padding:6px 8px 6px 12px;background:color-mix(in srgb,var(--surface) 65%,var(--raised));border-bottom:1px solid var(--line);flex-wrap:nowrap}
.embed-h .tt{font:600 13px/1.2 var(--font);color:var(--fg);white-space:nowrap}
.embed-h .from{font:12px/1.2 var(--font);color:var(--fg3);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;min-width:0;flex:1 1 auto}
.embed-h .acts{margin-left:auto;display:flex;gap:4px;align-items:center}
.embed-h .i{width:15px;height:15px}
.par{font:500 11.5px/1 var(--mono);height:22px;display:inline-flex;align-items:center;padding:0 8px;border-radius:999px;border:1px solid color-mix(in srgb,var(--accent) 35%,transparent);color:var(--fg);background:var(--bg);white-space:nowrap}
.par i{font-family:"STIX Two Math",Georgia,serif;font-size:13px;margin-right:1px}
.embed-b{padding:12px 16px}
.embed-b.sys{display:flex;gap:16px;align-items:center;font-size:17px}
.embed-b .nt{font:12.5px/17px var(--font);color:var(--fg2);flex:1;border-left:1px solid var(--line);padding-left:14px}
.embed.eq .embed-b{text-align:center;font-size:20px;padding:16px 16px 10px}
.legb{display:flex;gap:6px;flex-wrap:wrap;padding:0 14px 12px;font:12px/1 var(--font);color:var(--fg2)}
.legb span{display:inline-flex;gap:5px;align-items:baseline;background:var(--bg);border:1px solid var(--line);border-radius:999px;padding:4px 9px}
.legb .math{font-size:13.5px;color:var(--fg)}
.gv{background:var(--bg);padding:6px 8px 4px}
.hint{font:var(--small);color:var(--fg3)}
/* chat */
.ctxp{display:inline-flex;align-items:center;gap:6px;height:24px;padding:0 10px;border-radius:999px;background:var(--raised);border:1px solid var(--line);font:500 11.5px/1 var(--font);color:var(--fg2);align-self:flex-start;margin:12px 12px 0}
.chat-b{flex:1;overflow:auto;padding:12px;display:flex;flex-direction:column;gap:12px}
.msg-u{align-self:flex-end;max-width:88%;background:var(--accent-soft);border-radius:16px 16px 4px 16px;padding:9px 12px;font:13.5px/19px var(--font)}
.msg-a{display:flex;flex-direction:column;gap:8px;font:13.5px/19px var(--font);color:var(--fg)}
.msg-a .who{display:flex;align-items:center;gap:7px;font:600 12px/1 var(--font);color:var(--fg2)}
.msg-a .who .owl{width:20px;height:20px;border-radius:7px}.msg-a .who .owl .i{width:12px;height:12px}
.prop{border:1px solid var(--line2);border-left:3px solid var(--gold);border-radius:var(--r-md);background:var(--raised);padding:10px 12px;display:flex;flex-direction:column;gap:8px}
.prop .ph2{display:flex;align-items:center;gap:6px;font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--gold)}
.prop .ph2 .i{width:13px;height:13px}
.prop p{font:13px/18px var(--font);color:var(--fg);margin:0}
.comp{flex:none;margin:0 12px 12px;border:1px solid var(--line2);border-radius:var(--r-md);background:var(--raised);min-height:48px;display:flex;align-items:center;gap:8px;padding:6px 8px 6px 12px;color:var(--fg3);font:var(--small)}
.comp span{flex:1}.comp .go{width:30px;height:30px;border-radius:50%;background:var(--accent);color:var(--onacc);display:grid;place-items:center}.comp .go .i{width:16px;height:16px}
/* grafo locale */
.gl{height:292px;flex:none;background:var(--bg);border-bottom:1px solid var(--line);position:relative}
.gl svg{display:block;width:100%;height:100%}
.gl .expand{position:absolute;right:10px;bottom:10px}
.glist{padding:10px 12px;overflow:auto;flex:1}
.glist .lc{padding:7px 10px;margin-bottom:5px}
.glist .lc .l1 .tt{font-weight:500}
.dep{display:flex;align-items:center;gap:8px;padding:8px 12px;border-bottom:1px solid var(--line);font:12px/1 var(--font);color:var(--fg3);flex:none}
.dep .seg button{padding:3px 9px}
"""


def tree():
    r = []
    r.append(section("--s1", "Fisica 1", 118))
    r.append(row(1, "folder", "Cinematica", '<span class="ct">24</span>', folder=True))
    r.append(row(2, "nota", "Moto rettilineo", ring(91)))
    r.append(row(2, "nota", "Moto parabolico", ring(78), "sel", 'data-sel'))
    r.append(row(2, "grafico", "Traiettoria del proiettile"))
    r.append(row(2, "eq", "Equazione della traiettoria", ring(84)))
    r.append(row(2, "formulario", "Formulario Cinematica"))
    r.append(row(2, "esercizio", "Es. 4.2 Tiro del cannone"))
    r.append(row(2, "svolti", "Lancio dal balcone"))
    r.append(row(2, "errori", "Errori miei · Segni nel moto 2D", '<span class="wd" title="da aggiornare"></span>'))
    r.append(row(1, "folder", "Dinamica", '<span class="ct">31</span>', folder=False))
    r.append(row(1, "folder", "Oscillazioni", '<span class="ct">19</span>', folder=True))
    r.append(row(2, "sim", "Pendolo semplice"))
    r.append(row(2, "nota", "Moto armonico", ring(62)))
    r.append(row(2, "schema", "Schema delle oscillazioni"))
    r.append(row(1, "lavagna", "Lavagna · Moto 2D"))
    r.append(section("--s0", "Analisi 1", 112, False))
    r.append(section("--s2", "Geometria", 74, False))
    f = ('<div class="tree-f">'
         f'<div class="tr">{ic("bookmark","i")}<span class="lb">Segnalibri</span><span class="ct">4</span></div>'
         f'<div class="tr">{ic("activity","i")}<span class="lb">Da sistemare</span><span class="rbd2">7</span></div>'
         f'<div class="tr">{ic("trash-2","i")}<span class="lb">Cestino</span><span class="ct">3</span></div></div>')
    head = (f'<div class="tree-h"><div class="tfilter">{ic("search","i")}<span>Filtra 304 oggetti…</span></div>'
            f'<button class="ibtn s" title="Nuovo oggetto" aria-label="Nuovo">{ic("plus","i")}</button>'
            f'<button class="ibtn s" title="Ordina: manuale" aria-label="Ordina">{ic("arrow-down-up","i")}</button></div>')
    return f'<section class="pane p-tree" id="p-tree" aria-label="Albero del vault">{head}<div class="tree">{"".join(r)}</div>{f}</section>'


def wl(kind, text, rel=None):
    em = f"<em>{rel}</em>" if rel else ""
    return f'<span class="wl kd-{kind} rl-{rel or "cita"}">{kic(kind)}{text}{em}</span>'


def embed_head(kind, title, frm, extra="", acts=""):
    return (f'<div class="embed-h">{kic(kind)}<span class="tt">{title}</span><span class="from">{frm}</span>{extra}'
            f'<span class="acts">{acts}<button class="btn xs ghost" title="Apri originale (oggetto atomico)">{ic("arrow-up-right","i")}Apri</button></span></div>')


def note():
    e1 = (f'<div class="embed kd-nota" id="emb-sezione">{embed_head("nota","Scomposizione vettoriale › § Componenti della velocità","Fisica 1 / Cinematica")}'
          '<div class="embed-b sys"><span class="math"><span class="brace"><b>{</b><span>'
          '<span><i>v</i><sub><i>x</i></sub>(<i>t</i>) = <i>v</i><sub>0</sub> cos <i>θ</i></span>'
          '<span><i>v</i><sub><i>y</i></sub>(<i>t</i>) = <i>v</i><sub>0</sub> sin <i>θ</i> − <i>g t</i></span></span></span></span>'
          '<div class="nt">Orizzontalmente <span class="math"><i>a</i><sub><i>x</i></sub> = 0</span>: la componente <span class="math"><i>v</i><sub><i>x</i></sub></span> resta costante. Verticalmente agisce solo la gravità.</div></div></div>')
    e2 = (f'<div class="embed eq kd-eq" id="emb-eq">{embed_head("eq","Equazione della traiettoria","Fisica 1 / Cinematica",'<span class="pill cas">'+ic("shield-check","i")+"Verificata dal CAS</span>")}'
          '<div class="embed-b"><span class="math"><i>y</i>(<i>x</i>) = <i>x</i> tan <i>θ</i> − <span class="frac"><span><i>g</i></span><span>2 <i>v</i><sub>0</sub><sup>2</sup> cos<sup>2</sup> <i>θ</i></span></span> <i>x</i><sup>2</sup></span></div>'
          '<div class="legb"><span><b class="math"><i>x</i></b> gittata [m]</span><span><b class="math"><i>v</i><sub>0</sub></b> velocità iniziale [m/s]</span><span><b class="math"><i>θ</i></b> angolo di alzo [rad]</span></div></div>')
    pars = ('<span class="par"><i>v</i><span>₀ = 20 m/s</span></span><span class="par"><i>θ</i><span> = 45°</span></span>'
            f'<button class="btn xs ghost" title="Ripristina i parametri dell\'oggetto">{ic("rotate-ccw","i")}Reset</button>')
    e3 = (f'<div class="embed kd-grafico" id="emb-grafico">{embed_head("grafico","Traiettoria del proiettile","",pars,f"<button class=\"btn xs ghost\" title=\"Modifica parametri\">{ic(chr(112)+chr(101)+chr(110)+chr(99)+chr(105)+chr(108),chr(105))}</button>")}'
          f'<div class="gv">{P.embed_graph()}</div></div>')
    bar = (f'<div class="obar"><button class="btn s dr-btn" data-drawer="d-tree" aria-label="Apri l\'albero">{ic("menu","i")}Albero · Fisica 1</button>'
           f'<span class="kchip kd-nota">{kic("nota")}Nota</span><span class="path hide-s">Fisica 1 › Cinematica</span><span class="st">Salvato · 3 blocchi incorporati</span><span class="sp"></span>'
           f'<span class="acts"><button class="btn s hide-s">{ic("network","i")}Apri nel grafo</button><button class="btn s hide-s">{ic("layers","i")}Crea carte (4)</button>'
           f'<button class="btn s dr-btn" data-drawer="d-right">{ic("link","i")}12 · Chat</button><button class="ibtn s" aria-label="Altro">{ic("ellipsis","i")}</button></span></div>')
    body = f"""<div class="sheet"><div class="note-wrap">
<h1>Moto parabolico</h1>
<div class="props"><span class="pill t">fisica/cinematica</span><span class="pill t">fisica/vettori</span>
 <span class="pill pr">{ring(78)}{ic("compass","i","color:var(--k-concetto)")}Moto del proiettile · 78%</span>
 <span class="al">Alias: Traiettoria balistica, Lancio obliquo</span><span class="pill dash">{ic("plus","i")}Proprietà</span></div>
<p>Il moto di un proiettile lanciato con velocità iniziale <span class="math"><i>v</i><sub>0</sub></span> e angolo <span class="math"><i>θ</i></span> si scompone lungo i due assi (vedi {wl("nota","Scomposizione vettoriale","richiede")}): orizzontalmente il moto è uniforme, verticalmente è uniformemente accelerato con <span class="math"><i>a</i> = −<i>g</i></span>.</p>
{e1}
<p>Eliminando il tempo <span class="math"><i>t</i></span> fra le due leggi orarie si ottiene una parabola:</p>
{e2}
<p>Per <span class="math"><i>v</i><sub>0</sub></span> = 20 m/s e <span class="math"><i>θ</i></span> = 45° la gittata è circa 40,8 m e la quota massima 10,2 m; a 60° la traiettoria sale di più ma arriva meno lontano.</p>
{e3}
<p>Trascuriamo l'attrito: la {wl("fantasma","Resistenza dell'aria").replace("wl kd-fantasma","wl gh kd-fantasma")} accorcerebbe la gittata (fonte: {wl("fonte","Mazzoldi, cap. 2 p. 41","cita").replace("wl kd-fonte","wl fn kd-fonte")}).</p>
</div></div>"""
    return f'<section class="pane p-doc" id="p-doc" aria-label="Nota Moto parabolico">{bar}{body}</section>'


def lc(kind, title, rel, ctx="", origin="written", extra="", cls=""):
    c = f'<div class="ctx">{ctx}</div>' if ctx else ""
    return f'<div class="lc kd-{kind} {cls}"><div class="l1">{kic(kind)}<span class="tt" title="{title}">{title}</span>{rel_chip(rel,origin)}</div>{c}{extra}</div>'


def tab_coll():
    mk = lambda s: f"<mark>{s}</mark>"
    g1 = (lc("svolti", "Lancio dal balcone", "applica", f"…ho usato la {mk('[[Moto parabolico]]')} per ricavare il tempo di volo dal balcone a 6 m…")
          + lc("nota", "Gittata e angolo ottimo", "caso", f"Caso particolare del {mk('[[Moto parabolico]]')} con quota di lancio nulla: la gittata è massima a 45°.")
          + lc("mappa", "Mappa · Cinematica", "cita", f"nodo centrale: {mk('[[Moto parabolico]]')} collega vettori e leggi orarie")
          + lc("errori", "Errori miei · Segni nel moto 2D", "cita", f"Ho dimenticato il segno di g nella {mk('[[Moto parabolico]]')} (3 volte).", cls=""))
    g2 = (lc("nota", "Scomposizione vettoriale", "richiede") + lc("grafico", "Traiettoria del proiettile", "incorpora", origin="structural")
          + lc("eq", "Equazione della traiettoria", "incorpora", origin="structural")
          + lc("nota", "Moto rettilineo uniformemente accelerato", "deriva")
          + lc("fonte", "Mazzoldi, cap. 2 p. 41", "cita"))
    g3 = (lc("esercizio", "Es. 4.2 — Tiro del cannone", "applica", origin="computed",
             extra='<div class="proof"><b>✓ prova CAS</b> chiave eq. coincidente nel passo 3:<br>y = x·tan(θ) − g·x²/(2·v₀²·cos²(θ))</div>', cls="cmpc")
          + lc("concetto", "Cinematica bidimensionale", "deriva", origin="computed",
               extra='<div class="proof"><b>✓ calcolato</b> concetto della nota (Provenance)</div>', cls="cmpc"))
    g4 = (f'<div class="lc ghost kd-fantasma"><div class="l1">{kic("fantasma")}<span class="tt">[[Resistenza dell\'aria]]</span>'
          f'<button class="btn xs acc">{ic("plus","i")}Crea nota</button></div><div class="ctx">citata nel paragrafo 4, la nota non esiste ancora</div></div>')
    return (f'<details class="grp" open><summary>{ic("chevron-down","i")}In entrata · backlink<b>4</b></summary>{g1}</details>'
            f'<details class="grp" open><summary>{ic("chevron-down","i")}In uscita<b>5</b></summary>{g2}</details>'
            f'<details class="grp cmp" open><summary>{ic("chevron-down","i")}✨ Calcolati dal motore<b>2</b></summary>{g3}</details>'
            f'<details class="grp" open><summary>{ic("chevron-down","i")}Non risolti · fantasma<b>1</b></summary>{g4}</details>')


def tab_chat():
    return f"""<div class="ctxp">{ic("sparkles","i")}Contesto: Moto parabolico + 3 oggetti incorporati</div>
<div class="chat-b">
<div class="msg-u">Mi spieghi perché la gittata massima è a 45° e non più in alto?</div>
<div class="msg-a"><div class="who"><span class="owl">{ic("sparkles","i")}</span>Athena</div>
<span>A parità di <span class="math"><i>v</i><sub>0</sub></span> la gittata dipende da sin 2<i class="math">θ</i>, massimo per <span class="math"><i>θ</i></span> = 45°. Nella tua nota manca un riquadro che lo mostri: ti propongo questo.</span>
<div class="prop"><div class="ph2">{ic("sparkles","i")}Proposta · callout</div><p><b>Parabola di sicurezza.</b> L'inviluppo di tutte le traiettorie con la stessa <span class="math"><i>v</i><sub>0</sub></span> è <span class="math"><i>y</i> = <span class="frac"><span><i>v</i><sub>0</sub><sup>2</sup></span><span>2<i>g</i></span></span> − <span class="frac"><span><i>g x</i><sup>2</sup></span><span>2<i>v</i><sub>0</sub><sup>2</sup></span></span></span>: nessun bersaglio fuori da essa è raggiungibile.</p>
<button class="btn s acc" style="align-self:flex-start">{ic("plus","i")}Inserisci nella nota al cursore</button></div></div></div>
<div class="comp"><span>Scrivi con me in «Moto parabolico»…</span><button class="go" aria-label="Invia">{ic("arrow-up","i")}</button></div>"""


def mini_graph():
    cx, cy = 158, 140
    items = [("nota", "Scomposizione", "richiede", "out", "written"), ("grafico", "Traiettoria", "incorpora", "out", "structural"),
             ("eq", "Eq. traiettoria", "incorpora", "out", "structural"), ("fonte", "Mazzoldi p.41", "cita", "out", "written"),
             ("nota", "MRUA", "deriva", "out", "written"), ("svolti", "Lancio balcone", "applica", "in", "written"),
             ("nota", "Gittata 45°", "caso", "in", "written"), ("mappa", "Mappa Cinem.", "cita", "in", "written"),
             ("esercizio", "Es. 4.2", "applica", "in", "computed"), ("fantasma", "Resist. aria", "cita", "out", "written")]
    o = [f'<svg viewBox="0 0 316 292" preserveAspectRatio="xMidYMid meet">']
    for rx, ry in ((40, 56), (72, 100)):
        o.append(f'<ellipse cx="{cx}" cy="{cy}" rx="{rx}" ry="{ry}" fill="none" stroke="var(--line)" stroke-width="1"/>')
    n = len(items)
    pos = []
    for i, it in enumerate(items):
        a = -math.pi / 2 + 2 * math.pi * i / n + .12
        pos.append((cx + 72 * math.cos(a), cy + 100 * math.sin(a)))
    for (k, lab, rel, d, orgn), (x, y) in zip(items, pos):
        o.append(edge(cx, cy, x, y, rel, orgn, 8, 12) if d == "out" else edge(x, y, cx, cy, rel, orgn, 12, 8))
    for (k, lab, rel, d, orgn), (x, y) in zip(items, pos):
        o.append(node(k, round(x, 1), round(y, 1), 7.5))
        anchor = "end" if x < cx - 6 else ("start" if x > cx + 6 else "middle")
        dx = -12 if anchor == "end" else (12 if anchor == "start" else 0)
        dy = 4 if anchor != "middle" else (-12 if y < cy else 20)
        o.append(f'<text x="{x+dx:.1f}" y="{y+dy:.1f}" text-anchor="{anchor}" font-family="Geist,sans-serif" font-size="10.5" fill="var(--fg2)" stroke="var(--bg)" stroke-width="3.5" paint-order="stroke">{lab}</text>')
    o.append(f'<circle cx="{cx}" cy="{cy}" r="17" fill="var(--k-nota)" opacity=".2"/><circle cx="{cx}" cy="{cy}" r="13" fill="none" stroke="var(--accent)" stroke-width="2"/>')
    o.append(node("nota", cx, cy, 10))
    o.append(f'<text x="{cx}" y="{cy+31}" text-anchor="middle" font-family="Geist,sans-serif" font-weight="600" font-size="11" fill="var(--fg)" stroke="var(--bg)" stroke-width="3.5" paint-order="stroke">Moto parabolico</text>')
    o.append("</svg>")
    lst = "".join([lc(k, lab, rel, origin=orgn) for k, lab, rel, d, orgn in items[:4]])
    return (f'<div class="dep"><span>Profondità</span><div class="seg"><button aria-pressed="true">1</button><button aria-pressed="false">2</button><button aria-pressed="false">3</button></div><span style="margin-left:auto">10 vicini</span></div>'
            f'<div class="gl">{"".join(o)}<button class="btn s expand" title="Apre il grafo locale a tutto pannello (Tavola 3)">{ic("maximize-2","i")}Espandi a tutto pannello</button></div>'
            f'<div class="glist"><div class="hint" style="margin-bottom:6px">VICINI PIÙ FORTI</div>{lst}</div>')


def right():
    seg = ('<div class="seg" role="tablist">'
           f'<button role="tab" data-t="chat" aria-pressed="false">Chat</button>'
           f'<button role="tab" data-t="collegamenti" aria-pressed="true">Collegamenti<b>12</b></button>'
           f'<button role="tab" data-t="grafo-mini" aria-pressed="false">Grafo locale</button></div>')
    return (f'<section class="pane p-right" id="p-right" aria-label="Pannello destro"><div class="rtabs">{seg}</div>'
            f'<div class="rtab" id="t-chat" style="padding:0" data-fl>{tab_chat()}</div>'
            f'<div class="rtab on" id="t-collegamenti">{tab_coll()}</div>'
            f'<div class="rtab fl" id="t-grafo-mini">{mini_graph()}</div></section>')


JS = r"""
const tabs=['chat','collegamenti','grafo-mini'];
function tab(t){tabs.forEach(x=>{const e=$('#t-'+x);e.classList.toggle('on',x===t);if(x==='chat')e.style.display=x===t?'flex':'none';
 else e.style.display=''});$$('.rtabs .seg button').forEach(b=>b.setAttribute('aria-pressed',b.dataset.t===t))}
$$('.rtabs .seg button').forEach(b=>b.onclick=()=>tab(b.dataset.t));
$('#t-chat').style.cssText='display:none;flex-direction:column;padding:0;flex:1;min-height:0';
tabs.forEach(t=>{if(h.includes('#'+t)||h.includes(','+t))tab(t)});
if(h.includes('cassetto-destro')&&!tabs.some(t=>h.includes(t)))tab('collegamenti');
"""


def build():
    main = tree() + note() + right()
    html = page("Athena · Quaderno · Moto parabolico", "qa_quaderno.py", CSS,
                ["Quaderno", "Fisica 1", "Cinematica", "Moto parabolico"], main, JS)
    write("quaderno.html", html)


if __name__ == "__main__":
    build()
