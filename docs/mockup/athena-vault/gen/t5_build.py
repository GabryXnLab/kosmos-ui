"""Tavola 5: formulario-viste.html (Formulario «Cinematica» come tabella tipizzata + oggetto Vista a schede e bacheca)."""
import math, pathlib
from vault_common import *
from t5_data import *

OUT = pathlib.Path(__file__).resolve().parent.parent / "formulario-viste.html"
NUM = lambda x, d=1: f"{x:.{d}f}".replace(".", ",")

# ------------------------------------------------------------------ miniature vive (SVG calcolati)
def svg_parabola(w=300, h=110, big=False):
    s = (w - 44) / 44.0
    ox, oy = 26, h - 20
    pts = []
    n = 48
    for i in range(n + 1):
        x = RANGE * i / n
        y = x * math.tan(TH) - G * x * x / (2 * V0 ** 2 * math.cos(TH) ** 2)
        pts.append(f"{ox + x * s:.1f},{oy - y * s:.1f}")
    vx, vy = ox + RANGE / 2 * s, oy - HMAX * s
    ticks = "".join(f'<path d="M{ox + t * s:.1f} {oy}v3" /><text x="{ox + t * s:.1f}" y="{oy + 13}" text-anchor="middle">{t}</text>' for t in (10, 20, 30, 40))
    return (f'<svg viewBox="0 0 {w} {h}" class="mini-svg" role="img" aria-label="Traiettoria: gittata 40,8 m, quota massima 10,2 m">'
            f'<g class="ax"><path d="M{ox} 8V{oy}H{w - 10}"/>{ticks}</g>'
            f'<polyline points="{" ".join(pts)}" fill="none" stroke="var(--k-grafico)" stroke-width="2.2" stroke-linejoin="round"/>'
            f'<path d="M{vx:.1f} {vy:.1f}V{oy}" stroke="var(--fg3)" stroke-dasharray="3 3" fill="none"/>'
            f'<circle cx="{vx:.1f}" cy="{vy:.1f}" r="4" fill="var(--k-grafico)" stroke="var(--bg)" stroke-width="1.5"/>'
            f'<text x="{vx + 8:.1f}" y="{vy - 5:.1f}" class="lab">H ({NUM(RANGE / 2)} ; {NUM(HMAX)} m)</text></svg>')

def svg_pendolo(w=300, h=110):
    px, py = w / 2, 10
    L = 78
    a0 = math.radians(24)
    bx, by = px + L * math.sin(a0), py + L * math.cos(a0)
    ax_, ay_ = px - L * math.sin(a0), py + L * math.cos(a0)
    return (f'<svg viewBox="0 0 {w} {h}" class="mini-svg" role="img" aria-label="Pendolo semplice L = 1,2 m, periodo 2,198 s">'
            f'<path d="M{px - 34} {py}H{px + 34}" stroke="var(--fg2)" stroke-width="2.4" stroke-linecap="round"/>'
            f'<path d="M{ax_:.1f} {ay_:.1f}A{L} {L} 0 0 0 {bx:.1f} {by:.1f}" fill="none" stroke="var(--fg3)" stroke-dasharray="3 4"/>'
            f'<path d="M{px} {py}L{px} {py + L}" stroke="var(--fg3)" stroke-dasharray="2 3" fill="none"/>'
            f'<path d="M{px} {py}L{bx:.1f} {by:.1f}" stroke="var(--fg2)" stroke-width="1.6" fill="none"/>'
            f'<circle cx="{ax_:.1f}" cy="{ay_:.1f}" r="7" fill="none" stroke="var(--k-sim)" stroke-dasharray="2 2" opacity=".6"/>'
            f'<circle cx="{bx:.1f}" cy="{by:.1f}" r="9" fill="var(--k-sim)" stroke="var(--bg)" stroke-width="1.5"/>'
            f'<text x="{px + 12}" y="{py + 40}" class="lab">L = 1,2 m</text><text x="{w - 14}" y="{h - 12}" text-anchor="end" class="lab">T = {NUM(TPEND, 3)} s</text>'
            f'<text x="{px + 4}" y="{py + 26}" class="lab2">θ₀ = 24°</text></svg>')

def svg_inclinato(w=300, h=110):
    return (f'<svg viewBox="0 0 {w} {h}" class="mini-svg" role="img" aria-label="Blocco su piano inclinato con attrito">'
            f'<path d="M60 94H240L60 22Z" fill="color-mix(in srgb,var(--k-esercizio) 10%,transparent)" stroke="var(--fg2)" stroke-width="1.5" stroke-linejoin="round"/>'
            f'<path d="M85 94a25 25 0 0 0-7-17" stroke="var(--fg3)" fill="none"/><text x="96" y="90" class="lab2">α</text>'
            f'<g transform="translate(148 49) rotate(-26.6)"><rect x="-17" y="-24" width="34" height="24" rx="3" fill="var(--k-esercizio)" stroke="var(--bg)" stroke-width="1.5"/></g>'
            f'<g stroke-width="2" fill="none" stroke-linecap="round"><path d="M148 37v34" stroke="var(--err)"/><path d="M148 71l-3.5-6M148 71l3.5-6" stroke="var(--err)"/>'
            f'<path d="M148 37l-15-8" stroke="var(--warn)"/><path d="M148 37l12-6" stroke="var(--ok)"/></g>'
            f'<text x="153" y="76" class="lab2">mg</text><text x="116" y="27" class="lab2">f</text><text x="164" y="30" class="lab2">N</text></svg>')

