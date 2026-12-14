"""Parti comuni di quaderno.html e atomici.html (V-03): token, guscio v2, sprite, forme dei nodi, archi, matematica.
Il blocco :root e il guscio si leggono da ../athena-v2/studio-v3.html: nessuna copia a mano."""
import math, re, pathlib
import guscio

AQ = pathlib.Path(__file__).resolve().parents[2] / "athena-v2" / "studio-v3.html"
_src = AQ.read_text().split("\n")
V2_CSS = "\n".join(_src[9:162] + [_src[162], _src[163], _src[164], _src[165], _src[166], _src[167]])
V2_SYMBOLS = dict(re.findall(r'<symbol id="i-([a-z0-9-]+)" viewBox="0 0 24 24">(.*?)</symbol>', "\n".join(_src[370:440])))

KINDS = {  # tipo: (scuro, chiaro, icona)
    "nota": ("86B8FF", "2F6BDB", "file-text"), "schema": ("6FD8C6", "0C7F6D", "list-tree"),
    "glossario": ("A99BFF", "6350DF", "book-a"), "svolti": ("9AD66C", "367A1E", "list-checks"),
    "errori": ("FF8DA1", "CF365A", "triangle-alert"), "mappa": ("E596DA", "B03E97", "git-fork"),
    "tempo": ("F2B65A", "B9740B", "git-commit-horizontal"), "formulario": ("E2BC63", "966C10", "table-properties"),
    "esercizio": ("5DD6A2", "14935F", "check-square"), "grafico": ("38D9FF", "0E7490", "line-chart"),
    "sim": ("FF9F70", "C8501A", "orbit"), "eq": ("F0C975", "8F6408", "sigma"),
    "disegno": ("D4A5FF", "7E3AF2", "pen-line"), "lavagna": ("7CC4FF", "1D58C8", "layout-dashboard"),
    "vista": ("A7AEBD", "4B5465", "sliders"), "concetto": ("6FD8C6", "0C7F6D", "compass"),
    "fonte": ("E2BC63", "A87A16", "book-open"), "fantasma": ("7E8698", "6B7384", "circle-help"),
}
RELS = {  # relazione: (scuro, chiaro, spessore, dasharray, etichetta)
    "cita": ("A7AEBD", "4B5465", 1.4, "", "cita"), "incorpora": ("86B8FF", "2F6BDB", 2.0, "", "incorpora"),
    "richiede": ("FF9F70", "C8501A", 2.2, "", "richiede"), "applica": ("E2BC63", "966C10", 1.8, "", "applica"),
    "deriva": ("6FD8C6", "0C7F6D", 1.8, "", "deriva da"), "caso": ("A99BFF", "6350DF", 1.6, "", "caso di"),
    "esempio": ("9AD66C", "367A1E", 1.5, "3 4", "esempio di"), "contraddice": ("FF8080", "D33A3A", 2.2, "4 3", "contraddice"),
    "vedi": ("7E8698", "6B7384", 1.2, "2 4", "vedi anche"),
}


def tokens_css():
    d = "".join(f"--k-{k}:#{v[0]};" for k, v in KINDS.items()) + "".join(f"--r-{k}:#{v[0]};" for k, v in RELS.items())
    l = "".join(f"--k-{k}:#{v[1]};" for k, v in KINDS.items()) + "".join(f"--r-{k}:#{v[1]};" for k, v in RELS.items())
    soft = "".join(f"--k-{k}-soft:color-mix(in srgb,var(--k-{k}) var(--soft),transparent);" for k in KINDS)
    kd = "".join(f".kd-{k}{{--kc:var(--k-{k});--kcs:var(--k-{k}-soft)}}" for k in KINDS)
    rl = "".join(f".rl-{k}{{--rc:var(--r-{k})}}" for k in RELS)
    return (f"/* estensione athena-vault: tipi (--k-*) e relazioni (--r-*), piano-agy.md §2.2-2.3 */\n"
            f":root{{{d}{soft}}}\n:root[data-theme=light]{{{l}}}\n{kd}{rl}\n")


