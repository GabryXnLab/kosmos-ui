"""Tavola 7: Apri veloce (palette con prefissi, ricerca per formula, cattura) e «Salva come…». Uso: python3 gen/t78_palette.py"""
import pathlib
from t78_base import *

CSS = r"""
/* ---- palette «Apri veloce» (620 px, --float) ---- */
.scrim{align-items:flex-start;padding-top:56px}
.scrim.mid{align-items:center;padding-top:0}
.pal{width:620px;max-width:calc(100% - 24px);max-height:480px;display:flex;flex-direction:column;background:var(--float);border:1px solid var(--line2);border-radius:var(--r-xl);box-shadow:inset 0 1px 0 var(--hl),var(--sh-float);overflow:hidden}
.pq{display:flex;align-items:center;gap:10px;height:52px;flex:none;padding:0 16px;border-bottom:1px solid var(--line)}
.pq>.i{width:20px;height:20px;color:var(--accent)}
.pfx{display:inline-flex;align-items:center;height:24px;padding:0 10px;border-radius:99px;background:var(--k-eq-soft);color:var(--k-eq);font:600 12.5px/1 var(--mono)}
.qt{font:400 16px/1 var(--font);color:var(--fg)}.qt.m{font-family:var(--mono);font-size:15px}
.qs{margin-left:auto;display:flex;align-items:center;gap:6px;color:var(--ok);font:var(--small);font-size:12px;white-space:nowrap}.qs .i{width:13px;height:13px}
.pt{display:flex;align-items:center;gap:1px;height:34px;flex:none;padding:0 12px;background:var(--raised);border-bottom:1px solid var(--line);overflow:hidden}
.pp{display:inline-flex;align-items:center;gap:4px;height:24px;padding:0 8px;border-radius:99px;color:var(--fg2);font:500 11.5px/1 var(--font);white-space:nowrap}
.pp em{font:500 11.5px var(--mono);font-style:normal;color:var(--fg3)}
.pp b{font-weight:500;color:var(--fg3);font-variant-numeric:tabular-nums}
.pp.on{background:var(--k-eq-soft);color:var(--k-eq)}.pp.on em,.pp.on b{color:inherit}
.pp.al{background:var(--accent-soft);color:var(--accent)}.pp.al b{color:inherit}
.pb{display:flex;flex:1;min-height:0}
.pl{width:360px;flex:none;padding:6px;overflow:hidden;display:flex;flex-direction:column;gap:1px}
.pg{margin:8px 8px 4px;display:flex;align-items:center;gap:8px;font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3)}
.pg i{flex:1;height:1px;background:var(--line);font-style:normal}
.rr{display:flex;align-items:center;gap:10px;min-height:44px;padding:6px 10px;border-radius:var(--r-sm);color:var(--fg2);flex:none}
.rr.sel{background:var(--accent-soft);box-shadow:inset 0 0 0 1px color-mix(in srgb,var(--accent) 30%,transparent)}
.rr .tile{border-radius:var(--tile-xs)}
.rr .tx{flex:1;min-width:0;display:flex;flex-direction:column;gap:2px}
.rr .t{color:var(--fg);font:500 13.5px/1.2 var(--font);overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.rr .t mark{background:color-mix(in srgb,var(--gold) 30%,transparent);color:inherit;border-radius:3px;padding:0 1px}
.rr .s{color:var(--fg3);font:12px/1.2 var(--font);overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.rr .s.math{font-size:14px;color:var(--fg2)}
.rr .chip{height:20px;font-size:11px;padding:0 8px;flex:none}
.rr kbd{flex:none}
.rr.mk{border:1.5px dashed color-mix(in srgb,var(--accent) 60%,transparent);margin-top:6px;background:transparent}
.rr.mk.sel{background:var(--accent-soft)}
.rr.mk .tile{--c:var(--accent)}
.rr.none{color:var(--fg3);font:var(--small);min-height:30px;padding:2px 10px}
.pv{flex:1;min-width:0;background:var(--surface);border-left:1px solid var(--line);padding:14px 14px 12px;display:flex;flex-direction:column;gap:10px;overflow:hidden}
.pv h5{margin:0;font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3)}
.pvh{display:flex;flex-direction:column;gap:4px}
.pv .ph2{display:flex;align-items:center;gap:8px}
.pv .ph2 .tt{font:600 15px/1.2 var(--font);color:var(--fg);letter-spacing:-.01em}
.pv .path{color:var(--fg3);font:12px/1.2 var(--font)}
.pv .big{display:flex;align-items:center;justify-content:center;min-height:64px;padding:10px;border-radius:var(--r-md);background:var(--raised);border:1px solid var(--line);font-size:19px}
.pv .big.ghost{border:1.5px dashed color-mix(in srgb,var(--accent) 55%,transparent);background:transparent}
.pv .ex{color:var(--fg2);font:12.5px/1.45 var(--font)}
.pv .row{display:flex;align-items:center;gap:8px;color:var(--fg2);font:12px/1.3 var(--font)}
.pv .row .i{width:14px;height:14px;flex:none}
.pv .row.ok{color:var(--ok)}.pv .row.gd{color:var(--gold)}
.pv .proof{padding:8px 10px;border-radius:var(--r-sm);background:color-mix(in srgb,var(--gold) var(--soft),transparent);box-shadow:inset 2.5px 0 0 var(--gold);color:var(--fg2);font:12px/1.4 var(--font)}
.pv .proof code{font:500 11.5px var(--mono);color:var(--fg)}
.pv .act{margin-top:auto;display:flex;flex-direction:column;gap:5px}
.pv .act div{display:flex;align-items:center;gap:8px;color:var(--fg2);font:12px/1 var(--font)}
.pv .act kbd{min-width:44px;text-align:center}
.pv .rg{display:flex;align-items:center;gap:10px}
.pv .ring{width:40px;height:40px}.pv .ring b{font-size:11.5px}
.pf{display:flex;align-items:center;gap:14px;height:34px;flex:none;padding:0 16px;border-top:1px solid var(--line);color:var(--fg3);font:12px/1 var(--font);white-space:nowrap;overflow:hidden}
.pf span{display:inline-flex;align-items:center;gap:6px}
@container win (max-width:740px){
 .pal{max-height:540px}.pb{flex-direction:column}.pl{width:auto;flex:1}
 .pv{flex:none;height:96px;border-left:0;border-top:1px solid var(--line);flex-direction:row;gap:12px;padding:10px 14px}
 .pvh{flex:1;justify-content:center}.pv .big{white-space:nowrap;min-height:0;flex:none;width:130px;font-size:15px;padding:4px}
 .pv .row,.pv .act,.pv .proof,.pv .ex,.pv .rg,.pv h5{display:none}
 .pf span:nth-child(n+4){display:none}
 .pt .pp:nth-child(n+6){display:none}
}
/* ---- dialogo «Salva come oggetto…» (480 px) ---- */
.dlg{position:relative;width:480px;max-width:calc(100% - 40px);display:flex;flex-direction:column;gap:12px;padding:20px;background:var(--float);border:1px solid var(--line2);border-radius:var(--r-xl);box-shadow:inset 0 1px 0 var(--hl),var(--sh-float)}
.dlg header{display:flex;align-items:center;gap:12px}
.dlg header .tx{flex:1;min-width:0}.dlg header h3{font:var(--title);letter-spacing:var(--title-ls)}
.dlg header p{color:var(--fg3);font:var(--small)}
.lb{display:block;margin-bottom:6px;font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3)}
.tt4{display:grid;grid-template-columns:repeat(4,1fr);gap:8px}
.tl4{height:54px;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:5px;border-radius:var(--r-md);background:var(--raised);border:1px solid var(--line);color:var(--fg2);font:500 12px/1 var(--font)}
.tl4 .i{width:18px;height:18px;color:var(--c)}
.tl4.sel{background:var(--k-soft);color:var(--fg);border-color:transparent;box-shadow:inset 0 0 0 1.5px var(--c)}
.tl4.dis{opacity:.4}
.hint{display:flex;align-items:center;gap:6px;margin-top:6px;color:var(--fg3);font:12px/1.3 var(--font)}.hint .i{width:13px;height:13px;flex:none}
.fld{display:flex;align-items:center;gap:10px;height:40px;padding:0 12px;border-radius:var(--r-sm);background:var(--raised);border:1px solid var(--line2);color:var(--fg);font:14px/1 var(--font)}
.fld.foc{border-color:var(--accent);box-shadow:0 0 0 3px var(--accent-soft)}
.fld .sp{flex:1}
.thumb{flex:none;width:64px;height:44px;margin:-2px -8px -2px 0;border-radius:var(--r-xs);background:var(--surface);border:1px solid var(--line);overflow:hidden}
.two{display:grid;grid-template-columns:1fr 1fr 38px;gap:8px;align-items:end}
.sel2{justify-content:space-between}.sel2 .l{display:flex;align-items:center;gap:8px;min-width:0}.sel2 .i{width:14px;height:14px;color:var(--fg3)}
.dot{width:9px;height:9px;border-radius:50%;background:var(--c);flex:none}
.ibx{width:38px;height:40px;display:grid;place-items:center;border-radius:var(--r-sm);background:var(--raised);border:1px solid var(--line2);color:var(--fg2)}.ibx .i{width:16px;height:16px}
.ftree{height:128px;padding:4px;border-radius:var(--r-md);background:var(--raised);border:1px solid var(--line);display:flex;flex-direction:column;gap:1px;overflow:hidden}
.ftree .tr{background:transparent}.ftree .tr:hover{background:var(--hover)}
.ftree .tr .ck{margin-left:auto;color:var(--accent);width:15px;height:15px}
.tgs{position:relative;display:flex;flex-wrap:wrap;align-items:center;gap:6px;min-height:40px;padding:6px 10px;border-radius:var(--r-sm);background:var(--raised);border:1px solid var(--line2)}
.tgs.foc{border-color:var(--accent);box-shadow:0 0 0 3px var(--accent-soft)}
.tgs .chip{height:24px;background:var(--accent-soft);color:var(--accent);border-color:transparent}.tgs .chip .i{width:11px;height:11px}
.tgs .in{color:var(--fg);font:13.5px/1 var(--font)}
.tgs .ph{color:var(--fg3);font:13px/1 var(--font)}
.menu{position:absolute;z-index:3;left:0;right:0;top:calc(100% + 6px);padding:5px;border-radius:var(--r-md);background:var(--float);border:1px solid var(--line2);box-shadow:inset 0 1px 0 var(--hl),var(--sh-float)}
.menu .mi{display:flex;align-items:center;gap:8px;height:30px;padding:0 10px;border-radius:var(--r-xs);color:var(--fg2);font:13px/1 var(--font)}
.menu .mi.sel{background:var(--accent-soft);color:var(--fg)}
.menu .mi b{font-weight:600;color:var(--fg)}
.menu .mi .tc{margin-left:auto;color:var(--fg3);font-size:12px;font-variant-numeric:tabular-nums}
.menu .mi .i{width:14px;height:14px;color:var(--accent)}
.cbx{display:flex;align-items:center;gap:10px;color:var(--fg);font:13.5px/1.3 var(--font)}
.cbx .b{width:18px;height:18px;flex:none;border-radius:6px;background:var(--accent);color:var(--onacc);display:grid;place-items:center}.cbx .b .i{width:13px;height:13px;stroke-width:3}
.cbx small{display:block;color:var(--fg3);font:12px/1.2 var(--font)}
.dlg footer{display:flex;justify-content:flex-end;gap:8px;margin-top:4px}
.dlg footer kbd{background:rgba(0,0,0,.18);border-color:transparent;color:inherit}
@container win (max-width:740px){.dlg{padding:16px;gap:10px}.ftree{height:92px}}
"""