def thumb(kind):
    if kind == "par": return svg_parabola()
    if kind == "pend": return svg_pendolo()
    if kind == "inc": return svg_inclinato()
    if kind == "eq": return '<div class="th-eq">' + M("y = x tanθ - F(g x^2;2 v_0^2 cos^2θ)") + '<span class="chip ok">✓ CAS</span></div>'
    if kind == "errori":
        return ('<div class="th-err"><div class="ln bad">' + M("a_y = +g") + '<span>non vale con l\'asse verso l\'alto</span></div>'
                '<div class="ln good">' + M("a_y = -g") + '<span>correzione dopo l\'errore del 12 nov</span></div></div>')
    if kind == "nota":
        return ('<div class="th-nota"><p>Il moto si scompone in un moto uniforme lungo <i>x</i> e uno uniformemente accelerato lungo <i>y</i>: '
                + M("x = v_0 cosθ t") + ' · ' + M("y = v_0 sinθ t - F(1;2) g t^2") + '</p><div class="embs">'
                + kchip("grafico", "Traiettoria") + kchip("eq", "Equazione") + kchip("nota", "Componenti v") + '</div></div>')
    return ""

THUMB_CSS = """
.mini-svg{width:100%;height:100%;display:block}.mini-svg .ax path{stroke:var(--fg2);stroke-width:1.2;fill:none}.mini-svg .ax text{fill:var(--fg2);font:500 9.5px var(--font)}
.mini-svg .lab{fill:var(--fg);font:500 10.5px var(--mono)}.mini-svg .lab2{fill:var(--fg2);font:500 10px var(--mono)}
.th-eq{height:100%;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:8px;font-size:17px;color:var(--fg)}
.th-err{height:100%;display:flex;flex-direction:column;justify-content:center;gap:8px;padding:0 16px}
.th-err .ln{display:flex;align-items:baseline;gap:12px;font-size:16px;color:var(--fg)}.th-err .ln span{font:var(--small);color:var(--fg3);font-size:11.5px}
.th-err .bad .math{text-decoration:line-through;text-decoration-color:var(--err);color:var(--fg2)}.th-err .good .math{color:var(--ok)}
.th-nota{padding:10px 14px;display:flex;flex-direction:column;gap:8px;height:100%;justify-content:center}.th-nota p{margin:0;font:400 12.5px/1.5 var(--font);color:var(--fg2);display:-webkit-box;-webkit-line-clamp:3;-webkit-box-orient:vertical;overflow:hidden}
.th-nota .embs{display:flex;gap:6px;flex-wrap:wrap}
"""

# ------------------------------------------------------------------ anelli e righe
def ring(p, size=28, r=11, sw=3.2):
    col = "var(--err)" if p < 50 else "var(--gold)" if p < 80 else "var(--ok)"
    c = 2 * math.pi * r
    return (f'<span class="pr" style="width:{size}px;height:{size}px" title="Padronanza {p}%"><svg viewBox="0 0 {size} {size}"><circle cx="{size/2}" cy="{size/2}" r="{r}" fill="none" stroke="var(--raised)" stroke-width="{sw}"/>'
            f'<circle cx="{size/2}" cy="{size/2}" r="{r}" fill="none" stroke="{col}" stroke-width="{sw}" stroke-linecap="round" stroke-dasharray="{c*p/100:.1f} {c:.1f}" transform="rotate(-90 {size/2} {size/2})"/></svg>'
            f'<b>{p}</b></span>')

def varpills(vs):
    return "".join(f'<span class="vp"><span class="vsy">{", ".join(m(s) for s in syms.split(", "))}</span><em>{u}</em></span>' for syms, u in vs)

