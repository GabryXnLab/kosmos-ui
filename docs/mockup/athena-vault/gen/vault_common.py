"""Parti comuni delle tavole 5 e 6 del vault (guscio v2, token --k-*/--r-*, albero, formule).
Il CSS e i token base sono letti da ../athena-v2/studio-v3.html, per restare identici al linguaggio approvato."""
import re, html, pathlib
import guscio

HERE = pathlib.Path(__file__).resolve().parent
V2 = (HERE.parent.parent / "athena-v2" / "studio-v3.html").read_text().split("\n")
V2_CSS = "\n".join(V2[0:160]).replace("<title>Athena v2 · Studio v3</title>", "<title>{TITLE}</title>")
V2_SPRITE = "\n".join(V2[375:430])

# ---- token dei tipi (--k-*) e delle relazioni (--r-*): piano-agy.md §2.2 e §2.3 ----
KINDS = {  # chiave: (etichetta, scuro, chiaro, icona)
    "nota": ("Nota", "#86B8FF", "#2F6BDB", "file-text"),
    "schema": ("Schema", "#6FD8C6", "#0C7F6D", "list-tree"),
    "glossario": ("Glossario", "#A99BFF", "#6350DF", "book-a"),
    "svolti": ("Esercizi svolti", "#9AD66C", "#367A1E", "list-checks"),
    "errori": ("Errori miei", "#FF8DA1", "#CF365A", "triangle-alert"),
    "mappa": ("Mappa", "#E596DA", "#B03E97", "git-fork"),
    "tempo": ("Linea del tempo", "#F2B65A", "#B9740B", "git-commit-horizontal"),
    "formulario": ("Formulario", "#E2BC63", "#966C10", "table-properties"),
    "esercizio": ("Esercizio", "#5DD6A2", "#14935F", "square-check"),
    "grafico": ("Grafico", "#38D9FF", "#0E7490", "line-chart"),
    "sim": ("Simulazione", "#FF9F70", "#C8501A", "orbit"),
    "eq": ("Equazione", "#F0C975", "#8F6408", "sigma"),
    "disegno": ("Disegno", "#D4A5FF", "#7E3AF2", "pen-line"),
    "lavagna": ("Lavagna", "#7CC4FF", "#1D58C8", "layout-dashboard"),
    "vista": ("Vista", "#A7AEBD", "#4B5465", "sliders-horizontal"),
    "concetto": ("Concetto", "#6FD8C6", "#0C7F6D", "compass"),
    "fonte": ("Fonte", "#E2BC63", "#A87A16", "book-open"),
    "fantasma": ("Fantasma", "#7E8698", "#6B7384", "file-question"),
}
RELS = {  # chiave: (etichetta attiva, scuro, chiaro, spessore)
    "cita": ("cita", "#A7AEBD", "#4B5465", 1.4),
    "incorpora": ("incorpora", "#86B8FF", "#2F6BDB", 2.0),
    "richiede": ("richiede", "#FF9F70", "#C8501A", 2.2),
    "applica": ("applica", "#E2BC63", "#966C10", 1.8),
    "deriva": ("deriva-da", "#6FD8C6", "#0C7F6D", 1.8),
    "caso": ("caso-di", "#A99BFF", "#6350DF", 1.6),
    "esempio": ("esempio-di", "#9AD66C", "#367A1E", 1.5),
    "contraddice": ("contraddice", "#FF8080", "#D33A3A", 2.2),
    "vedi": ("vedi", "#7E8698", "#6B7384", 1.2),
}

def token_css():
    d = ":root{" + "".join(f"--k-{k}:{v[1]};--k-{k}-soft:color-mix(in srgb,var(--k-{k}) var(--soft),transparent);" for k, v in KINDS.items())
    d += "".join(f"--r-{k}:{v[1]};" for k, v in RELS.items()) + "}"
    l = ":root[data-theme=light]{" + "".join(f"--k-{k}:{v[2]};" for k, v in KINDS.items())
    l += "".join(f"--r-{k}:{v[2]};" for k, v in RELS.items()) + "--scrim:#DCE1EA8C}"
    return d + "\n" + l + "\n:root{--scrim:#090B108C}"