def tile(kind, size="sm"):
    return f'<div class="tile {size} k-{kind}" style="--c:var(--k-{kind});background:var(--k-{kind}-soft)">{ic(KINDS[kind][1])}</div>'

def rr(kind, title, sub, sel=False, chip=None, kb=None, math=False):
    c = f'<span class="chip gold">{ic("sparkles")}{chip}</span>' if chip == "Equivalente CAS" else (f'<span class="chip">{chip}</span>' if chip else "")
    k = f"<kbd>{kb}</kbd>" if kb else ""
    return f'<div class="rr{" sel" if sel else ""}">{tile(kind, "xs")}<div class="tx"><div class="t">{title}</div><div class="s{" math" if math else ""}">{sub}</div></div>{c}{k}</div>'

def pg(label, n=None):
    return f'<div class="pg">{label}{f" ({n})" if n is not None else ""}<i></i></div>'

def pills(active):
    items = [("Tutti", "", 304, "tutti"), ("Note", "n:", 94, "n"), ("Formule", "f:", 48, "f"), ("Grafici", "g:", 27, "g"), ("Sim.", "s:", 14, "s"), ("Esercizi", "e:", 66, "e"), ("Tag", "#:", 38, "h")]
    out = []
    for lab, pf, n, key in items:
        cls = "pp" + (" al" if key == active == "tutti" else " on" if key == active else "")
        out.append(f'<span class="{cls}">{f"<em>{pf}</em>" if pf else ""}{lab}<b>{n}</b></span>')
    return '<div class="pt">' + "".join(out) + "</div>"