def row(i, f, open_, extra_cls="", popover=False, force=""):
    name, fx, vs, val, (nn, ne, mast), eqobj, inv = f
    chev = "chevron-down" if open_ else "chevron-right"
    badge = f'<span class="inv-n">{len(inv)} inv.</span>'
    link = '<a class="lnk" href="#" title="Apri come oggetto Equazione">' + ic("arrow-up-right", "i xs") + "</a>" if eqobj else ""
    pop = ""
    if popover:
        pop = ('<div class="pop" role="dialog" aria-label="Dove è usata la legge oraria"><div class="pop-h">' + kind_icon("nota") + '<b>3 note</b></div>'
               '<a>Moto parabolico</a><a>Caduta dei gravi</a><a>Gittata del proiettile</a>'
               '<div class="pop-h">' + kind_icon("esercizio") + '<b>5 esercizi</b></div><a>Es. 4.2 Tiro del cannone</a><a>Es. 3.7 Lancio dal tetto</a><a class="mut">+ 3 altri…</a>'
               '<div class="pop-f"><span>Padronanza della formula</span><b>' + str(mast) + '%</b></div></div>')
    h = (f'<div class="frow {extra_cls}{" open" if open_ else ""}" data-i="{i}"><div class="c-n"><button class="ibtn chv" aria-label="Forme inverse" aria-expanded="{str(open_).lower()}">{ic(chev, "i xs")}</button><span class="no">{i}</span>{badge}</div>'
         f'<div class="c-name"><div class="nm"><b>{name}</b>{link}<span class="acts"><button class="mb">{ic("copy", "i xs")}Incorpora</button><button class="ibtn sq" title="Carta «Isola variabile»">{ic("layers", "i xs")}</button></span></div>'
         f'<div class="fx">{M(fx)}<span class="cas">{ic("check", "i xs")}CAS</span></div></div>'
         f'<div class="c-vars">{varpills(vs)}</div><div class="c-val">{val}</div>'
         f'<div class="c-use"><span class="up" style="--c:var(--k-nota)">{ic("file-text", "i xs")}{nn}<em>note</em></span><span class="up" style="--c:var(--k-esercizio)">{ic("square-check", "i xs")}{ne}<em>esercizi</em></span>{ring(mast)}{pop}</div></div>')
    kids = ""
    if True:
        for var, expr, cond in inv:
            kids += (f'<div class="inv"><div class="c-n"><span class="elb"></span></div><div class="c-name"><div class="fx">{M(var + " =")} {M(expr)}</div></div>'
                     f'<div class="c-vars"><span class="mut">isola {m(var)}</span></div><div class="c-val">{cond or "<span class=mut>nessuna condizione</span>"}</div>'
                     f'<div class="c-use"><button class="mb">{ic("copy", "i xs")}Incorpora</button><span class="cas gold">{ic("sparkles", "i xs")}CAS</span></div></div>')
    return h + f'<div class="invs">{kids}</div>'

def stati_righe():
    f = FORMULE[3]
    base = row(1, f, False)
    items = [
     ("Riposo", base),
     ("Passaggio del mouse", row(1, f, False, "hov")),
     ("Focus da tastiera", row(1, f, False, "foc")),
     ("Attivo, espansa", row(1, f, True, "sel")),
     ("Disabilitato (forma non calcolabile)", row(1, FORMULE[8][:5] + (False, []), True, "sel").replace('<div class="invs"></div>',
        '<div class="invs"><div class="inv dis"><div class="c-n"><span class="elb"></span></div><div class="c-name"><div class="fx">' + M("θ =") + ' <span class="mut">Nessuna forma chiusa elementare per θ</span></div></div>'
        '<div class="c-vars"><span class="mut">isola ' + m("θ") + '</span></div><div class="c-val"><span class="mut">il CAS non propone approssimazioni</span></div><div class="c-use"></div></div></div>').replace('<span class="inv-n">0 inv.</span>', '<span class="inv-n">1 inv.</span>')),
     ("Caricamento", row(1, f, False, "ld").replace('<span class="inv-n">4 inv.</span>', '<span class="spin-pill"><span class="spin"></span>Calcolo forme inverse CAS…</span>')),
     ("Errore di parse", '<div class="frow err" data-i="1"><div class="c-n"><span class="no">13</span></div><div class="c-name"><div class="nm"><b>Formula in modifica</b></div>'
        '<div class="fx"><span class="math">x = x<sub>0</sub> + v<sub>0</sub> t + <span class="tokerr">½ a t^</span></span><button class="mb gold">' + ic("sparkles", "i xs") + 'Correggi</button></div></div>'
        '<div class="c-vars"><span class="mut">variabili non determinabili</span></div><div class="c-val"><span class="bad">Esponente mancante dopo «^» (colonna 22)</span></div><div class="c-use"></div></div>'),
    ]
    return "".join(f'<div class="st-item"><div class="st-l">{n}</div>{h}</div>' for n, h in items)

# ------------------------------------------------------------------ Vista
def card_scheda(k):
    kind, title, tag, p, rip, rs, blk, th = OGGETTI[k]
    rip_cls = {"warn": "warn", "now": "now", "ok": ""}[rs]
    blkhtml = f'<span class="blk">{ic("triangle-alert", "i xs")}{blk}</span>' if blk else ""
    return (f'<article class="ocard"><div class="thumb">{thumb(th)}</div><div class="obd">'
            f'<div class="orow">{kchip(kind)}<span class="tag">{tag}</span></div><h3>{title}</h3>'
            f'<div class="of">{ring(p, 30, 12)}<span class="pm">padronanza<b>{p}%</b></span><span class="rip {rip_cls}">{ic("clock", "i xs")}{rip}</span>{blkhtml}</div></div></article>')

def card_bacheca(c):
    kind, title, tag, p, rip, rs, blk = c
    rip_cls = {"warn": "warn", "now": "now", "ok": ""}[rs]
    return (f'<article class="kcard" style="--c:var(--k-{kind})"><div class="kh">{kind_icon(kind)}<span class="kk">{KINDS[kind][0]}</span></div><h3>{title}</h3>'
            f'<div class="of">{ring(p, 28, 11)}<span class="rip {rip_cls}">{ic("clock", "i xs")}{rip}</span><span class="tag">{tag}</span></div>'
            + (f'<span class="blk">{ic("triangle-alert", "i xs")}{blk}</span>' if blk else "") + '</article>')