EXTRA = {
    "list-tree": '<path d="M21 12h-8"/><path d="M21 6H8"/><path d="M21 18h-8"/><path d="M3 6v4c0 1.1.9 2 2 2h3"/><path d="M3 10v6c0 1.1.9 2 2 2h3"/>',
    "book-a": '<path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/><path d="m8 13 4-7 4 7"/><path d="M9.1 11h5.7"/>',
    "git-fork": '<circle cx="12" cy="18" r="3"/><circle cx="6" cy="6" r="3"/><circle cx="18" cy="6" r="3"/><path d="M18 9v2c0 .6-.4 1-1 1H7c-.6 0-1-.4-1-1V9"/><path d="M12 12v3"/>',
    "git-commit-horizontal": '<circle cx="12" cy="12" r="3"/><line x1="3" x2="9" y1="12" y2="12"/><line x1="15" x2="21" y1="12" y2="12"/>',
    "table-properties": '<path d="M15 3v18"/><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M21 9H3"/><path d="M21 15H3"/>',
    "check-square": '<polyline points="9 11 12 14 22 4"/><path d="M21 12v7a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11"/>',
    "orbit": '<circle cx="12" cy="12" r="3"/><circle cx="19" cy="5" r="2"/><circle cx="5" cy="19" r="2"/><path d="M10.4 21.9a10 10 0 0 0 9.941-15.416"/><path d="M13.5 2.1a10 10 0 0 0-9.841 15.416"/>',
    "layout-dashboard": '<rect width="7" height="9" x="3" y="3" rx="1"/><rect width="7" height="5" x="14" y="3" rx="1"/><rect width="7" height="9" x="14" y="12" rx="1"/><rect width="7" height="5" x="3" y="16" rx="1"/>',
    "compass": '<circle cx="12" cy="12" r="10"/><path d="m16.24 7.76-1.804 5.411a2 2 0 0 1-1.265 1.265L7.76 16.24l1.804-5.411a2 2 0 0 1 1.265-1.265z"/>',
    "folder": '<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>',
    "bookmark": '<path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z"/>',
    "trash-2": '<path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/><path d="M10 11v6"/><path d="M14 11v6"/>',
    "activity": '<path d="M22 12h-2.48a2 2 0 0 0-1.93 1.46l-2.35 8.36a.25.25 0 0 1-.48 0L9.24 2.18a.25.25 0 0 0-.48 0l-2.35 8.36A2 2 0 0 1 4.49 12H2"/>',
    "link": '<path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/>',
    "message-square": '<path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/>',
    "maximize-2": '<path d="M15 3h6v6"/><path d="m21 3-7 7"/><path d="m3 21 7-7"/><path d="M9 21H3v-6"/>',
    "arrow-up-right": '<path d="M7 7h10v10"/><path d="M7 17 17 7"/>',
    "pencil": '<path d="M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z"/>',
    "arrow-down-up": '<path d="m3 16 4 4 4-4"/><path d="M7 20V4"/><path d="m21 8-4-4-4 4"/><path d="M17 4v16"/>',
    "play": '<polygon points="6 3 20 12 6 21 6 3"/>',
    "pause": '<rect width="4" height="16" x="6" y="4"/><rect width="4" height="16" x="14" y="4"/>',
    "skip-back": '<polygon points="19 20 9 12 19 4 19 20"/><line x1="5" x2="5" y1="19" y2="5"/>',
    "rotate-ccw": '<path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/>',
    "menu": '<line x1="4" x2="20" y1="12" y2="12"/><line x1="4" x2="20" y1="6" y2="6"/><line x1="4" x2="20" y1="18" y2="18"/>',
    "orbit-sm": '', "heart-pulse": '',
}


def sprite(extra_names=()):
    syms = {**V2_SYMBOLS, **{k: v for k, v in EXTRA.items() if v}}
    out = "".join(f'<symbol id="i-{k}" viewBox="0 0 24 24">{v}</symbol>' for k, v in syms.items())
    return f'<svg width="0" height="0" style="position:absolute" aria-hidden="true"><defs>{out}</defs></svg>'


def ic(name, cls="i sm", style=""):
    return f'<svg class="{cls}" aria-hidden="true"{f" style={chr(34)}{style}{chr(34)}" if style else ""}><use href="#i-{name}"/></svg>'


def kic(kind, size="sm"):
    return f'<svg class="i {size} ki kd-{kind}" aria-hidden="true"><use href="#i-{KINDS[kind][2]}"/></svg>'