# ---- icone: simboli di v2 più quelli propri (Lucide, tratto 1,75) ----
EXTRA = {**guscio.SYM, 
 "file-text": '<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M10 9H8"/><path d="M16 13H8"/><path d="M16 17H8"/>',
 "list-tree": '<path d="M21 12h-8"/><path d="M21 6H8"/><path d="M21 18h-8"/><path d="M3 6v4c0 1.1.9 2 2 2h3"/><path d="M3 10v6c0 1.1.9 2 2 2h3"/>',
 "book-a": '<path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/><path d="m8 13 4-7 4 7"/><path d="M9.1 11h5.7"/>',
 "list-checks": '<path d="m3 17 2 2 4-4"/><path d="m3 7 2 2 4-4"/><path d="M13 6h8"/><path d="M13 12h8"/><path d="M13 18h8"/>',
 "triangle-alert": '<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"/><path d="M12 9v4"/><path d="M12 17h.01"/>',
 "git-fork": '<circle cx="12" cy="18" r="3"/><circle cx="6" cy="6" r="3"/><circle cx="18" cy="6" r="3"/><path d="M18 9v2c0 .6-.4 1-1 1H7c-.6 0-1-.4-1-1V9"/><path d="M12 12v3"/>',
 "git-commit-horizontal": '<circle cx="12" cy="12" r="3"/><path d="M3 12h6"/><path d="M15 12h6"/>',
 "table-properties": '<path d="M15 3v18"/><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M21 9H3"/><path d="M21 15H3"/>',
 "square-check": '<rect width="18" height="18" x="3" y="3" rx="2"/><path d="m9 12 2 2 4-4"/>',
 "line-chart": '<path d="M3 3v18h18"/><path d="m19 9-5 5-4-4-3 3"/>',
 "orbit": '<circle cx="12" cy="12" r="3"/><circle cx="19" cy="5" r="2"/><circle cx="5" cy="19" r="2"/><path d="M10.4 21.9a10 10 0 0 0 9.941-15.416"/><path d="M13.5 2.1a10 10 0 0 0-9.841 15.416"/>',
 "sigma": '<path d="M18 7V5a1 1 0 0 0-1-1H6.5a.5.5 0 0 0-.4.8l4.5 6a2 2 0 0 1 0 2.4l-4.5 6a.5.5 0 0 0 .4.8H17a1 1 0 0 0 1-1v-2"/>',
 "pen-line": '<path d="M12 20h9"/><path d="M16.376 3.622a1 1 0 0 1 3.002 3.002L7.368 18.635a2 2 0 0 1-.855.506l-2.872.838a.5.5 0 0 1-.62-.62l.838-2.872a2 2 0 0 1 .506-.854z"/>',
 "layout-dashboard": '<rect width="7" height="9" x="3" y="3" rx="1"/><rect width="7" height="5" x="14" y="3" rx="1"/><rect width="7" height="9" x="14" y="12" rx="1"/><rect width="7" height="5" x="3" y="16" rx="1"/>',
 "sliders-horizontal": '<path d="M21 4h-7"/><path d="M10 4H3"/><path d="M21 12h-9"/><path d="M8 12H3"/><path d="M21 20h-5"/><path d="M12 20H3"/><path d="M14 2v4"/><path d="M8 10v4"/><path d="M16 18v4"/>',
 "compass": '<circle cx="12" cy="12" r="10"/><path d="m16.24 7.76-1.804 5.411a2 2 0 0 1-1.265 1.265L7.76 16.24l1.804-5.411a2 2 0 0 1 1.265-1.265z"/>',
 "book-open": '<path d="M12 7v14"/><path d="M3 18a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h5a4 4 0 0 1 4 4 4 4 0 0 1 4-4h5a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-6a3 3 0 0 0-3 3 3 3 0 0 0-3-3z"/>',
 "file-question": '<path d="M12 17h.01"/><path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M9.1 9a3 3 0 0 1 5.82 1c0 2-3 3-3 3"/>',
 "folder": '<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>',
 "play": '<polygon points="6 3 20 12 6 21 6 3"/>',
 "git-merge": '<circle cx="18" cy="18" r="3"/><circle cx="6" cy="6" r="3"/><path d="M6 21V9a9 9 0 0 0 9 9"/>',
 "message-square": '<path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/>',
 "mouse-pointer-2": '<path d="M4.037 4.688a.495.495 0 0 1 .651-.651l16 6.5a.5.5 0 0 1-.063.947l-6.124 1.58a2 2 0 0 0-1.438 1.435l-1.579 6.126a.5.5 0 0 1-.947.063z"/>',
 "square-dashed": '<path d="M5 3a2 2 0 0 0-2 2"/><path d="M19 3a2 2 0 0 1 2 2"/><path d="M21 19a2 2 0 0 1-2 2"/><path d="M5 21a2 2 0 0 1-2-2"/><path d="M9 3h1"/><path d="M9 21h1"/><path d="M14 3h1"/><path d="M14 21h1"/><path d="M3 9v1"/><path d="M21 9v1"/><path d="M3 14v1"/><path d="M21 14v1"/>',
 "sticky-note": '<path d="M15.5 3H5a2 2 0 0 0-2 2v14c0 1.1.9 2 2 2h14a2 2 0 0 0 2-2V8.5L15.5 3Z"/><path d="M15 3v6h6"/>',
 "arrow-up-right": '<path d="M7 7h10v10"/><path d="M7 17 17 7"/>',
 "layout-grid": '<rect width="7" height="7" x="3" y="3" rx="1"/><rect width="7" height="7" x="14" y="3" rx="1"/><rect width="7" height="7" x="14" y="14" rx="1"/><rect width="7" height="7" x="3" y="14" rx="1"/>',
 "columns-3": '<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/><path d="M15 3v18"/>',
 "clock": '<circle cx="12" cy="12" r="10"/><path d="M12 6v6l4 2"/>',
 "minus": '<path d="M5 12h14"/>',
 "scan": '<path d="M3 7V5a2 2 0 0 1 2-2h2"/><path d="M17 3h2a2 2 0 0 1 2 2v2"/><path d="M21 17v2a2 2 0 0 1-2 2h-2"/><path d="M7 21H5a2 2 0 0 1-2-2v-2"/>',
 "menu": '<path d="M4 12h16"/><path d="M4 6h16"/><path d="M4 18h16"/>',
 "chevrons-up-down": '<path d="m7 15 5 5 5-5"/><path d="m7 9 5-5 5 5"/>',
 "puzzle": '<path d="M15.39 4.39a1 1 0 0 0 1.68-.474 2.5 2.5 0 1 1 3.014 3.015 1 1 0 0 0-.474 1.68l1.683 1.682a2.414 2.414 0 0 1 0 3.414L19.61 15.39a1 1 0 0 1-1.68-.474 2.5 2.5 0 1 0-3.014 3.015 1 1 0 0 1 .474 1.68l-1.683 1.682a2.414 2.414 0 0 1-3.414 0L8.61 19.61a1 1 0 0 0-1.68.474 2.5 2.5 0 1 1-3.014-3.015 1 1 0 0 0 .474-1.68l-1.683-1.682a2.414 2.414 0 0 1 0-3.414L4.39 8.61a1 1 0 0 1 1.68.474 2.5 2.5 0 1 0 3.014-3.015 1 1 0 0 1-.474-1.68l1.683-1.682a2.414 2.414 0 0 1 3.414 0z"/>',
 "trash": '<path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/>',
 "link": '<path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/>',
 "flask": '<path d="M10 2v7.527a2 2 0 0 1-.211.896L4.72 20.55a1 1 0 0 0 .9 1.45h12.76a1 1 0 0 0 .9-1.45l-5.069-10.127A2 2 0 0 1 14 9.527V2"/><path d="M8.5 2h7"/><path d="M7 16h10"/>',
}