QUERY = ('<div class="qbar"><span class="qc">Materia: Fisica 1' + ic("x", "i xs") + '</span><span class="qc">Cartella: Cinematica, Oscillazioni' + ic("x", "i xs") + '</span>'
         '<span class="qc">Padronanza: &lt; 85%' + ic("x", "i xs") + '</span><button class="qadd">' + ic("plus", "i xs") + 'Filtro</button><span class="sp"></span>'
         '<span class="qs">Ordina <b>Prossimo ripasso ↑</b>' + ic("chevron-down", "i xs") + '</span><span class="qs">Raggruppa <b>{grp}</b>' + ic("chevron-down", "i xs") + '</span></div>')

def seg(active):
    opts = [("tab", "table", "Tabella"), ("sch", "layout-grid", "Schede"), ("bac", "columns-3", "Bacheca"), ("tem", "git-commit-horizontal", "Linea del tempo")]
    return '<div class="seg vseg">' + "".join(f'<button data-v="{k}" aria-pressed="{str(k == active).lower()}">{ic(i, "i xs")}<span>{t}</span></button>' for k, i, t in opts) + "</div>"

def vista_head(active, n=16):
    return (f'<div class="dochead"><div class="dh-l">{kchip("vista")}<h1>Ripasso Fisica 1 — esame</h1>'
            f'<p>Query salvata · {n} oggetti · aggiornata 2 minuti fa</p></div><div class="dh-r">{seg(active)}</div></div>')

def view_schede():
    cards = "".join(card_scheda(k) for k in SCHEDE)
    return (vista_head("sch") + QUERY.replace("{grp}", "Fascia di padronanza") +
            f'<div class="cgrid">{cards}</div><div class="more-row"><button class="btn sm">Mostra altri 10 oggetti</button><span class="note">6 di 16 · ordinati per prossimo ripasso</span></div>')

def view_bacheca():
    cols = ""
    for t, rng, col, n, items, more in BACHECA:
        cards = "".join(card_bacheca(c) for c in items)
        mo = f'<button class="kmore">{ic("plus", "i xs")}Altri {more}</button>' if more else ""
        cols += (f'<section class="kcol" style="--c:{col}"><header><span class="kd"></span><b>{t}</b><span class="rg">{rng}</span><span class="kn">{n}</span></header>'
                 f'<div class="kbody">{cards}{mo}</div></section>')
    return vista_head("bac") + QUERY.replace("{grp}", "Fascia di padronanza") + f'<div class="kanban">{cols}</div>'

def view_vuota():
    return (vista_head("sch", 0) + QUERY.replace("{grp}", "Fascia di padronanza").replace("&lt; 85%", "&lt; 20%") +
            '<div class="empty"><svg viewBox="0 0 160 96" width="160" height="96" aria-hidden="true"><rect x="8" y="14" width="144" height="68" rx="14" fill="none" stroke="var(--line2)" stroke-dasharray="5 5"/>'
            '<path d="M32 66h20l10-24 14 34 12-26 8 16h32" fill="none" stroke="var(--fg3)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><circle cx="128" cy="30" r="9" fill="none" stroke="var(--ok)" stroke-width="2"/><path d="m124 30 3 3 5-6" fill="none" stroke="var(--ok)" stroke-width="2" stroke-linecap="round"/></svg>'
            '<h3>Nessun oggetto con padronanza sotto il 20%</h3><p>La query non trova oggetti di Fisica 1: nessuna formula o nota è davvero fragile. Allarga la soglia o rimuovi un filtro.</p>'
            '<div class="ea"><button class="btn sm">Azzera filtri</button><button class="btn sm ghost">Modifica soglia</button></div></div>')

def view_formulario():
    rows = "".join(row(i + 1, f, i in (0, 2), popover=False) for i, f in enumerate(FORMULE))
    head = ('<div class="dochead"><div class="dh-l">' + kchip("formulario") + f'<h1>Cinematica</h1><p>Fisica 1 · {len(FORMULE)} formule · {N_INV} forme inverse generate dal CAS · padronanza media 85%</p></div>'
            '<div class="dh-r"><button class="btn sm">' + ic("plus", "i xs") + 'Aggiungi formula</button><button class="btn sm" id="expall">' + ic("chevrons-up-down", "i xs") + f'Espandi forme inverse ({N_INV})</button>'
            '<button class="btn sm">' + ic("scroll-text", "i xs") + 'Condensa per l\'esame</button></div></div>')
    search = ('<div class="fsearch"><div class="sf">' + ic("sigma") + '<span class="ph0">Cerca per nome, simbolo o formula equivalente (es. v0^2 + 2*a*dx)…</span>'
              '<span class="q">v^2 - v0^2 = 2*a*dx</span><kbd>Ctrl F</kbd></div>'
              '<div class="eqchip">' + ic("sparkles", "i xs") + '<b>Match per equivalenza CAS</b>' + M("v^2 - v_0^2 = 2a Δx") + '<span>≡</span>' + M("v^2 = v_0^2 + 2a(x - x_0)") + '</div>'
              '<span class="hidden-n">11 formule nascoste</span></div>')
    cols = '<div class="thead"><div>#</div><div>Nome e formula</div><div>Variabili e unità SI</div><div>Validità</div><div>Usata in e studio</div></div>'
    return head + search + f'<div class="ftable">{cols}{rows}</div>' + '<div class="note foot">Passa il mouse su un simbolo per evidenziarlo in tutta la tabella · le forme inverse sono calcolate dal CAS e verificate numericamente.</div>'