VAULT_CSS = r"""
/* ---------- vault: componenti comuni ---------- */
.page{padding:16px}
.win{position:relative}
.main.nbm{position:relative;padding:12px}
.crumb{min-width:0;white-space:nowrap;overflow:hidden}.crumb>*{flex:none}.crumb b{overflow:hidden;text-overflow:ellipsis;flex:0 1 auto}
.ki{color:var(--kc);flex:none}
.kchip{display:inline-flex;align-items:center;gap:6px;height:24px;padding:0 10px 0 8px;border-radius:999px;background:var(--kcs);color:var(--kc);font:600 12px/1 var(--font);white-space:nowrap;box-shadow:inset 0 0 0 1px color-mix(in srgb,var(--kc) 22%,transparent)}
.kchip .i{width:14px;height:14px}
.math{font-family:"STIX Two Math","Cambria Math","Latin Modern Math",Georgia,"Times New Roman",serif;font-style:normal;font-size:1.08em;white-space:nowrap}
.math i{font-style:italic}.math sub,.math sup{font-size:.68em;line-height:0}
.frac{display:inline-flex;flex-direction:column;vertical-align:middle;text-align:center;margin:0 .12em;line-height:1.15}
.frac>span:first-child{border-bottom:1px solid currentColor;padding:0 .25em .06em}.frac>span:last-child{padding:.08em .25em 0}
.rad{display:inline-flex;align-items:stretch;vertical-align:middle}.rad>b{font-weight:400;margin-right:-1px}.rad>span{border-top:1px solid currentColor;padding:0 .15em;margin-top:.1em}
.brace{display:inline-flex;align-items:center;gap:.25em}.brace>b{font:300 3.2em/.7 "STIX Two Math",Georgia,serif;transform:scaleX(.7)}
.brace>span{display:flex;flex-direction:column;gap:.15em;text-align:left}
.pill{display:inline-flex;align-items:center;gap:6px;height:24px;padding:0 10px;border-radius:999px;background:var(--raised);border:1px solid var(--line);font:500 12px/1 var(--font);color:var(--fg2);white-space:nowrap}
.pill.t::before{content:"#";color:var(--accent);margin-right:-2px}
.pill.dash{background:transparent;border:1px dashed var(--line2);color:var(--fg3)}
.pill.mono{font-family:var(--mono);font-size:11.5px}
.pill.cas{background:color-mix(in srgb,var(--ok) var(--soft),transparent);color:var(--ok);border-color:transparent;font-weight:600}
.pill.cas .i{width:13px;height:13px}
.pill.gold{background:color-mix(in srgb,var(--gold) var(--soft),transparent);color:var(--gold);border-color:transparent;font-weight:600}
.pill.warn{background:color-mix(in srgb,var(--warn) var(--soft),transparent);color:var(--warn);border-color:transparent;font-weight:600}
.btn.s{height:28px;padding:0 11px;font-size:12.5px;gap:6px}.btn.s .i{width:14px;height:14px}
.btn.xs{height:24px;padding:0 9px;font-size:12px;gap:5px}.btn.xs .i{width:13px;height:13px}
.btn.dash{background:transparent;border-style:dashed;color:var(--fg2)}
.btn.acc{background:var(--accent-soft);color:var(--accent);border-color:transparent}
.ibtn.s{width:28px;height:28px}
/* riga relazione: pillola in tinta + campione del tratto (continuo, spesso, tratteggiato calcolato) */
.rel{display:inline-flex;align-items:center;gap:5px;height:20px;padding:0 8px 0 6px;border-radius:999px;font:500 11px/1 var(--mono);color:var(--rc);background:color-mix(in srgb,var(--rc) var(--soft),transparent);white-space:nowrap}
.rel svg{width:16px;height:6px;flex:none;overflow:visible}
.rel svg line{stroke:var(--rc);stroke-width:1.6}
.rel.cmp svg line{stroke-dasharray:3 2}
/* albero */
.p-tree{width:240px;flex:none;background:var(--bg)}
.tree-h{display:flex;gap:6px;align-items:center;height:44px;padding:8px 10px;flex:none;border-bottom:1px solid var(--line)}
.tfilter{flex:1;min-width:0;display:flex;align-items:center;gap:6px;height:28px;padding:0 6px 0 8px;border-radius:var(--r-xs);background:var(--raised);border:1px solid var(--line);color:var(--fg3);font:var(--small);white-space:nowrap;overflow:hidden}
.tfilter .i{width:14px;height:14px;flex:none}.tfilter span{flex:1;overflow:hidden;text-overflow:ellipsis}
.tfilter kbd{padding:2px 5px}
.tree{flex:1;min-height:0;overflow:auto;padding:6px 6px 8px}
.tsec{display:flex;align-items:center;gap:7px;height:28px;padding:0 8px 0 6px;color:var(--fg2);font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;margin-top:4px}
.tsec .dot{width:8px;height:8px;border-radius:50%;background:var(--c);flex:none}
.tsec .ct,.tr .ct{margin-left:auto;font:400 11.5px/1 var(--mono);color:var(--fg3);text-transform:none;letter-spacing:0;font-variant-numeric:tabular-nums}
.tsec .chv,.tr .chv{width:12px;height:12px;color:var(--fg3);flex:none}
.tr{position:relative;display:flex;align-items:center;gap:6px;height:28px;padding:0 8px 0 calc(6px + var(--d)*14px);border-radius:var(--r-xs);color:var(--fg2);font:var(--small);white-space:nowrap;cursor:default;transition:background var(--d-fast),color var(--d-fast)}
.tr::before{content:"";position:absolute;left:12px;top:0;bottom:0;width:calc(var(--d)*14px - 7px);background:repeating-linear-gradient(90deg,var(--line) 0 1px,transparent 1px 14px)}
.tr:hover{background:var(--hover);color:var(--fg)}
.tr .lb{flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis}
.tr .i{width:15px;height:15px;flex:none}
.tr.sel{background:var(--accent-soft);color:var(--fg);font-weight:500;box-shadow:inset 2.5px 0 0 var(--accent)}
.tr .wd{width:6px;height:6px;border-radius:50%;background:var(--warn);flex:none;margin-left:auto}
.mr{width:14px;height:14px;flex:none;margin-left:auto;transform:rotate(-90deg)}.mr circle{fill:none;stroke-width:2.2}.mr .b{stroke:var(--line2)}.mr .f{stroke:var(--s1);stroke-linecap:round}
.tree-f{border-top:1px solid var(--line);padding:6px 8px;flex:none}
.tree-f .tr{padding-left:8px}.tree-f .tr::before{display:none}
.rbd2{margin-left:auto;font:600 11px/1 var(--font);font-variant-numeric:tabular-nums;padding:3px 7px;border-radius:99px;background:color-mix(in srgb,var(--warn) 16%,transparent);color:var(--warn)}
/* barra oggetto e foglio */
.p-doc{flex:1;min-width:0}
.obar{display:flex;align-items:center;gap:10px;height:44px;padding:0 10px 0 14px;border-bottom:1px solid var(--line);flex:none}
.obar .path{font:var(--small);color:var(--fg2);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;min-width:0}
.obar .st{font:var(--small);color:var(--fg3);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;min-width:0}
.obar .sp{flex:1}.obar .acts{display:flex;align-items:center;gap:6px;flex:none}
.dr-btn{display:none}
.sheet{flex:1;min-height:0;overflow:auto}
/* pannello destro */
.p-right{width:340px;flex:none}
.rtabs{display:flex;align-items:center;justify-content:center;height:48px;flex:none;padding:0 10px;border-bottom:1px solid var(--line)}
.rtabs .seg{width:100%}.rtabs .seg button{flex:1;padding:5px 6px;white-space:nowrap;display:inline-flex;gap:6px;align-items:center;justify-content:center}
.rtabs .seg b{font:600 11px/1 var(--mono);color:var(--fg3)}
.rtab{display:none;flex:1;min-height:0;overflow:auto;padding:10px 12px 12px}.rtab.on{display:block}
.rtab.fl.on{display:flex;flex-direction:column;padding:0}
.grp{margin-bottom:10px}
.grp>summary{display:flex;align-items:center;gap:6px;height:26px;list-style:none;cursor:pointer;font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3)}
.grp>summary::-webkit-details-marker{display:none}
.grp>summary .i{width:12px;height:12px;transition:transform var(--d-fast)}.grp:not([open])>summary .i{transform:rotate(-90deg)}
.grp>summary b{margin-left:auto;font:500 11.5px/1 var(--mono);color:var(--fg3);letter-spacing:0}
.grp.cmp{border:1px dashed color-mix(in srgb,var(--gold) 45%,transparent);border-radius:var(--r-md);padding:2px 8px 8px;background:color-mix(in srgb,var(--gold) 4%,transparent)}
.grp.cmp>summary{color:var(--gold)}
.lc{background:var(--raised);border:1px solid var(--line);border-radius:var(--r-md);padding:9px 11px;margin-bottom:6px;display:flex;flex-direction:column;gap:5px;min-width:0;transition:border-color var(--d-fast)}
.lc:hover{border-color:var(--line2)}
.lc .l1{display:flex;align-items:center;gap:7px;min-width:0}
.lc .l1 .tt{flex:1;min-width:0;font:600 13px/1.3 var(--font);color:var(--fg);overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.lc .l1 .i{width:15px;height:15px}
.lc .ctx{font:400 12.5px/17px var(--font);color:var(--fg2);display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden}
.lc .ctx mark{background:var(--accent-soft);color:var(--accent);border-radius:4px;padding:0 3px}
.lc .proof{font:400 11.5px/16px var(--mono);color:var(--fg2)}
.lc .proof b{color:var(--gold);font-weight:600}
.lc.ghost{border-style:dashed;background:transparent}
.lc.cmpc{background:var(--surface)}
.lc .ln{display:flex;align-items:center;gap:8px}
.ex{border:1px solid var(--line);border-radius:var(--r-lg);background:var(--bg)}
.ns{font:var(--small);color:var(--fg3)}
.scrim{display:none;position:absolute;inset:0;background:#090B108C;z-index:20}
:root[data-theme=light] .scrim{background:#DCE1EA8C}
@media (max-width:900px){
 .tb-brand b{display:none}
 .main.nbm{padding:12px;overflow:hidden}
 .p-tree,.p-right{position:absolute;top:12px;bottom:12px;z-index:30;box-shadow:var(--sh-float);transition:transform var(--d-slow) var(--spring)}
 .p-tree{left:12px;width:280px;transform:translateX(calc(-100% - 24px));background:var(--surface)}
 .p-right{right:12px;width:320px;transform:translateX(calc(100% + 24px))}
 .d-tree .p-tree,.d-right .p-right{transform:none}
 .d-tree .scrim,.d-right .scrim{display:block}
 .dr-btn{display:inline-flex}
 .obar .st,.obar .hide-s{display:none}
}
.still *,.still *::before,.still *::after{animation:none!important;transition:none!important}
"""