def sprite():
    keep = [s for s in V2_SPRITE.split("\n") if s.startswith("<symbol")]
    have = {re.search(r'id="i-([^"]+)"', s).group(1) for s in keep}
    out = "\n".join(keep)
    for k, v in EXTRA.items():
        if k not in have:
            out += f'\n<symbol id="i-{k}" viewBox="0 0 24 24">{v}</symbol>'
    return '<svg width="0" height="0" style="position:absolute" aria-hidden="true"><defs>\n' + out + "\n</defs></svg>"

def ic(name, cls="i sm", style=""):
    st = f' style="{style}"' if style else ""
    return f'<svg class="{cls}" aria-hidden="true"{st}><use href="#i-{name}"/></svg>'

def kind_icon(k, cls="i sm"):
    return ic(KINDS[k][3], cls, f"color:var(--k-{k})")

def kchip(k, text=None):
    return f'<span class="kc" style="--c:var(--k-{k})">{ic(KINDS[k][3], "i sm")}{text or KINDS[k][0]}</span>'

# ---- formule: mini-markup -> HTML (variabili in corsivo serif, pedici, apici, frazioni F(n;d), radici R(x)) ----
FUNCS = ("arcsin", "arccos", "arctan", "sin", "cos", "tan", "max")
TOK = re.compile(r"\^(\{[^}]*\}|\w)|(" + "|".join(FUNCS) + r")|([A-Za-zθωαΔφ])(?:_(\{[^}]*\}|\w))?|(.)", re.S)
ITSUB = set("xyt")