FOOT = f'<div class="pf"><span><kbd>↑</kbd><kbd>↓</kbd> Naviga</span><span><kbd>↵</kbd> Apri</span><span><kbd>Tab</kbd> Prefisso</span><span><kbd>Alt</kbd><kbd>↵</kbd> Crea</span><span style="margin-left:auto"><kbd>Esc</kbd></span></div>'

def ring(p, c="var(--ok)"):
    return f'<div class="ring" style="--c:{c};--p:{p}"><svg viewBox="0 0 52 52"><circle class="bg" cx="26" cy="26" r="21"/><circle class="fg" cx="26" cy="26" r="21"/></svg><b>{p}%</b></div>'

def palette(state, query, pfx, hint, tab, results, preview):
    q = (f'<span class="pfx">{pfx}</span>' if pfx else "") + f'<span class="qt{" m" if pfx else ""}">{query}</span><span class="caret"></span>' + (f'<span class="qs">{hint}</span>' if hint else "") + '<kbd style="margin-left:' + ('8px' if hint else 'auto') + '">Esc</kbd>'
    return (f'<div class="scrim" data-st="{state}"><div class="pal" role="dialog" aria-label="Apri veloce"><div class="pq">{ic("search")}{q}</div>'
            f'{pills(tab)}<div class="pb"><div class="pl">{results}</div><div class="pv">{preview}</div></div>{FOOT}</div></div>')