HEAD = """<!doctype html>
<html lang="it" data-theme="dark">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title}</title>
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Geist:wght@400;500;600;700&family=Geist+Mono:wght@400;500;600&display=swap">
<style>
/* Tavola athena-vault generata da gen/{gen}. Token e guscio: athena-v2/studio-v3.html (linguaggio v2), più --k-* e --r-* del piano. */
"""

RAIL = guscio.rail()


def titlebar(crumbs):
    parts = []
    for n, c in enumerate(crumbs):
        last = n == len(crumbs) - 1
        parts.append(f"<b>{c}</b>" if last else f'<a href="#">{c}</a>')
    cr = f'<svg class="i sm" aria-hidden="true"><use href="#i-chevron-right"/></svg>'.join(parts)
    return (f'<div class="titlebar"><div class="tb-brand"><div class="owl">{ic("sparkles")}</div><b>Athena</b></div>'
            f'<div class="tb-nav"><button class="ibtn" id="back" aria-label="Indietro (Alt+←)">{ic("arrow-left", "i")}</button>'
            f'<button class="ibtn" id="fwd" aria-label="Avanti (Alt+→)">{ic("arrow-right", "i")}</button></div>'
            f'<div class="crumb" id="crumb">{cr}</div>'
            f'<div class="tb-right">{guscio.hbd()}'
            f'<button class="srch" aria-label="Cerca">{ic("search", "i")}<span>Cerca o apri…</span><kbd>Ctrl K</kbd></button>'
            f'<button class="ibtn" id="theme" aria-label="Tema scuro o chiaro">{ic("moon", "i").replace("<use ", "<use id=\"ti\" ")}</button>'
            f'<div class="avatar" title="Marco Rossi">MR</div></div></div>')