def _sub(s):
    s = s.strip("{}")
    return f"<sub>{'<i>'+s+'</i>' if s in ITSUB else s}</sub>"

def _plain(s):
    s = s.replace("<=", "≤").replace(">=", "≥").replace("!=", "≠").replace("+-", "±").replace("*", "·")
    out = []
    for m in TOK.finditer(s):
        sup, fn, var, sb, other = m.groups()
        if sup: out.append(f"<sup>{sup.strip('{}')}</sup>")
        elif fn: out.append(fn)
        elif var:
            sym = f"{var}_{sb.strip('{}')}" if sb else var
            v = var if var == "Δ" else f"<i>{var}</i>"
            out.append(f'<span class="vs" data-sym="{sym}">{v}{_sub(sb) if sb else ""}</span>' if var != "Δ" else v + (_sub(sb) if sb else ""))
        else:
            c = other
            out.append("−" if c == "-" else html.escape(c))
    return "".join(out)

def _match(s, i):
    d = 0
    for j in range(i, len(s)):
        if s[j] == "(": d += 1
        elif s[j] == ")":
            d -= 1
            if d == 0: return j
    raise ValueError(s)

def m(s):
    out, i, buf = [], 0, ""
    while i < len(s):
        if s[i] in "FR" and s[i + 1:i + 2] == "(" and (i == 0 or not s[i - 1].isalpha()):
            j = _match(s, i + 1)
            inner = s[i + 2:j]
            if s[i] == "F":
                depth, cut = 0, None
                for k, c in enumerate(inner):
                    if c == "(": depth += 1
                    elif c == ")": depth -= 1
                    elif c == ";" and depth == 0: cut = k; break
                n, d = inner[:cut], inner[cut + 1:]
                frag = f'<span class="fr"><span>{m(n)}</span><span>{m(d)}</span></span>'
            else:
                frag = f'<span class="rt">√<span class="rr">{m(inner)}</span></span>'
            out.append(_plain(buf)); buf = ""; out.append(frag); i = j + 1
        else:
            buf += s[i]; i += 1
    out.append(_plain(buf))
    return "".join(out)

def M(s):
    return f'<span class="math">{m(s)}</span>'

MATH_CSS = """
.math{font-family:"STIX Two Math","Cambria Math","Latin Modern Math",Georgia,"Times New Roman",serif;font-style:normal;font-size:1.08em;white-space:nowrap}
.math i{font-style:italic}.math sub{font-size:.68em;vertical-align:-.28em;line-height:0}.math sup{font-size:.68em;vertical-align:.5em;line-height:0}
.fr{display:inline-flex;flex-direction:column;align-items:center;vertical-align:middle;margin:0 .12em;line-height:1.15}
.fr>span:first-child{border-bottom:1px solid currentColor;padding:0 .2em .05em}.fr>span:last-child{padding:.05em .2em 0}
.rt{display:inline-flex;align-items:stretch}.rr{border-top:1px solid currentColor;padding:0 .12em;margin-left:.05em}
.vs{border-radius:4px}.vs.hl{background:color-mix(in srgb,var(--gold) 26%,transparent);box-shadow:0 0 0 2px color-mix(in srgb,var(--gold) 26%,transparent)}
"""

# ---- albero del vault (240 px): righe 28 px, icone del tipo ----
TREE = [
    ("mat", "Fisica 1", "var(--s1)", guscio.CONTEGGI["Fisica 1"], True, [
        ("dir", "Cinematica", 14, True, [
            ("nota", "Moto parabolico", "mp"), ("grafico", "Traiettoria del proiettile", "tr"),
            ("eq", "Equazione della traiettoria", "eqt"), ("nota", "Scomposizione vettoriale", "sv"),
            ("formulario", "Formulario «Cinematica»", "fc"), ("vista", "Vista «Ripasso esame»", "vr"),
            ("lavagna", "Lavagna «Sintesi Moto del Proiettile»", "lv"), ("esercizio", "Es. 4.2 Tiro del cannone", "es"),
            ("errori", "Segni dell'accelerazione g", "eg"), ("more", "+5 altri…", None)]),
        ("dir", "Dinamica", 22, False, []),
        ("dir", "Oscillazioni", 9, True, [("sim", "Pendolo semplice", "pe"), ("nota", "Moto armonico", "ma")]),
        ("dir", "Termodinamica", 18, False, []),
    ]),
    ("mat", "Analisi 1", "var(--s0)", guscio.CONTEGGI["Analisi 1"], False, []),
    ("mat", "Geometria", "var(--s2)", guscio.CONTEGGI["Geometria"], False, []),
    ("mat", "Senza materia", "var(--fg3)", 8, False, []),
]