# --- 1. ricerca per titolo
res1 = (pg("Oggetti", 5) + rr("nota", "Moto <mark>parab</mark>olico", "Fisica 1 › Cinematica", sel=True, kb="↵") +
        rr("grafico", "Traiettoria del proiettile", "Fisica 1 › Cinematica · incorporato 2 volte") +
        rr("eq", "Equazione della traiettoria", "Fisica 1 › Cinematica") +
        rr("esercizio", "Es. 4.2 Cannone", "Fisica 1 › Cinematica · tiro <mark>parab</mark>olico") +
        rr("nota", "<mark>Parab</mark>ola e coniche", "Geometria › Coniche") +
        '<div class="rr mk sel"><div class="tile xs" style="--c:var(--accent);background:var(--accent-soft)">' + ic("plus") + '</div><div class="tx"><div class="t">Crea nota «parab» in Fisica 1 › Cinematica</div></div><kbd>Alt ↵</kbd></div>')
prev1 = (f'<h5>Anteprima</h5><div class="pvh"><div class="ph2">{kic("nota", "i")}<span class="tt">Moto parabolico</span></div><div class="path">Fisica 1 › Cinematica · modificata ieri</div></div>'
         '<div class="ex">Un proiettile lanciato con velocità <span class="math"><i>v</i><sub>0</sub></span> e angolo <span class="math"><i>θ</i></span> si muove di moto uniforme lungo <i>x</i> e uniformemente accelerato lungo <i>y</i>…</div>'
         f'<div class="rg">{ring(82)}<div class="row" style="flex-direction:column;align-items:flex-start;gap:2px"><b style="color:var(--fg);font-weight:500">Padronanza</b>3 oggetti incorporati · 4 backlink</div></div>'
         '<div class="act"><div><kbd>↵</kbd>Apri</div><div><kbd>Ctrl ↵</kbd>Apri a fianco</div><div><kbd>Alt G</kbd>Mostra nel grafo</div></div>')