def page(title, gen, css, crumbs, main, js):
    return (HEAD.format(title=title, gen=gen) + V2_CSS + "\n" + tokens_css() + VAULT_CSS + guscio.RAIL_CSS + css + "\n</style></head>\n<body>\n"
            + sprite() + '\n<div class="page"><div class="win">\n ' + titlebar(crumbs)
            + f'\n <div class="body">{RAIL}\n <main class="main nbm" id="main">{main}<div class="scrim" id="scrim"></div></main></div></div></div>\n'
            + "<script>\n(()=>{\nconst $=(s,r=document)=>r.querySelector(s),$$=(s,r=document)=>[...r.querySelectorAll(s)];\n"
            "const root=document.documentElement,h=location.hash;\n"
            "function setTheme(t){root.dataset.theme=t;$('#ti').setAttribute('href',t==='light'?'#i-sun':'#i-moon')}\n"
            "$('#theme').onclick=()=>setTheme(root.dataset.theme==='light'?'dark':'light');\n"
            "$('#back').onclick=()=>history.back();$('#fwd').onclick=()=>history.forward();\n"
            "if(h.includes('fermo'))root.classList.add('still');\nif(h.includes('chiaro'))setTheme('light');\n"
            "const main=$('#main');\n"
            "const drawer=(c,on)=>{main.classList.remove('d-tree','d-right');if(on)main.classList.add(c)};\n"
            "$$('[data-drawer]').forEach(b=>b.onclick=()=>drawer(b.dataset.drawer,!main.classList.contains(b.dataset.drawer)));\n"
            "$('#scrim').onclick=()=>drawer('',false);\n"
            "if(h.includes('cassetto-albero'))drawer('d-tree',true);\nif(h.includes('cassetto-destro'))drawer('d-right',true);\n"
            + js + "\n})();\n</script>\n</body></html>\n")