def tree_html(active):
    r = ['<div class="tfilter">' + ic("search") + '<span>Filtra l\'albero…</span><kbd>/</kbd></div><div class="tscroll" role="tree">']
    for _, name, col, cnt, op, kids in TREE:
        r.append(f'<div class="tr mat" role="treeitem" aria-expanded="{str(op).lower()}">{ic("chevron-down" if op else "chevron-right", "i xs")}'
                 f'<span class="dot" style="background:{col}"></span><b>{name}</b><span class="ct">{cnt}</span></div>')
        if not op: continue
        r.append('<div class="tg">')
        for _, dn, dc, dop, items in kids:
            r.append(f'<div class="tr dir" role="treeitem" aria-expanded="{str(dop).lower()}">{ic("chevron-down" if dop else "chevron-right", "i xs")}{ic("folder")}<span class="lb">{dn}</span><span class="ct">{dc}</span></div>')
            if not dop: continue
            r.append('<div class="tg">')
            for k, lb, key in items:
                if k == "more":
                    r.append(f'<div class="tr more"><span class="lb">{lb}</span></div>'); continue
                cur = ' aria-current="true"' if key == active else ""
                r.append(f'<div class="tr it" role="treeitem"{cur} draggable="true">{kind_icon(k)}<span class="lb">{lb}</span></div>')
            r.append("</div>")
        r.append("</div>")
    r.append('</div><div class="tfoot">' + "".join(
        f'<div class="tr">{ic(i, "i")}<span class="lb">{l}</span><span class="ct">{c}</span></div>'
        for i, l, c in [("bookmark", "Segnalibri", guscio.SEGNALIBRI), ("activity", "Da sistemare", guscio.N_SISTEMARE), ("trash-2", "Cestino", guscio.CESTINO)]) + "</div>")
    return "".join(r)

TREE_CSS = """
.tree{width:240px;flex:none;display:flex;flex-direction:column;border-right:1px solid var(--line);background:var(--bg);min-height:0;z-index:5}
.tfilter{display:flex;align-items:center;gap:8px;height:32px;margin:12px 10px 8px;padding:0 6px 0 10px;border-radius:var(--r-sm);background:var(--raised);border:1px solid var(--line);color:var(--fg3);font:var(--small)}
.tfilter span{flex:1}.tfilter .i{width:15px;height:15px}
.tscroll{flex:1;min-height:0;overflow:auto;padding:0 8px 8px}
.tr{display:flex;align-items:center;gap:7px;height:28px;padding:0 8px;border-radius:var(--r-xs);color:var(--fg2);font:var(--small);white-space:nowrap;position:relative}
.tr:hover{background:var(--hover);color:var(--fg)}
.tr .lb{flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis}
.tr .ct{margin-left:auto;color:var(--fg3);font:500 11.5px/1 var(--font);font-variant-numeric:tabular-nums}
.tr .i.xs{width:13px;height:13px;color:var(--fg3);flex:none}
.tr.mat{margin-top:8px;font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3)}.tr.mat b{font-weight:600;flex:1}
.tr.mat .dot{width:8px;height:8px;border-radius:50%;flex:none}
.tr.dir{color:var(--fg2);font-weight:500}.tr.dir>.i:not(.xs){color:var(--fg3)}
.tr.more{color:var(--fg3);padding-left:30px}
.tg{margin-left:15px;padding-left:6px;border-left:1px solid var(--line)}
.tr.it[aria-current]{background:var(--accent-soft);color:var(--fg);font-weight:500}
.tr.it[aria-current]::before{content:"";position:absolute;left:0;top:5px;bottom:5px;width:2.5px;border-radius:2px;background:var(--accent)}
.tfoot{flex:none;padding:6px 8px;border-top:1px solid var(--line)}.tfoot .tr{padding-left:8px}.tfoot .i{width:15px;height:15px}
.kc{display:inline-flex;align-items:center;gap:5px;height:22px;padding:0 9px 0 7px;border-radius:999px;font:600 11.5px/1 var(--font);color:var(--c);background:color-mix(in srgb,var(--c) var(--soft),transparent);box-shadow:inset 0 0 0 1px color-mix(in srgb,var(--c) 22%,transparent)}
.kc .i{width:13px;height:13px;color:var(--c)}
"""