# --- 2. ricerca per formula
res2 = (pg("Equivalenti per il CAS", 2) +
        rr("eq", "Teorema di Pitagora", '<i>b</i>² + <i>a</i>² = <i>c</i>²', sel=True, chip="Equivalente CAS", math=True) +
        rr("formulario", "Triangoli rettangoli · riga 3", '<i>c</i>² = <i>a</i>² + <i>b</i>²', chip="Equivalente CAS", math=True) +
        pg("Contengono la formula", 2) +
        rr("formulario", "Modulo di un vettore", '|<i>v</i>|² = <i>v<sub>x</sub></i>² + <i>v<sub>y</sub></i>²', chip="a→vₓ, b→v_y", math=True) +
        rr("eq", "Distanza fra due punti", '<i>d</i>² = Δ<i>x</i>² + Δ<i>y</i>²', chip="a→Δx, b→Δy", math=True) +
        '<div class="rr mk"><div class="tile xs" style="--c:var(--accent);background:var(--accent-soft)">' + ic("plus") + '</div><div class="tx"><div class="t">Crea nuova equazione «<span class="math"><i>a</i>² + <i>b</i>²</span>»</div></div><kbd>Alt ↵</kbd></div>')
prev2 = (f'<h5>Anteprima viva</h5><div class="pvh"><div class="ph2">{kic("eq", "i")}<span class="tt">Teorema di Pitagora</span></div><div class="path">Geometria › Triangoli</div></div>'
         '<div class="big"><span class="math"><i>b</i>² + <i>a</i>² = <i>c</i>²</span></div>'
         f'<div class="proof"><b style="color:var(--gold)">Perché combacia</b><br>Stessa chiave canonica di <code>a^2+b^2</code>: la somma è commutativa, l’ordine dei termini non conta.</div>'
         f'<div class="rg">{ring(90)}<div class="row ok" style="flex-direction:column;align-items:flex-start;gap:2px"><span style="display:flex;gap:6px;align-items:center">{ic("shield-check")}Verificata dal CAS</span><span style="color:var(--fg2)">Usata in 5 oggetti · padronanza</span></div></div>'
         '<div class="act"><div><kbd>↵</kbd>Apri</div><div><kbd>Ctrl ↵</kbd>Incorpora nella nota aperta</div></div>')