# ---------- albero ----------
def ring(p):
    c = 2 * math.pi * 5.5
    return f'<svg class="mr" viewBox="0 0 14 14" title="Padronanza {p}%"><circle class="b" cx="7" cy="7" r="5.5"/><circle class="f" cx="7" cy="7" r="5.5" stroke-dasharray="{c:.1f}" stroke-dashoffset="{c*(1-p/100):.1f}"/></svg>'


def row(d, kind, label, trail="", cls="", attrs="", folder=None):
    chv = ""
    if folder is not None:
        chv = ic("chevron-down" if folder else "chevron-right", "i chv")
    else:
        chv = '<span class="chv"></span>'
    icon = ic("folder", "i", "color:var(--fg3)") if kind == "folder" else kic(kind)
    return f'<div class="tr {cls}" style="--d:{d}" title="{label}" {attrs}>{chv}{icon}<span class="lb">{label}</span>{trail}</div>'


def section(c, label, n, open_=True):
    return f'<div class="tsec" style="--c:var({c})">{ic("chevron-down" if open_ else "chevron-right", "i chv")}<span class="dot"></span>{label}<span class="ct">{n}</span></div>'


# ---------- forme dei nodi del grafo (piano §2.2) ----------
def node(kind, x, y, r=9, extra=""):
    k = f"var(--k-{kind})"
    s = f'fill="{k}" stroke="var(--bg)" stroke-width="1.5" {extra}'
    p = lambda pts: " ".join(f"{a:.1f},{b:.1f}" for a, b in pts)
    if kind in ("nota",):
        return f'<circle cx="{x}" cy="{y}" r="{r}" {s}/>'
    if kind == "schema":
        return f'<rect x="{x-r*.9}" y="{y-r*.9}" width="{r*1.8}" height="{r*1.8}" rx="{r*.3}" {s}/>'
    if kind == "glossario":
        return f'<polygon points="{p([(x+r*math.cos(math.pi/8+i*math.pi/4), y+r*math.sin(math.pi/8+i*math.pi/4)) for i in range(8)])}" {s}/>'
    if kind == "svolti":
        return f'<polygon points="{p([(x-r*.9,y-r),(x+r*.9,y-r),(x+r*.9,y+r*.1),(x,y+r*1.1),(x-r*.9,y+r*.1)])}" {s}/>'
    if kind == "errori":
        return f'<polygon points="{p([(x,y-r*1.05),(x+r*1.05,y+r*.8),(x-r*1.05,y+r*.8)])}" stroke-linejoin="round" {s}/>'
    if kind == "mappa":
        return f'<polygon points="{p([(x,y-r*1.15),(x+r*1.15,y),(x,y+r*1.15),(x-r*1.15,y)])}" {s}/>'
    if kind == "tempo":
        return f'<rect x="{x-r*1.2}" y="{y-r*.65}" width="{r*2.4}" height="{r*1.3}" rx="{r*.65}" {s}/>'
    if kind == "formulario":
        return f'<g><rect x="{x-r*1.15}" y="{y-r*.8}" width="{r*2.3}" height="{r*1.6}" rx="2" {s}/><line x1="{x-r*.7}" x2="{x-r*.7}" y1="{y-r*.8}" y2="{y+r*.8}" stroke="var(--bg)" stroke-width="1.3"/></g>'
    if kind == "esercizio":
        return f'<polygon points="{p([(x+r*.95*math.cos(math.pi/2+i*math.pi/3), y+r*1.1*math.sin(math.pi/2+i*math.pi/3)) for i in range(6)])}" {s}/>'
    if kind == "grafico":
        return (f'<g><rect x="{x-r*.95}" y="{y-r*.95}" width="{r*1.9}" height="{r*1.9}" rx="{r*.3}" {s}/>'
                f'<path d="M{x-r*.5} {y}H{x+r*.5}M{x} {y-r*.5}V{y+r*.5}" stroke="var(--bg)" stroke-width="1.3"/></g>')
    if kind == "sim":
        return f'<polygon points="{p([(x-r*1.15,y),(x-r*.58,y-r*.95),(x+r*.58,y-r*.95),(x+r*1.15,y),(x+r*.58,y+r*.95),(x-r*.58,y+r*.95)])}" {s}/>'
    if kind == "eq":
        return (f'<g><circle cx="{x}" cy="{y}" r="{r*1.1}" {s}/><circle cx="{x}" cy="{y}" r="{r*.68}" fill="var(--bg)"/>'
                f'<circle cx="{x}" cy="{y}" r="{r*.38}" fill="{k}"/></g>')
    if kind == "disegno":
        return f'<path d="M{x-r*.9} {y-r*.9}h{r*1.1}a{r*.9} {r*.9} 0 0 1 {r*.9} {r*.9}v{r*.9}h-{r*1.1}a{r*.9} {r*.9} 0 0 1 -{r*.9} -{r*.9}z" {s}/>'
    if kind == "lavagna":
        return f'<rect x="{x-r*1.15}" y="{y-r*.85}" width="{r*2.3}" height="{r*1.7}" rx="2" {s}/>'
    if kind == "vista":
        return f'<polygon points="{p([(x-r*1.15,y),(x,y-r*.8),(x+r*1.15,y),(x,y+r*.8)])}" {s}/>'
    if kind == "concetto":
        return f'<circle cx="{x}" cy="{y}" r="{r}" fill="var(--bg)" stroke="{k}" stroke-width="2"/>'
    if kind == "fonte":
        return f'<polygon points="{p([(x-r*.8,y-r),(x+r*.8,y-r),(x+r*.8,y+r),(x,y+r*.55),(x-r*.8,y+r)])}" {s}/>'
    if kind == "fantasma":
        return f'<circle cx="{x}" cy="{y}" r="{r}" fill="none" stroke="{k}" stroke-width="1.5" stroke-dasharray="3 3" opacity=".85"/>'
    return f'<circle cx="{x}" cy="{y}" r="{r}" {s}/>'