SHELL_CSS = """
body{overflow-x:hidden}
.win{height:calc(100vh - 32px);min-height:640px;position:relative}
.rail{width:64px;padding:14px 8px;align-items:stretch}.rail .nav{font-size:0;gap:0;justify-content:center;padding:0;position:relative}
.crumb{min-width:0;white-space:nowrap;overflow:hidden}.crumb b{overflow:hidden;text-overflow:ellipsis}
.tb-tree{display:none}
.main.vault{padding:12px;overflow:hidden;display:flex;min-width:0}
.scrim{display:none}
@media (max-width:900px){
 .tb-tree{display:grid}
 .tree{position:absolute;left:64px;top:46px;bottom:0;transform:translateX(-110%);box-shadow:var(--sh-float);border-right:1px solid var(--line2)}
 .tree{visibility:hidden}
 .win.drawer .tree{transform:none;visibility:visible}
 .win.drawer .scrim{display:block;position:absolute;left:64px;top:46px;right:0;bottom:0;background:var(--scrim);z-index:4}
 .crumb a:first-of-type,.crumb a:first-of-type+svg{display:none}
 .tr{height:38px}
}
"""

RAIL = guscio.rail()

def titlebar(crumb):
    return ('<div class="titlebar"><div class="tb-brand"><div class="owl">' + ic("sparkles", "i") + '</div><b>Athena</b></div>'
            '<button class="ibtn tb-tree" id="tbtree" aria-label="Albero del vault" title="Albero del vault">' + ic("panel-left", "i") + '</button>'
            '<div class="tb-nav"><button class="ibtn" id="back" aria-label="Indietro (Alt+←)">' + ic("arrow-left", "i") + '</button>'
            '<button class="ibtn" id="fwd" aria-label="Avanti (Alt+→)">' + ic("arrow-right", "i") + '</button></div>'
            f'<div class="crumb">{crumb}</div>'
            '<div class="tb-right">' + guscio.hbd() + '<button class="srch" aria-label="Cerca">' + ic("search", "i") + '<span>Cerca o chiedi ad Athena</span><kbd>Ctrl K</kbd></button>'
            '<button class="ibtn" id="theme" aria-label="Tema scuro o chiaro">' + ic("moon", "i").replace("<use ", '<use id="ti" ') + '</button><div class="avatar" title="Marco Rossi">MR</div></div></div>')

def crumb(*parts):
    seps = ic("chevron-right")
    return seps.join(f"<b>{p[1:]}</b>" if p.startswith("!") else f"<a href=\"#\">{p}</a>" for p in parts)

BASE_JS = """
const $=(s,r=document)=>r.querySelector(s),$$=(s,r=document)=>[...r.querySelectorAll(s)];
const root=document.documentElement,h=location.hash;
function setTheme(t){root.dataset.theme=t;$('#ti').setAttribute('href',t==='light'?'#i-sun':'#i-moon')}
$('#theme').onclick=()=>setTheme(root.dataset.theme==='light'?'dark':'light');
$('#back').onclick=()=>history.back();$('#fwd').onclick=()=>history.forward();
const win=$('.win');$('#tbtree').onclick=()=>win.classList.toggle('drawer');$('.scrim').onclick=()=>win.classList.remove('drawer');
if(h.includes('fermo'))root.classList.add('still');
if(h.includes('chiaro'))setTheme('light');
if(h.includes('cassetto'))win.classList.add('drawer');
"""

def page(title, crumb_html, tree, main, css, js, extra_body=""):
    head = V2_CSS.replace("{TITLE}", title)
    return (head + "\n" + token_css() + "\n" + MATH_CSS + TREE_CSS + SHELL_CSS + guscio.RAIL_CSS + css + "\n</style></head>\n<body>\n" + sprite() + extra_body +
            '\n<div class="page"><div class="win">' + titlebar(crumb_html) +
            f'\n<div class="body">{RAIL}<aside class="tree" aria-label="Albero del vault">{tree}</aside>'
            f'<main class="main vault">{main}</main></div><div class="scrim"></div></div></div>\n<script>\n(()=>{{\n{BASE_JS}\n{js}\n}})();\n</script>\n</body></html>\n')