CSS = THUMB_CSS + """
.maintabs{display:flex;gap:6px;margin-bottom:10px;flex:none}
.mtab{display:inline-flex;align-items:center;gap:8px;height:34px;padding:0 14px 0 10px;border-radius:999px;background:transparent;color:var(--fg2);font:500 13px/1 var(--font);border:1px solid var(--line)}
.mtab:hover{background:var(--hover);color:var(--fg)}.mtab[aria-selected=true]{background:var(--float);color:var(--fg);border-color:var(--line2);box-shadow:inset 0 1px 0 var(--hl)}
.vcol{display:flex;flex-direction:column;flex:1;min-width:0;min-height:0}
.pane{flex:1;min-height:0;background:var(--card-bg);border:1px solid var(--line);border-radius:var(--r-xl);box-shadow:inset 0 1px 0 var(--hl),var(--sh-card);overflow:auto;position:relative;container-type:inline-size;container-name:doc}
.view{display:none;flex-direction:column;gap:14px;padding:20px 22px 24px}.view.on{display:flex}
.dochead{display:flex;align-items:flex-start;justify-content:space-between;gap:16px;flex-wrap:wrap}
.dh-l{display:flex;flex-direction:column;gap:6px;align-items:flex-start;min-width:0}.dh-l h1{font:var(--heading);letter-spacing:var(--heading-ls);margin:0}.dh-l p{color:var(--fg2);font:var(--small)}
.dh-r{display:flex;gap:8px;align-items:center;flex-wrap:wrap}
.btn.sm{height:32px;padding:0 12px;font-size:12.5px;gap:6px}.btn.sm .i{width:14px;height:14px}
.i.xs{width:13px;height:13px;flex:none}
.fsearch{display:flex;flex-direction:column;gap:8px}
.sf{display:flex;align-items:center;gap:10px;height:44px;padding:0 10px 0 14px;border-radius:var(--r-md);background:var(--raised);border:1px solid var(--line2);color:var(--fg3);font:var(--small)}
.sf .i{color:var(--k-formulario);width:17px;height:17px}.sf .ph0{display:none}.sf .q{flex:1;font:500 13px var(--mono);color:var(--fg)}
.eqchip{display:none;align-items:center;gap:10px;flex-wrap:wrap;padding:8px 12px;border-radius:var(--r-sm);background:color-mix(in srgb,var(--gold) var(--soft),transparent);color:var(--gold);box-shadow:inset 0 0 0 1px color-mix(in srgb,var(--gold) 30%,transparent);font:var(--small)}
.eqchip b{font-weight:600}.eqchip .math{color:var(--fg);font-size:14px}.eqchip span:not(.math){color:var(--gold)}
.hidden-n{display:none;color:var(--fg3);font:var(--small)}
#v-formulario:not(.cerca) .q{display:none}#v-formulario:not(.cerca) .ph0{display:block;flex:1}
#v-formulario.cerca .eqchip{display:flex}#v-formulario.cerca .hidden-n{display:block}
#v-formulario.cerca .frow:not([data-i="2"]),#v-formulario.cerca .frow:not([data-i="2"])+.invs{display:none}
.frow:not(.open)+.invs{display:none}
.ftable{border:1px solid var(--line);border-radius:var(--r-lg);overflow:hidden;background:var(--surface)}
.thead,.frow,.inv{display:grid;grid-template-columns:62px minmax(260px,1.55fr) minmax(190px,1fr) minmax(150px,.8fr) 214px;align-items:center}
.thead{height:34px;background:var(--raised);border-bottom:1px solid var(--line2);font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3)}
.thead>div,.frow>div,.inv>div{padding:0 10px}.thead>div:first-child{padding-left:14px}
.frow{min-height:64px;padding:8px 0;border-bottom:1px solid var(--line);background:var(--surface);position:relative}
.frow.open{background:var(--surface)}.frow.open::before{content:"";position:absolute;left:0;top:0;bottom:0;width:3px;background:var(--k-formulario)}
.frow:hover,.frow.hov{background:var(--hover)}
.frow.foc{outline:2px solid var(--accent);outline-offset:-2px;border-radius:var(--r-xs)}
.frow.sel::before{content:"";position:absolute;left:0;top:0;bottom:0;width:3px;background:var(--k-formulario)}
.c-n{display:flex;flex-direction:column;align-items:flex-start;gap:3px;padding-left:8px!important}
.c-n>div{display:flex}.chv{width:22px;height:22px;display:inline-grid}.chv .i{color:var(--fg2)}.no{font:500 12px/1 var(--mono);color:var(--fg3);font-variant-numeric:tabular-nums;margin-left:4px}
.c-n{display:grid!important;grid-template-columns:22px auto;column-gap:2px;row-gap:3px;align-items:center}.c-n .chv{grid-row:1}.c-n .inv-n{grid-column:1 / 3}
.inv-n{font:600 10.5px/1 var(--font);color:var(--fg3);padding-left:4px;white-space:nowrap}
.nm{display:flex;align-items:center;gap:8px;min-height:20px}.nm b{font:600 13px/1.3 var(--font);color:var(--fg)}
.lnk{display:inline-grid;place-items:center;width:20px;height:20px;border-radius:6px;color:var(--k-eq);background:var(--k-eq-soft)}
.fx{display:flex;align-items:center;gap:10px;font-size:16.5px;color:var(--fg);margin-top:3px;flex-wrap:wrap}
.cas{display:inline-flex;align-items:center;gap:4px;height:20px;padding:0 8px;border-radius:999px;font:600 10.5px/1 var(--font);color:var(--ok);background:color-mix(in srgb,var(--ok) var(--soft),transparent)}
.cas.gold{color:var(--gold);background:color-mix(in srgb,var(--gold) var(--soft),transparent)}
.acts{display:none;margin-left:auto;gap:4px;align-items:center}.frow:hover .acts,.frow.hov .acts{display:inline-flex}
.mb{display:inline-flex;align-items:center;gap:5px;height:24px;padding:0 9px;border-radius:999px;background:var(--raised);border:1px solid var(--line2);font:600 11px/1 var(--font);color:var(--fg2)}
.mb:hover{background:var(--press);color:var(--fg)}.mb.gold{color:var(--gold);border-color:color-mix(in srgb,var(--gold) 40%,transparent)}
.ibtn.sq{width:24px;height:24px;border:1px solid var(--line2);background:var(--raised);border-radius:999px}
.c-vars{display:flex;flex-wrap:wrap;gap:4px}.vp{display:inline-flex;align-items:center;gap:5px;height:22px;padding:0 8px;border-radius:7px;background:var(--raised);border:1px solid var(--line);font-size:12.5px;color:var(--fg)}
.vp em{font:500 10.5px var(--mono);color:var(--fg3);font-style:normal}.vsy .vs{padding:0 1px}
.c-val{font:12.5px/1.35 var(--font);color:var(--fg2)}.mut{color:var(--fg3)}
.c-use{display:flex;align-items:center;gap:6px;position:relative;flex-wrap:wrap}
.up{display:inline-flex;align-items:center;gap:4px;height:22px;padding:0 8px;border-radius:999px;color:var(--c);background:color-mix(in srgb,var(--c) var(--soft),transparent);font:600 11.5px/1 var(--font);font-variant-numeric:tabular-nums;cursor:pointer}
.up .i{color:var(--c)}.up em{font:500 11px var(--font);font-style:normal;color:var(--fg2)}
.pr{position:relative;display:inline-grid;place-items:center;flex:none}.pr svg{width:100%;height:100%}.pr b{position:absolute;font:600 9.5px/1 var(--font);font-variant-numeric:tabular-nums;color:var(--fg)}
.inv{min-height:46px;background:var(--raised);border-left:3px solid var(--gold);border-bottom:1px solid var(--line);padding:4px 0;grid-template-columns:62px minmax(260px,1.55fr) minmax(190px,1fr) minmax(150px,.8fr) 214px}
.inv .c-n{padding-left:30px!important;display:block!important}.elb{display:block;width:12px;height:16px;border-left:1.5px solid var(--fg3);border-bottom:1.5px solid var(--fg3);border-bottom-left-radius:6px;margin-top:-10px}
.inv .fx{margin:0;font-size:15.5px}.inv .c-vars .mut{font:var(--small)}.inv.dis{opacity:.75}
.frow.ld{}.spin-pill{display:inline-flex;align-items:center;gap:6px;font:600 10.5px/1.2 var(--font);color:var(--accent);padding-left:4px}
.spin{width:12px;height:12px;border-radius:50%;border:2px solid color-mix(in srgb,var(--accent) 30%,transparent);border-top-color:var(--accent);animation:sp 1s linear infinite;flex:none}@keyframes sp{to{transform:rotate(360deg)}}
.frow.err{box-shadow:inset 3px 0 0 var(--err)}.tokerr{text-decoration:underline wavy var(--err);text-underline-offset:4px;color:var(--err)}
.foot{padding:2px 4px}
.pop{position:absolute;top:34px;right:0;width:288px;z-index:6;padding:12px;border-radius:var(--r-md);background:var(--float);border:1px solid var(--line2);box-shadow:inset 0 1px 0 var(--hl),var(--sh-float);display:none;flex-direction:column;gap:2px;font:var(--small)}
.pop-h{display:flex;align-items:center;gap:7px;margin:4px 0 2px;color:var(--fg)}.pop a{display:block;padding:5px 8px;border-radius:var(--r-xs);color:var(--fg2)}.pop a:hover{background:var(--hover);color:var(--fg)}.pop a.mut{color:var(--fg3)}
.pop-f{display:flex;justify-content:space-between;margin-top:8px;padding-top:8px;border-top:1px solid var(--line);color:var(--fg3)}.pop-f b{color:var(--ok)}
.show-pop .pop{display:flex}
.st-item{display:flex;flex-direction:column;gap:6px}.st-l{font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3)}
.stati{display:flex;flex-direction:column;gap:14px}.stati .frow,.stati .inv{border:1px solid var(--line);border-radius:var(--r-sm);overflow:hidden}.stati .inv{margin-top:-1px;border-radius:0 0 var(--r-sm) var(--r-sm)}
/* Vista */
.vseg button{display:inline-flex;align-items:center;gap:6px}
.qbar{display:flex;align-items:center;gap:8px;flex-wrap:wrap;min-height:44px;padding:6px 12px;border-radius:var(--r-md);background:var(--raised);border:1px solid var(--line)}
.qc{display:inline-flex;align-items:center;gap:6px;height:26px;padding:0 8px 0 11px;border-radius:999px;background:var(--accent-soft);color:var(--accent);font:600 12px/1 var(--font)}
.qadd{display:inline-flex;align-items:center;gap:5px;height:26px;padding:0 10px;border-radius:999px;border:1px dashed var(--line2);color:var(--fg2);font:500 12px/1 var(--font)}
.qbar .sp{flex:1}.qs{display:inline-flex;align-items:center;gap:6px;color:var(--fg3);font:var(--small)}.qs b{color:var(--fg);font-weight:500}
.cgrid{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:14px}
@container doc (max-width:900px){.cgrid{grid-template-columns:repeat(2,minmax(0,1fr))}}
.ocard{background:var(--surface);border:1px solid var(--line);border-radius:var(--r-lg);overflow:hidden;box-shadow:inset 0 1px 0 var(--hl),var(--sh-card);display:flex;flex-direction:column}
.thumb{height:110px;background:var(--bg);border-bottom:1px solid var(--line)}
.obd{padding:12px 14px 14px;display:flex;flex-direction:column;gap:8px}.obd h3{font:600 15px/1.25 var(--font);letter-spacing:-.01em;margin:0}
.orow{display:flex;justify-content:space-between;align-items:center;gap:8px}.tag{font:var(--small);font-size:12px;color:var(--fg3)}
.of{display:flex;align-items:center;gap:10px;flex-wrap:wrap}.pm{display:flex;flex-direction:column;font:500 10.5px/1.2 var(--font);color:var(--fg3);text-transform:uppercase;letter-spacing:.04em}.pm b{font:600 13px/1.2 var(--font);color:var(--fg);letter-spacing:0;text-transform:none}
.rip{display:inline-flex;align-items:center;gap:5px;font:500 12px/1 var(--font);color:var(--fg2);margin-left:auto}.rip.warn{color:var(--warn)}.rip.now{color:var(--err)}
.blk{display:inline-flex;align-items:center;gap:5px;height:22px;padding:0 8px;border-radius:999px;background:color-mix(in srgb,var(--warn) var(--soft),transparent);color:var(--warn);font:600 11px/1 var(--font)}
.more-row{display:flex;align-items:center;gap:14px}
.kanban{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:14px;align-items:start}
@container doc (max-width:900px){.kanban{display:flex;overflow-x:auto;scroll-snap-type:x mandatory;gap:12px;padding-bottom:6px}.kcol{flex:0 0 78%;scroll-snap-align:start}}
.kcol{background:var(--bg);border:1px solid var(--line);border-top:3px solid var(--c);border-radius:var(--r-lg);display:flex;flex-direction:column;min-width:0}
.kcol header{display:flex;align-items:center;gap:8px;padding:12px 14px 8px}.kcol header b{font:600 13px/1 var(--font)}.kd{width:8px;height:8px;border-radius:50%;background:var(--c)}
.rg{color:var(--fg3);font:var(--small);font-size:12px}.kn{margin-left:auto;font:600 12px/1 var(--font);color:var(--fg2);font-variant-numeric:tabular-nums;background:var(--raised);padding:4px 8px;border-radius:999px}
.kbody{display:flex;flex-direction:column;gap:8px;padding:4px 10px 12px}
.kcard{background:var(--surface);border:1px solid var(--line);border-left:3px solid var(--c);border-radius:var(--r-md);padding:10px 12px;display:flex;flex-direction:column;gap:7px;box-shadow:var(--sh-card)}
.kcard h3{font:600 13.5px/1.3 var(--font);margin:0;letter-spacing:-.005em}.kh{display:flex;align-items:center;gap:6px}.kk{font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--c);font-size:10.5px}
.kmore{display:flex;align-items:center;justify-content:center;gap:6px;height:32px;border-radius:var(--r-sm);border:1px dashed var(--line2);color:var(--fg2);font:500 12px/1 var(--font)}
.empty{display:flex;flex-direction:column;align-items:center;text-align:center;gap:10px;padding:40px 20px 48px;border:1px dashed var(--line2);border-radius:var(--r-lg);background:var(--bg)}
.empty h3{font:var(--title);margin:4px 0 0}.empty p{max-width:46ch;color:var(--fg2);font:var(--body)}.ea{display:flex;gap:8px;margin-top:6px}
/* 760 px: righe compatte, seconda riga con variabili e validità */
@container doc (max-width:820px){
 .thead{display:none}
 .frow,.inv{grid-template-columns:54px minmax(0,1fr) auto;grid-template-areas:"n name use" ". vars vars" ". val val"}
 .inv{grid-template-areas:"n name use" ". vars vars" ". val val"}
 .c-n{grid-area:n}.c-name{grid-area:name}.c-vars{grid-area:vars;padding-top:6px!important}.c-val{grid-area:val;padding-top:4px!important}.c-use{grid-area:use;justify-content:flex-end;max-width:150px}
 .c-use .up em{display:none}.view{padding:14px 12px 20px}.fx{font-size:15px}
 .dh-r .btn:nth-child(3){display:none}
 .inv .c-vars{display:none}
}
"""