def edge(x1, y1, x2, y2, rel, origin="written", r_t=10, r_s=10, op=.8):
    """Arco tipizzato: tratto per origine (calcolato = 6 4 con pallino), punta per relazione (piano §2.3)."""
    dx, dy = x2 - x1, y2 - y1
    L = math.hypot(dx, dy) or 1
    ux, uy = dx / L, dy / L
    sx, sy, ex, ey = x1 + ux * r_s, y1 + uy * r_s, x2 - ux * (r_t + 2), y2 - uy * (r_t + 2)
    col, w, dash = f"var(--r-{rel})", RELS[rel][2], RELS[rel][3]
    if origin == "computed":
        dash, col = "6 4", "var(--r-applica)" if rel == "applica" else col
    if origin == "structural":
        w = 2.0
    da = f' stroke-dasharray="{dash}"' if dash else ""
    cap = ' stroke-linecap="round"' if rel in ("esempio", "vedi") else ""
    out = f'<line x1="{sx:.1f}" y1="{sy:.1f}" x2="{ex:.1f}" y2="{ey:.1f}" stroke="{col}" stroke-width="{w}"{da}{cap} opacity="{op}"/>'
    px, py = -uy, ux

    def tri(bx, by, sz, wd, fill=True, bg=False):
        pts = f"{bx+ux*sz:.1f},{by+uy*sz:.1f} {bx+px*wd:.1f},{by+py*wd:.1f} {bx-px*wd:.1f},{by-py*wd:.1f}"
        f = col if fill else "var(--bg)"
        return f'<polygon points="{pts}" fill="{f}" stroke="{col}" stroke-width="1.2" stroke-linejoin="round"/>'

    def vee(bx, by, sz, wd):
        return (f'<path d="M{bx-ux*sz+px*wd:.1f} {by-uy*sz+py*wd:.1f}L{bx:.1f} {by:.1f}L{bx-ux*sz-px*wd:.1f} {by-uy*sz-py*wd:.1f}" '
                f'fill="none" stroke="{col}" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/>')
    if rel == "cita":
        out += vee(ex + ux * 2, ey + uy * 2, 6, 3.2)
    elif rel == "incorpora":
        out += tri(ex - ux * 5, ey - uy * 5, 9, 3.6)
        out += f'<polygon points="{sx:.1f},{sy:.1f} {sx+ux*4+px*3:.1f},{sy+uy*4+py*3:.1f} {sx+ux*8:.1f},{sy+uy*8:.1f} {sx+ux*4-px*3:.1f},{sy+uy*4-py*3:.1f}" fill="{col}"/>'
    elif rel == "richiede":
        out += tri(ex - ux * 6, ey - uy * 6, 9, 3.8)
        out += f'<line x1="{ex+ux*4+px*4:.1f}" y1="{ey+uy*4+py*4:.1f}" x2="{ex+ux*4-px*4:.1f}" y2="{ey+uy*4-py*4:.1f}" stroke="{col}" stroke-width="2"/>'
    elif rel == "applica":
        out += tri(ex - ux * 5, ey - uy * 5, 8, 3)
    elif rel == "deriva":
        out += tri(ex - ux * 9, ey - uy * 9, 6, 3) + tri(ex - ux * 3, ey - uy * 3, 6, 3)
    elif rel == "caso":
        out += tri(ex - ux * 6, ey - uy * 6, 8, 3.6, fill=False)
    elif rel == "esempio":
        out += f'<circle cx="{ex+ux*1:.1f}" cy="{ey+uy*1:.1f}" r="3" fill="{col}"/>'
    elif rel == "contraddice":
        out += vee(ex + ux * 2, ey + uy * 2, 6, 3.2) + vee(sx - ux * 0, sy - uy * 0, -6, 3.2)
        mx, my = (sx + ex) / 2, (sy + ey) / 2
        out += f'<path d="M{mx-3:.1f} {my-3:.1f}l6 6m0-6l-6 6" stroke="{col}" stroke-width="1.6" stroke-linecap="round"/>'
    if origin == "computed":
        mx, my = (sx + ex) / 2, (sy + ey) / 2
        out += f'<circle cx="{mx:.1f}" cy="{my:.1f}" r="2.5" fill="var(--gold)"/>'
    return out


def rel_chip(rel, origin="written"):
    dash = ' class="cmp"' if origin == "computed" else ""
    sw = f'<svg viewBox="0 0 16 6"><line x1="0" y1="3" x2="16" y2="3"/></svg>'
    return f'<span class="rel rl-{rel}{" cmp" if origin == "computed" else ""}">{sw}{RELS[rel][4]}</span>'


def write(name, html):
    p = pathlib.Path(__file__).resolve().parents[1] / name
    p.write_text(html)
    print("scritto", p, len(html))