# --- 3. cattura
res3 = (pg("Equivalenti per il CAS", 0) + '<div class="rr none">Nessuna equazione equivalente nel vault.</div>' +
        pg("Simili", 2) +
        rr("eq", "Legge oraria del MRUA", '<i>x</i> = <i>x</i><sub>0</sub> + <i>v</i><sub>0</sub> <i>t</i> + ½ <i>a t</i>²', chip="stessi simboli", math=True) +
        rr("formulario", "Cinematica · riga 4", '<i>v</i>² = <i>v</i><sub>0</sub>² + 2 <i>a</i> Δ<i>x</i>', chip="stessi simboli", math=True) +
        '<div class="rr mk sel"><div class="tile xs" style="--c:var(--accent);background:var(--accent-soft)">' + ic("sigma") + '</div><div class="tx"><div class="t">Crea nuova equazione «<span class="math"><i>v</i> = <i>v</i><sub>0</sub> + <i>a t</i></span>»</div><div class="s">in Fisica 1 › Cinematica</div></div><kbd>Alt ↵</kbd></div>')
prev3 = (f'<h5>Nuova equazione</h5><div class="pvh"><div class="ph2">{kic("eq", "i")}<span class="tt">Velocità nel MRUA</span></div><div class="path">Fisica 1 › Cinematica · titolo proposto</div></div>'
         '<div class="big ghost"><span class="math"><i>v</i> = <i>v</i><sub>0</sub> + <i>a t</i></span></div>'
         f'<div class="row ok">{ic("shield-check")}Letta e verificata dal motore</div>'
         '<div class="proof" style="background:var(--raised);box-shadow:inset 2.5px 0 0 var(--ok)">Simboli: <i>v</i>, <i>v</i><sub>0</sub>, <i>a</i>, <i>t</i><br>Dimensioni: [m/s] = [m/s] + [m/s²]·[s] coerenti</div>'
         '<div class="act"><div><kbd>Alt ↵</kbd>Crea e apri</div><div><kbd>Alt ⇧ ↵</kbd>Crea e incorpora qui</div></div>')

def dialog(state, tag_open):
    mini = plot_traiettoria(120, 84).replace('class="plot"', 'class="plot" style="height:100%"')
    tags = (f'<span class="chip">#fisica/cinematica {ic("x")}</span><span class="in">#bal</span><span class="caret"></span>' if tag_open else
            f'<span class="chip">#fisica/cinematica {ic("x")}</span><span class="chip">#balistica {ic("x")}</span><span class="ph">+ Tag</span>')
    menu = (f'<div class="menu"><div class="mi sel">{ic("tag")}<span><b>#fisica/bal</b>istica</span><span class="tc">4</span></div><div class="mi">{ic("tag")}<span><b>#bal</b>istica-esterna</span><span class="tc">1</span></div><div class="mi">{ic("plus")}Crea tag <b>#bal</b></div></div>' if tag_open else "")
    return f"""<div class="scrim mid" data-st="{state}"><div class="dlg" role="dialog" aria-label="Salva come oggetto">
<header>{tile("grafico", "md")}<div class="tx"><h3>Salva nel Quaderno</h3><p>Dallo Studio · Grafico 2D calcolato</p></div><button class="ibtn" aria-label="Chiudi">{ic("x")}</button></header>
<div><span class="lb">Tipo di oggetto</span><div class="tt4">
<div class="tl4 sel k-grafico" style="--c:var(--k-grafico);--k-soft:var(--k-grafico-soft)">{ic("line-chart")}Grafico</div>
<div class="tl4 dis k-sim" style="--c:var(--k-sim)">{ic("orbit")}Simulazione</div>
<div class="tl4 dis k-eq" style="--c:var(--k-eq)">{ic("sigma")}Equazione</div>
<div class="tl4 k-nota" style="--c:var(--k-nota)">{ic("file-text")}Nota</div></div>
<div class="hint">{ic("info")}Una scena grafica 2D si salva come Grafico o dentro una Nota</div></div>
<div><span class="lb">Titolo</span><div class="fld"><span>Traiettoria del proiettile (v₀ = 20 m/s)</span><span class="sp"></span><div class="thumb">{mini}</div></div></div>
<div class="two"><div><span class="lb">Materia</span><div class="fld sel2"><span class="l"><span class="dot" style="--c:var(--s1)"></span>Fisica 1</span>{ic("chevron-down")}</div></div>
<div><span class="lb">Cartella</span><div class="fld sel2"><span class="l">{ic("folder")}Cinematica</span>{ic("chevron-down")}</div></div><button class="ibx" aria-label="Nuova cartella">{ic("folder-plus")}</button></div>
<div class="ftree">{trow(0, "folder", "Cinematica", 24, open_=True).replace('</div>', ic("check", "i ck") + '</div>')}{trow(1, "folder", "Moti piani", 6, open_=False)}{trow(0, "folder", "Dinamica", 31, open_=False)}{trow(0, "folder", "Oscillazioni", 12, open_=False)}</div>
<div><span class="lb">Tag</span><div class="tgs{" foc" if tag_open else ""}">{tags}{menu}</div></div>
<div class="cbx"><span class="b">{ic("check")}</span><span>Incorpora subito nella nota aperta<small>«Moto parabolico», al cursore</small></span></div>
<footer><button class="btn">Annulla</button><button class="btn pri">Salva nel quaderno <kbd>↵</kbd></button></footer></div></div>"""