JS = """
const tok=h.slice(1).split(',');const views={formulario:'v-formulario',cerca:'v-formulario',simbolo:'v-formulario','usata-in':'v-formulario',stati:'v-stati','vista-schede':'v-schede','vista-bacheca':'v-bacheca','vista-vuota':'v-vuota'};
const first=tok.find(t=>views[t])||'formulario';
function show(id){$$('.view').forEach(v=>v.classList.toggle('on',v.id===id));$$('.mtab').forEach(t=>t.setAttribute('aria-selected',t.dataset.go===id||(id!=='v-formulario'&&id!=='v-stati'&&t.dataset.go==='v-schede')));}
show(views[first]);
if(first==='cerca'){$('#v-formulario').classList.add('cerca');$('.frow[data-i="2"]').classList.add('open');$('.frow[data-i="2"] .chv use').setAttribute('href','#i-chevron-down')}
if(first==='usata-in')$('#v-formulario').classList.add('show-pop');
if(first==='simbolo')$$('[data-sym="v_0"]').forEach(e=>e.classList.add('hl'));
$$('.mtab').forEach(t=>t.onclick=()=>show(t.dataset.go));
$$('.vseg button').forEach(b=>b.onclick=()=>show({sch:'v-schede',bac:'v-bacheca',tab:'v-schede',tem:'v-schede'}[b.dataset.v]));
$$('.vs').forEach(e=>{e.onmouseenter=()=>$$('[data-sym="'+e.dataset.sym+'"]').forEach(x=>x.classList.add('hl'));e.onmouseleave=()=>$$('.vs.hl').forEach(x=>x.classList.remove('hl'))});
$$('.chv').forEach(b=>b.onclick=()=>{const r=b.closest('.frow');const open=r.classList.toggle('open');b.setAttribute('aria-expanded',open);b.firstElementChild.firstElementChild.setAttribute('href',open?'#i-chevron-down':'#i-chevron-right')});
$('#expall').onclick=()=>$$('.frow:not(.open) .chv').forEach(b=>b.click());
"""