STATI = [("apri-veloce", "Apri veloce"), ("ricerca-formula", "Ricerca per formula"), ("cattura", "Cattura: nuova equazione"), ("salva-come", "Salva come…"), ("salva-tag", "Salva come…: tag")]
strip = '<div class="dev"><b>Tavola 7</b>' + "".join(f'<a href="#{k}">{v}</a>' for k, v in STATI) + '<span class="sp"></span><span>chiaro · scuro · fermo · cassetto</span></div>'

body = f"""<div class="page">{strip}<div class="win">
{titlebar(["Quaderno", "Fisica 1", "Cinematica", "Moto parabolico"], health=7)}
<div class="body">{RAIL}<main class="main vt" style="padding:0;overflow:hidden;container-type:normal">
{tree(vault_rows(sel="Moto parabolico"))}
<section class="sheet"><div class="sh-top"><button class="ibtn cb" aria-label="Apri l’albero">{ic("panel-left")}</button><div class="kn">{kic("nota")}Nota · Fisica 1 › Cinematica</div><span class="sp"></span><button class="ibtn" aria-label="Altro">{ic("ellipsis")}</button></div>{note_moto(caret=True)}</section>
{side_collegamenti()}
</main></div>
{palette("apri-veloce", "parab", None, None, "tutti", res1, prev1)}
{palette("ricerca-formula", "a^2+b^2", "f: Formule", f'{ic("check")}letta come a² + b²', "f", res2, prev2)}
{palette("cattura", "v = v0 + a t", "f: Formule", f'{ic("check")}equazione riconosciuta', "f", res3, prev3)}
{dialog("salva-come", False)}
{dialog("salva-tag", True)}
</div></div>"""

COMMENT = """Tavola 7 (V-03): Apri veloce e «Salva come…» sopra il Quaderno. Generata da gen/t78_palette.py (token da athena-v2/studio-v3.html).
Ancore (si combinano con virgola): #apri-veloce (default) #ricerca-formula #cattura #salva-come #salva-tag · #chiaro #scuro #fermo #cassetto
Traduzione in GPUI: QuickOpen = Palette di Kosmos estesa (prefissi n: f: g: s: e: #, gruppi, anteprima viva a destra, riga «Crea»);
SaveAsDialog = Dialog + Segmented di tile (tipo) + LabeledField + Select + TreeView compatto + TagInput con menu + Checkbox.
Scrim piatto (--scrim), niente blur. Ricerca per formula: il motore calcola la chiave canonica, l'ordine dei termini non conta."""
out = pathlib.Path(__file__).resolve().parent.parent / "palette-salva.html"
out.write_text(page("Athena · Vault · Tavola 7 · Apri veloce e Salva come", body, CSS, COMMENT, [k for k, _ in STATI], "apri-veloce"))
print("scritto", out, out.stat().st_size)