def build():
    # i figli «inv» della riga 2 (relazione senza tempo) servono alla ricerca: marcali k2
    rows = view_formulario()
    main = ('<div class="vcol"><div class="maintabs" role="tablist"><button class="mtab" role="tab" data-go="v-formulario" aria-selected="true">' + kind_icon("formulario") + 'Formulario «Cinematica»</button>'
            '<button class="mtab" role="tab" data-go="v-schede" aria-selected="false">' + kind_icon("vista") + 'Vista «Ripasso esame»</button></div>'
            '<div class="pane"><section class="view on" id="v-formulario" aria-label="Formulario Cinematica">' + rows + '</section>'
            '<section class="view" id="v-stati" aria-label="Stati della riga del formulario"><div class="dochead"><div class="dh-l">' + kchip("formulario", "Stati di FormulaRow") + '<h1>Riga del formulario: i 7 stati</h1><p>Riposo, passaggio, focus, attivo, disabilitato, caricamento, errore</p></div></div><div class="stati">' + stati_righe() + '</div></section>'
            '<section class="view" id="v-schede" aria-label="Vista a schede">' + view_schede() + '</section>'
            '<section class="view" id="v-bacheca" aria-label="Vista a bacheca">' + view_bacheca() + '</section>'
            '<section class="view" id="v-vuota" aria-label="Vista senza risultati">' + view_vuota() + '</section>'
            '</div></div>')
    cr = crumb("Quaderno", "Fisica 1", "Cinematica", "!Formulario «Cinematica» e viste")
    out = page("Athena vault · Tavola 5 · Formulario e Vista", cr, tree_html("fc"), main, CSS, BASE_JS_ADD + JS)
    OUT.write_text(out)
    print(OUT, len(out))

BASE_JS_ADD = ""
if __name__ == "__main__":
    build()
