"""VA-03: tabella.html — blocco Tabella calcolata (D67, D68) nella nota «Moto parabolico» e formulario «Cinematica» calcolato.
Riusa il guscio e i token della tavola gemella (../../athena-vault/gen/vault_common.py, sola lettura). Numeri: tabella_dati.py."""
import pathlib, sys
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent.parent / "athena-vault" / "gen"))
from vault_common import *          # noqa: E402,F403
import vault_common as vc           # noqa: E402
import tabella_dati as D            # noqa: E402
HERE = pathlib.Path(__file__).resolve().parent   # vault_common esporta un suo HERE

OUT = HERE.parent / "tabella.html"
F = D.FMT
vc.EXTRA.update({
 "square-function": '<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 17c2 0 2.8-1 2.8-2.8V10c0-2 1-3.3 3.2-3"/><path d="M9 11.2h5.7"/>',
 "lock": '<rect width="18" height="11" x="3" y="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>',
 "cloud-off": '<path d="m2 2 20 20"/><path d="M5.782 5.782A7 7 0 0 0 9 19h8.5a4.5 4.5 0 0 0 1.307-.193"/><path d="M21.532 16.5A4.5 4.5 0 0 0 17.5 10h-1.79A7.008 7.008 0 0 0 10 5.07"/>',
 "corner-down-right": '<polyline points="15 10 20 15 15 20"/><path d="M4 4v7a4 4 0 0 0 4 4h12"/>',
 "circle-alert": '<circle cx="12" cy="12" r="10"/><path d="M12 8v4"/><path d="M12 16h.01"/>',
 "file-x": '<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="m14.5 12.5-5 5"/><path d="m9.5 12.5 5 5"/>',
 "chevron-up": '<path d="m18 15-6-6-6 6"/>',
 "repeat": '<path d="m17 2 4 4-4 4"/><path d="M3 11v-1a4 4 0 0 1 4-4h14"/><path d="m7 22-4-4 4-4"/><path d="M21 13v1a4 4 0 0 1-4 4H3"/>',
})

def u(s):   # unità: m/s^2 -> m/s²
    return s.replace("^2", "²").replace("^3", "³")

def val(v, unit="", d=3):
    num = F(v, d) if isinstance(v, float) else v
    return f'<span class="v">{num}</span>' + (f'<span class="un">{u(unit)}</span>' if unit else "")

# ---------------------------------------------------------------- celle
# tipo: t testo · n valore scritto · f formula · d derivata · e errore · w in attesa · x non disponibile · z mancante · p in corso
def cell(kind, body="", name=None, cls="", title=None):
    nm = f'<span class="nmd">{M(name)}:=</span>' if name else ""
    fx = '<span class="fxm" title="Formula calcolata dal motore">=</span>' if kind == "f" else ""
    if kind == "f" and '<span class="v">' in body and "pend" not in cls:
        body += '<span class="ck" title="Verificata dal motore">' + ic("check", "i xs") + '</span>'
    t = f' title="{title}"' if title else ""
    return f'<div class="c k-{kind} {cls}"{t}>{nm}{fx}<span class="cv">{body}</span></div>'

def err(code, hint):
    return f'<span class="ecode">{code}</span><span class="ehint">{hint}</span>'

def rown(n, cls=""):
    return f'<div class="rn {cls}">{n}</div>'

def drow(cells, first=False, last=False, cap=None, start=1):
    """Riga derivata: niente numero, connettore, sola lettura. start = colonna d'inizio (1=A)."""
    pad = "".join('<div class="c k-d0"></div>' for _ in range(start - 1))
    body = "".join(f'<div class="c k-d">{c}</div>' for c in cells)
    tail = "".join('<div class="c k-d0"></div>' for _ in range(3 - (start - 1) - len(cells)))
    caph = ""
    if cap:
        caph = (f'<div class="dcap"><span class="elb"></span>{ic("lock", "i xs")}<b>{cap[0]}</b><span>{cap[1]}</span></div>')
    return caph + f'<div class="gr d{" s2" if start == 2 else ""}{" dl" if last else ""}"><div class="rn d"></div>{pad}{body}{tail}</div>'

def dhead(labels, start=1):
    pad = "".join('<div class="c k-d0"></div>' for _ in range(start - 1))
    body = "".join(f'<div class="c dh">{l}</div>' for l in labels)
    tail = "".join('<div class="c k-d0"></div>' for _ in range(3 - (start - 1) - len(labels)))
    return f'<div class="gr d dhr{" s2" if start == 2 else ""}"><div class="rn d"></div>{pad}{body}{tail}</div>'

def grow(n, a, b, c, cls="", rcls=""):
    if b is None:   # A12 con l'espansione: occupa la riga (B12 e C12 sono vuote)
        a = a.replace('class="c ', 'class="c span3 ', 1)
        return f'<div class="gr {cls}">{rown(n, rcls)}{a}</div>'
    return f'<div class="gr {cls}">{rown(n, rcls)}{a}{b}{c}</div>'

def ver(kind="n"):
    if kind == "x": return f'<span class="vf ok">{ic("check", "i xs")}esatta</span>'
    if kind == "n": return f'<span class="vf ok">{ic("check", "i xs")}numerica</span>'
    return f'<span class="vf no">{ic("circle-alert", "i xs")}non verificata</span>'

INV = [  # variabile, forma (mini-markup di vault_common), condizioni, verifica
 ("g", "F(2 v_0^2 cos^2θ (x tanθ - y);x^2)", "x ≠ 0", "n"),
 ("v_0", "F(x;cosθ) R(F(g;2(x tanθ - y)))", "x tanθ > y", "n"),
 ("x", "F(v_0 cosθ (v_0 sinθ +- R(v_0^2 sin^2θ - 2g y));g)", "due rami · v₀² sin²θ ≥ 2gy", "n"),
 ("θ", "arctan F(v_0^2 +- R(v_0^4 - g(g x^2 + 2y v_0^2));g x)", "due rami · x ≠ 0", "n"),
]

def tabula_rows(vals=None, loading=False):
    pts = vals or D.TABULA
    out = dhead([f'{M("x")} <em>m</em>', f'{M("y(x)")} <em>m</em>'], start=2)
    for i, (x, y) in enumerate(pts):
        if loading:
            cs = ['<span class="old">' + val(x) + '</span>', '<span class="old">' + val(y) + '</span>' + ('<span class="spin"></span>' if i == 0 else "")]
        else:
            cs = [val(x), val(y) + ('<span class="pk">vertice</span>' if i == 3 else "")]
        out += drow(cs, start=2, last=i == len(pts) - 1)
    return out

def inverse_rows():
    out = dhead(["variabile", "forma inversa", "condizioni · verifica"])
    for i, (v, e, cnd, k) in enumerate(INV):
        out += drow([M(v), M(e), f'<span class="cnd">{cnd}</span>{ver(k)}'], last=i == len(INV) - 1)
    return out

# ---------------------------------------------------------------- tabella «Lancio a 45°»: righe base
def base_rows(state):
    """Ritorna l'HTML delle righe del corpo per lo stato dato."""
    S = state
    sel = {"pieno": "B7", "errore": "B13", "nondisp": "B13", "corso": "B1", "modifica": "B9"}.get(S)
    prec = {"pieno": {"B4": "p1", "B6": "p2"}}.get(S, {})
    def cc(addr, kind, body="", name=None, title=None, extra=""):
        cls = extra
        if addr == sel: cls += " sel"
        if addr in prec: cls += " prec " + prec[addr]
        return cell(kind, body, name, cls, title)
    v0 = 25.0 if S == "corso" else D.V0
    import math
    vx = v0 * math.cos(D.TH); vy = v0 * math.sin(D.TH); T = 2 * vy / D.G; R = vx * T; H = vy ** 2 / (2 * D.G)
    nw = " fresh" if S == "corso" else ""
    R_ = []
    R_.append(grow(1, cc("A1", "t", "Velocità iniziale"), cc("B1", "n", val(v0, "m/s", 0), "v_0", extra=" edited" if S == "corso" else ""), cc("C1", "t", "dato del problema" if S != "corso" else '<span class="chg">modificata: era 20 m/s</span>')))
    R_.append(grow(2, cc("A2", "t", "Angolo di lancio"), cc("B2", "n", val("45", "°").replace("class=\"un\"", "class=\"un deg\""), "θ"), cc("C2", "t", "")))
    R_.append(grow(3, cc("A3", "t", "Accelerazione di gravità"), cc("B3", "n", val("9,81", "m/s^2"), "g"), cc("C3", "t", "valore standard")))
    R_.append(grow(4, cc("A4", "t", "Componente orizzontale"), cc("B4", "f", val(vx, "m/s"), extra=nw), cc("C4", "t", "moto uniforme lungo " + M("x"))))
    R_.append(grow(5, cc("A5", "t", "Componente verticale"), cc("B5", "f", val(vy, "m/s"), extra=nw), cc("C5", "t", "si annulla al vertice")))
    if S == "errore":
        R_.append(grow(6, cc("A6", "t", "Tempo di volo"), cc("B6", "e", err("#CICLO!", "B6 → B7 → B6"), "T"), cc("C6", "t", "stessa quota di lancio"), cls="er"))
        R_.append(grow(7, cc("A7", "t", "Gittata"), cc("B7", "e", err("#CICLO!", "B7 → B6 → B7"), "R"), cc("C7", "t", ""), cls="er"))
    else:
        R_.append(grow(6, cc("A6", "t", "Tempo di volo"), cc("B6", "f", val(T, "s"), "T", extra=nw), cc("C6", "t", "stessa quota di lancio")))
        R_.append(grow(7, cc("A7", "t", "Gittata"), cc("B7", "f", val(R, "m"), "R", extra=nw), cc("C7", "t", "≡ " + M("v_0^2 sin 2θ / g") + " (riga 10)")))
    R_.append(grow(8, cc("A8", "t", "Quota massima"), cc("B8", "f", val(H, "m"), "H", extra=nw), cc("C8", "t", "vertice della parabola")))
    if S == "errore":
        R_.append(grow(9, cc("A9", "t", "In km/h"), cc("B9", "e", err("#UNITÀ!", "m/s non diventa km")), cc("C9", "t", "per il confronto con l'auto"), cls="er"))
        R_.append(grow(10, cc("A10", "t", "Verifica della gittata"), cc("B10", "w", '<span class="wait">attende B7</span>'), cc("C10", "w", '<span class="wait">attende B10</span>')))
    elif S == "modifica":
        R_.append(grow(9, cc("A9", "t", "In km/h"), '<div class="c k-f edit sel"><span class="cv"><span class="ed mono">=con<span class="caret"></span></span></span>' + complet() + '</div>', cc("C9", "t", "per il confronto con l'auto")))
        R_.append(grow(10, cc("A10", "t", "Verifica della gittata"), cc("B10", "f", '<span class="bool ok">vero</span>'), cc("C10", "f", "gittata coerente")))
    else:
        R_.append(grow(9, cc("A9", "t", "In km/h"), cc("B9", "f", val(v0 * 3.6, "km/h", 0), extra=nw), cc("C9", "t", "per il confronto con l'auto")))
        R_.append(grow(10, cc("A10", "t", "Verifica della gittata"), cc("B10", "f", '<span class="bool ok">vero</span>', extra=nw), cc("C10", "f", "gittata coerente")))
    # riga 11: tabula
    if S == "errore":
        R_.append(grow(11, cc("A11", "t", "Traiettoria"), cc("B11", "w", '<span class="wait">attende B7 · nessuna riga</span>'), cc("C11", "t", "da 0 a " + M("R") + ", 6 passi")))
    else:
        b11 = ('<span class="sum">' + ("ricalcolo…" if S == "corso" else "7 punti") + '</span>' + (ic("chevron-right" if S == "nondisp" else "chevron-down", "i xs") if S != "corso" else '<span class="spin"></span>'))
        R_.append(grow(11, cc("A11", "t", "Traiettoria"), cc("B11", "f", b11, extra=" exp" + (" pend" if S == "corso" else "")), cc("C11", "t", "da 0 a " + M("R") + ", 6 passi"), cls="hasd"))
        pts = None
        if S == "nondisp":
            pass
        elif S == "corso":
            R_.append(f'<div class="dcap"><span class="elb"></span>{ic("lock", "i xs")}<b>tabula(eq-traiettoria, x, 0, R, 6)</b><span>7 righe in ricalcolo: valori precedenti (v₀ = 20 m/s) attenuati</span></div>')
            R_.append(tabula_rows(loading=True))
        else:
            R_.append(f'<div class="dcap"><span class="elb"></span>{ic("lock", "i xs")}<b>tabula(eq-traiettoria, x, 0, R, 6)</b><span>7 righe derivate · sola lettura · seguono B11</span></div>')
            R_.append(tabula_rows(pts))
    # riga 12: inverse in A
    eqc = f'<span class="oref" style="--c:var(--k-eq)">{ic("sigma", "i xs")}Equazione della traiettoria</span>'
    if S == "errore":
        R_.append(grow(12, cc("A12", "e", err("#NOME?", "inversa: forse inverse?")), None, None, cls="er"))
    elif S == "corso":
        R_.append(grow(12, cc("A12", "f", '<span class="sum">inverse di</span>' + eqc + '<span class="sum">· 4 forme</span>' + ic("chevron-right", "i xs"), extra=" exp"), None, None))
    elif S == "nondisp":
        R_.append(grow(12, cc("A12", "f", '<span class="sum">inverse di</span>' + eqc + '<span class="sum">· 4 forme</span>' + ic("chevron-right", "i xs"), extra=" exp"), None, None))
    else:
        R_.append(grow(12, cc("A12", "f", '<span class="sum">inverse di</span>' + eqc + '<span class="sum">· 4 forme</span>' + ic("chevron-down", "i xs"), extra=" exp"), None, None, cls="hasd"))
        R_.append(f'<div class="dcap"><span class="elb"></span>{ic("lock", "i xs")}<b>inverse(eq-traiettoria)</b><span>4 righe dal CAS · confrontate numericamente con l\'originale</span></div>')
        R_.append(inverse_rows())
    if S == "errore":
        R_.append(grow(13, cc("A13", "t", "Angolo per la gittata " + M("R_1")), cc("B13", "e", err("#RIF!", "R1 è una cella: scrivi R_1")), cc("C13", "t", "secondo lancio"), cls="er"))
    if S == "nondisp":
        R_.append(grow(13, cc("A13", "t", "Lunghezza del pendolo"), cc("B13", "x", f'{ic("cloud-off", "i xs")}<span>non disponibile</span>', "L"), cc("C13", "t", "da «Pendolo semplice»")))
        R_.append(grow(14, cc("A14", "t", "Periodo delle piccole oscillazioni"), cc("B14", "w", '<span class="wait">non disponibile · dipende da B13</span>'), cc("C14", "t", M("2π R(L/g)"))))
        R_.append(grow(15, cc("A15", "t", "Massa del carrello"), cc("B15", "z", f'{ic("file-x", "i xs")}<span>oggetto mancante</span>', "m"), cc("C15", "t", "da «Es. 4.3 Carrello»")))
    if S == "corso":
        R_.append(grow(13, cc("A13", "t", "Lunghezza del pendolo"), cc("B13", "p", '<span class="spin"></span><span class="sum">lettura di «Pendolo semplice»…</span>', "L"), cc("C13", "t", "da «Pendolo semplice»")))
    return "".join(R_)

# ---------------------------------------------------------------- barra formula, ispettore, intestazione del blocco
def ftoks(s):
    """Colora riferimenti e nomi nella formula: [[p1:B4]] -> token del precedente 1."""
    import re
    return re.sub(r"\[\[(\w+):([^\]]+)\]\]", lambda g: f'<span class="tk {g.group(1)}">{g.group(2)}</span>', s)

FBAR = {
 "pieno": ("B7", "R", "R := =[[p1:B4]]*[[p2:T]]", val(D.R, "m"), ver("n")),
 "modifica": ("B9", "", "=con<span class=\"caret\"></span>", '<span class="mut">con converti(v0, "km/h") →</span>' + val(72.0, "km/h", 0), ""),
 "errore": ("B13", "", "=risolvi([[bad:R1]] = v0^2*sin(2*x)/g, x)", '<span class="ecode">#RIF!</span>', ""),
 "nondisp": ("B13", "L", "L := =rif(\"o:pendolo-semplice\", \"L\")", f'<span class="xna">{ic("cloud-off", "i xs")}non disponibile</span>', ""),
 "corso": ("B1", "v₀", "v0 := 25 m/s", val(25.0, "m/s", 0), f'<span class="vf run"><span class="spin"></span>7 di 9 dipendenti ricalcolate</span>'),
}

def fbar(S):
    a, n, f, r, v = FBAR[S]
    nm = f'<span class="fnm">{n}</span>' if n else ""
    if S == "pieno":
        r = r + '<span class="deps760"><span class="mono p">B4</span><span class="mono p">B6</span>→<span class="mono d">B10</span><span class="mono d">B11</span><button class="btn sm ghost itog" aria-expanded="false">' + ic("panel-right", "i xs") + 'Ispettore</button></span>'
    return (f'<div class="fbar{" ebar" if S == "errore" else ""}"><div class="fad"><span class="mono">{a}</span>{nm}{ic("chevron-down", "i xs")}</div>'
            f'<div class="ffx">{ic("square-function", "i sm")}</div><div class="fin mono">{ftoks(f)}</div><div class="fres">{r}{v}</div></div>')

def explain(S):
    if S == "errore":
        return (f'<div class="xpl err">{ic("circle-alert", "i sm")}<div><b>#RIF! in B13</b> · <span class="mono">R1</span> è l\'indirizzo di una cella, ma la tabella ha 3 colonne (A–C). '
                f'Per il simbolo {m("R_1")} scrivi <span class="mono">R_1</span>.</div><div class="xa"><button class="btn sm pri">Sostituisci con R_1</button><button class="btn sm ghost">Guida ai riferimenti</button></div></div>')
    if S == "nondisp":
        return (f'<div class="xpl na">{ic("cloud-off", "i sm")}<div><b>«Pendolo semplice» non si è potuto leggere.</b> L\'archivio è occupato dalla sincronizzazione delle 14:12. '
                f'La cella resta in attesa: nessun valore viene sostituito con 0 o con vuoto.</div><div class="xa"><button class="btn sm">{ic("refresh-cw", "i xs")}Riprova</button><button class="btn sm ghost">Apri l\'oggetto</button></div></div>')
    return ""

def errnav():
    items = [("B6", "#CICLO!"), ("B7", "#CICLO!"), ("B9", "#UNITÀ!"), ("A12", "#NOME?"), ("B13", "#RIF!")]
    pills = "".join(f'<button class="enp{" on" if a == "B13" else ""}"><span class="mono">{a}</span><b>{c}</b></button>' for a, c in items)
    return (f'<div class="enav">{ic("circle-alert", "i sm")}<b>5 celle con errore</b><span class="mut">· 3 in attesa</span><div class="enps">{pills}</div>'
            f'<div class="enar"><button class="ibtn sq" aria-label="Errore precedente">{ic("chevron-up", "i xs")}</button><button class="ibtn sq" aria-label="Errore successivo">{ic("chevron-down", "i xs")}</button></div></div>')

def insp(S):
    if S == "pieno":
        return (f'<aside class="insp" aria-label="Ispettore della cella"><header><span class="mono ad">B7</span><b>Gittata</b><span class="fnm">R</span><button class="ibtn sq itog" aria-label="Chiudi l\'ispettore">' + ic("x", "i xs") + '</button></header>'
                f'<div class="iv">{val(D.R, "m")}</div><div class="idim">lunghezza · L</div>'
                f'<section><h4>Verifica</h4><div class="vrow">{ver("n")}<span>uguale a {m("v_0^2 sin 2θ / g")} = {F(D.R)} m (riga 10)</span></div></section>'
                f'<section><h4>Dipende da</h4><div class="dep p1"><span class="mono">B4</span><span>Componente orizzontale</span><b>{F(D.VX)} m/s</b></div>'
                f'<div class="dep p2"><span class="mono">B6</span><span>Tempo di volo {m("T")}</span><b>{F(D.T)} s</b></div></section>'
                f'<section><h4>Usata da</h4><div class="dep"><span class="mono">B10</span><span>Verifica della gittata</span><b class="okt">vero</b></div>'
                f'<div class="dep"><span class="mono">B11</span><span>Traiettoria (tabula)</span><b>7 punti</b></div></section>'
                f'<section><h4>Cella</h4><p class="ip">La formula è il contenuto salvato; il valore si ricalcola. Il nome {m("R")} vale in tutta la nota.</p></section></aside>')
    if S == "errore":
        return (f'<aside class="insp" aria-label="Errori della tabella"><header><b>Errori e suggerimenti</b></header>'
                + "".join(f'<div class="eit{" on" if a == "B13" else ""}"><div class="eh"><span class="mono">{a}</span><span class="ecode">{c}</span></div><p>{t}</p></div>' for a, c, t in [
                    ("B13", "#RIF!", "R1 è una cella fuori dalla tabella. Per il simbolo scrivi R_1."),
                    ("B6 · B7", "#CICLO!", "T usa R e R usa T. Scrivi una delle due senza l'altra, ad es. T := =2*B5/g."),
                    ("B9", "#UNITÀ!", "converti: m/s (velocità) non diventa km (lunghezza). Forse \"km/h\"?"),
                    ("A12", "#NOME?", "inversa non è una funzione. Forse inverse(eq)?")])
                + '<p class="ip">Le celle che dipendono da un errore restano in attesa: B10, C10, B11.</p></aside>')
    if S == "nondisp":
        return (f'<aside class="insp" aria-label="Ispettore della cella"><header><span class="mono ad">B13</span><b>Lunghezza del pendolo</b><span class="fnm">L</span></header>'
                f'<div class="iv xna">{ic("cloud-off", "i sm")}non disponibile</div><div class="idim">lettura non riuscita · 14:12</div>'
                f'<section><h4>Tre stati del riferimento</h4><div class="tri"><span class="t3 na">{ic("cloud-off", "i xs")}non disponibile</span><span>non si è potuto leggere: si riprova</span></div>'
                f'<div class="tri"><span class="t3 mi">{ic("file-x", "i xs")}mancante</span><span>l\'oggetto non c\'è più: B15</span></div>'
                f'<div class="tri"><span class="t3 okk">{ic("check", "i xs")}letto</span><span>valore dell\'oggetto, es. 1,2 m</span></div></section>'
                f'<section><h4>Usata da</h4><div class="dep"><span class="mono">B14</span><span>Periodo delle piccole oscillazioni</span><b class="mut">in attesa</b></div></section></aside>')
    return ""

def complet():
    rows = [("conta", "conta(intervallo)", "Conta le celle con un valore", False, "count"),
            ("converti", "converti(q, \"unità\")", "Converte in un'altra unità della stessa dimensione", True, "convert")]
    li = "".join(f'<div class="cpi{" on" if on else ""}">{ic("square-function", "i xs")}<span class="mono cpn"><b>con</b>{n[3:]}</span><span class="cps mono">{sig[len(n):]}</span><span class="cpa mono">{al}</span></div>' for n, sig, h, on, al in rows)
    return (f'<div class="cpop" role="listbox" aria-label="Funzioni"><div class="cpl">{li}</div>'
            f'<div class="cpd"><div class="cph mono">converti(q, "unità")</div><p>Converte una grandezza in un\'altra unità della stessa dimensione. Se le dimensioni non coincidono dà <span class="mono">#UNITÀ!</span>.</p>'
            f'<div class="cpx"><span class="mut">Esempio</span><span class="mono">=converti(v0, "km/h")</span><span class="arr">→</span>{val(72.0, "km/h", 0)}</div>'
            f'<div class="cpg"><span class="mut">Gruppo</span>unità, con unita e dimensione</div></div>'
            f'<div class="cpf"><kbd>↑</kbd><kbd>↓</kbd> scegli · <kbd>Tab</kbd> inserisce · <kbd>Esc</kbd> chiude · 32 funzioni</div></div>')

def legend():
    return (f'<div class="tleg"><span><i class="lg n"></i>valore scritto</span><span><span class="fxm">=</span>formula calcolata</span>'
            f'<span><span class="nmd">{m("T")} :=</span>nome</span><span><i class="lg d"></i>riga derivata, sola lettura</span>'
            f'<span class="sp"></span><span class="mut">Il valore non si salva: si ricalcola dalla formula</span></div>')

STATUS = {
 "pieno": f'<span class="bst ok">{ic("check", "i xs")}12 righe · 11 derivate · ricalcolata in 0,3 ms</span>',
 "modifica": f'<span class="bst">{ic("pen-line", "i xs")}in modifica · B9</span>',
 "errore": f'<span class="bst er">{ic("circle-alert", "i xs")}5 errori · 3 celle in attesa</span>',
 "nondisp": f'<span class="bst na">{ic("cloud-off", "i xs")}1 riferimento non disponibile · 1 mancante</span>',
 "corso": f'<span class="bst run"><span class="spin"></span>9 dipendenti di B1: 7 ricalcolate · tabula e 1 lettura in corso</span>',
}

def grid(S):
    head = ('<div class="gr gl"><div class="rn"></div><div class="c">A</div><div class="c">B</div><div class="c">C</div></div>'
            '<div class="gr gh"><div class="rn"></div><div class="c">Grandezza</div><div class="c">Valore</div><div class="c">Note</div></div>')
    return f'<div class="gwrap"><div class="grid">{head}{base_rows(S)}</div></div>'

def block(S):
    side = insp(S)
    top = (f'<div class="tb-h">{ic("table", "i sm")}<b>Lancio a 45°</b><span class="kc" style="--c:var(--accent)">Tabella calcolata</span>{STATUS[S]}'
           f'<span class="sp"></span><button class="btn sm ghost">{ic("square-function", "i xs")}Funzioni</button><button class="ibtn sq" aria-label="Altre azioni">{ic("ellipsis", "i xs")}</button></div>')
    body = (errnav() if S == "errore" else "") + fbar(S) + explain(S) + grid(S) + legend()
    return f'<div class="tblk">{top}<div class="tb-b{" wi" if side else ""}"><div class="tb-m">{body}</div>{side}</div></div>'

def doc(S, title_note=""):
    return (f'<div class="dochead"><div class="dh-l">{kchip("nota")}<h1>Moto parabolico</h1><p>Fisica 1 · Cinematica · 1 tabella calcolata · 3 oggetti citati{title_note}</p></div>'
            f'<div class="dh-r"><button class="btn sm">{ic("plus", "i xs")}Blocco</button><button class="btn sm">{ic("sparkles", "i xs")}Chiedi ad Athena</button></div></div>'
            f'<p class="prose">Il moto si scompone in un moto uniforme lungo {m("x")} e uno uniformemente accelerato lungo {m("y")}. '
            f'Con i dati del lancio la tabella calcola componenti, tempo di volo, gittata e la traiettoria punto per punto.</p>' + block(S))

def empty_view():
    g = ('<div class="gwrap"><div class="grid g0"><div class="gr gl"><div class="rn"></div><div class="c">A</div><div class="c">B</div><div class="c">C</div></div>'
         '<div class="gr gh"><div class="rn"></div><div class="c ph">Titolo della colonna</div><div class="c ph"></div><div class="c ph"></div></div>'
         + "".join(f'<div class="gr">{rown(i)}<div class="c{" sel" if i == 1 else ""}">{"<span class=caret></span>" if i == 1 else ""}</div><div class="c"></div><div class="c"></div></div>' for i in (1, 2, 3)) + '</div></div>')
    tips = "".join(f'<div class="tip"><span class="mono tipc">{c}</span><span class="arr">→</span><div><b>{t}</b><span>{d}</span></div></div>' for c, t, d in [
        ("9.81 m/s^2", "un valore con unità", "si legge come grandezza: 9,81 m/s²"),
        ("=B1*cos(theta)", "una formula", "la calcola il motore, con le unità"),
        ("g := 9.81 m/s^2", "un nome", "si usa nelle altre celle come g"),
        ("=tabula(f, x, 0, 10, 5)", "righe generate", "compaiono sotto, in sola lettura")])
    top = (f'<div class="tb-h">{ic("table", "i sm")}<b>Tabella senza titolo</b><span class="kc" style="--c:var(--fg3)">Tabella</span><span class="bst">{ic("pen-line", "i xs")}vuota · A1</span>'
           f'<span class="sp"></span><button class="btn sm ghost">{ic("square-function", "i xs")}Funzioni</button></div>')
    fb = (f'<div class="fbar"><div class="fad"><span class="mono">A1</span>{ic("chevron-down", "i xs")}</div><div class="ffx">{ic("square-function", "i sm")}</div>'
          f'<div class="fin mono"><span class="mut">Scrivi un valore, una formula che inizia con = o un nome con :=</span></div><div class="fres"></div></div>')
    help_ = (f'<div class="ehelp"><h3>Cosa si scrive in una cella</h3><div class="tips">{tips}</div>'
             f'<div class="ea"><button class="btn sm pri">{ic("table-properties", "i xs")}Dal formulario «Cinematica»</button><button class="btn sm">{ic("line-chart", "i xs")}Tabula una funzione</button><button class="btn sm ghost">{ic("square-function", "i xs")}Guida delle funzioni</button></div></div>')
    blk = f'<div class="tblk">{top}<div class="tb-b"><div class="tb-m">{fb}{g}{help_}</div></div></div>'
    return (f'<div class="dochead"><div class="dh-l">{kchip("nota")}<h1>Moto parabolico</h1><p>Fisica 1 · Cinematica · blocco Tabella appena inserito</p></div></div>'
            f'<p class="prose">Il moto si scompone in un moto uniforme lungo {m("x")} e uno uniformemente accelerato lungo {m("y")}.</p>' + blk)

# ---------------------------------------------------------------- formulario «Cinematica» calcolato
FORM = [  # nome, formula, variabili, n inverse, usata in, apertura (None|"C"|"D"), stato
 ("Legge oraria del MUA", "x = x_0 + v_0 t + F(1;2) a t^2", [("x, x_0", "m"), ("v_0", "m/s"), ("a", "m/s²"), ("t", "s")], 4, (3, 5), "C"),
 ("Relazione senza tempo", "v^2 = v_0^2 + 2a(x - x_0)", [("v, v_0", "m/s"), ("a", "m/s²"), ("x, x_0", "m")], 4, (2, 4), None),
 ("Equazione della traiettoria", "y = x tanθ - F(g x^2;2 v_0^2 cos^2θ)", [("x, y", "m"), ("v_0", "m/s"), ("θ", "rad"), ("g", "m/s²")], 4, (2, 4), "D"),
 ("Gittata", "R = F(v_0^2 sin 2θ;g)", [("R", "m"), ("v_0", "m/s"), ("θ", "rad"), ("g", "m/s²")], 3, (2, 3), "C9"),
 ("Quota massima", "H = F(v_0^2 sin^2θ;2g)", [("H", "m"), ("v_0", "m/s"), ("θ", "rad"), ("g", "m/s²")], 2, (2, 3), None),
 ("Tempo di volo", "T = F(2 v_0 sinθ;g)", [("T", "s"), ("v_0", "m/s"), ("θ", "rad"), ("g", "m/s²")], 3, (2, 2), None),
]
INV1 = [("a", "F(2(x - x_0 - v_0 t);t^2)", "t ≠ 0", "n"), ("v_0", "F(x - x_0;t) - F(1;2) a t", "t ≠ 0", "n"),
        ("x_0", "x - v_0 t - F(1;2) a t^2", "nessuna", "x"), ("t", "F(-v_0 +- R(v_0^2 + 2a(x - x_0));a)", "a ≠ 0 · radicando ≥ 0", "n")]
INV9 = [("v_0", "R(F(R g;sin 2θ))", "sin 2θ ≠ 0", "n"), ("g", "F(v_0^2 sin 2θ;R)", "R ≠ 0", "x"),
        ("θ", "F(1;2) arcsin F(R g;v_0^2)", "un solo ramo: manca π/2 − θ", "no")]
USE3 = [("nota", "Moto parabolico", "nota · incorpora"), ("grafico", "Traiettoria del proiettile", "grafico · disegna"),
        ("esercizio", "Es. 4.2 Tiro del cannone", "esercizio · applica"), ("nota", "Lancio a 45° (tabella)", "tabella · tabula e inverse")]

def frow4(i, f):
    name, fx, vs, ninv, (nn, ne), op = f
    vp = "".join(f'<span class="vp"><span class="vsy">{", ".join(m(s) for s in a.split(", "))}</span><em>{b}</em></span>' for a, b in vs)
    opC = op in ("C", "C9"); opD = op == "D"
    c = f'<button class="xbtn{" on" if opC else ""}">{ic("chevron-down" if opC else "chevron-right", "i xs")}{ninv} forme</button>' + ('<span class="vf no sm1">' + ic("circle-alert", "i xs") + '1</span>' if op == "C9" else "")
    d = (f'<button class="xbtn{" on" if opD else ""}">{ic("chevron-down" if opD else "chevron-right", "i xs")}<span class="up" style="--c:var(--k-nota)">{ic("file-text", "i xs")}{nn}</span>'
         f'<span class="up" style="--c:var(--k-esercizio)">{ic("square-check", "i xs")}{ne}</span></button>')
    h = (f'<div class="fr4{" open" if op else ""}"><div class="rn">{i}</div><div class="c k-f"><span class="fxm">=</span><div><b class="fn">{name}</b><div class="fx">{M(fx)}</div></div></div>'
         f'<div class="c k-f"><span class="fxm">=</span><div class="c-vars">{vp}</div></div><div class="c k-f"><span class="fxm">=</span>{c}</div><div class="c k-f"><span class="fxm">=</span>{d}</div></div>')
    if op in ("C", "C9"):
        rows = INV1 if op == "C" else INV9
        h += (f'<div class="dcap f4"><span class="elb"></span>{ic("lock", "i xs")}<b>inverse(A{i})</b><span>{len(rows)} righe dal CAS · sola lettura</span></div>'
              '<div class="fr4 d dhr"><div class="rn d"></div><div class="c dh"></div><div class="c dh">variabile</div><div class="c dh">forma inversa</div><div class="c dh">condizioni · verifica</div></div>')
        for j, (v, e, cnd, k) in enumerate(rows):
            h += (f'<div class="fr4 d{" dl" if j == len(rows) - 1 else ""}{" nv" if k == "no" else ""}"><div class="rn d"></div><div class="c k-d0"></div><div class="c k-d">{M(v)}</div><div class="c k-d">{M(e)}</div>'
                  f'<div class="c k-d"><span class="cnd">{cnd}</span>{ver(k)}</div></div>')
    if op == "D":
        h += (f'<div class="dcap f4"><span class="elb"></span>{ic("lock", "i xs")}<b>usata_in(A{i})</b><span>4 oggetti · dai collegamenti del vault</span></div>'
              '<div class="fr4 d dhr"><div class="rn d"></div><div class="c dh"></div><div class="c dh">oggetto</div><div class="c dh">tipo · relazione</div><div class="c dh"></div></div>')
        for j, (k, t, r) in enumerate(USE3):
            h += (f'<div class="fr4 d{" dl" if j == len(USE3) - 1 else ""}"><div class="rn d"></div><div class="c k-d0"></div><div class="c k-d"><span class="oref" style="--c:var(--k-{k})">{kind_icon(k, "i xs")}{t}</span></div>'
                  f'<div class="c k-d"><span class="mut">{r}</span></div><div class="c k-d0"></div></div>')
    return h

def formulario_view():
    head = ('<div class="fr4 gl"><div class="rn"></div><div class="c">A</div><div class="c">B</div><div class="c">C</div><div class="c">D</div></div>'
            '<div class="fr4 gh"><div class="rn"></div><div class="c">Formula</div><div class="c">Variabili</div><div class="c">Forme inverse</div><div class="c">Usata in</div></div>')
    rows = "".join(frow4(i + 1, f) for i, f in enumerate(FORM))
    more = '<div class="fr4 more"><div class="rn"></div><div class="c">+6 righe: velocità nel MUA, moto rettilineo uniforme, velocità media, caduta libera, accelerazione centripeta…</div></div>'
    fb = (f'<div class="fbar"><div class="fad"><span class="mono">C4</span>{ic("chevron-down", "i xs")}</div><div class="ffx">{ic("square-function", "i sm")}</div>'
          f'<div class="fin mono">{ftoks("=inverse([[p1:A4]])")}</div><div class="fres"><span class="sum">3 forme</span>{ver("no")}</div></div>')
    top = (f'<div class="tb-h">{kind_icon("formulario")}<b>Cinematica calcolata</b><span class="kc" style="--c:var(--accent)">Tabella calcolata</span>'
           f'<span class="bst ok">{ic("check", "i xs")}12 righe · 34 forme · 1 non verificata</span><span class="sp"></span>'
           f'<button class="btn sm ghost">{ic("refresh-cw", "i xs")}Rigenera dal formulario</button></div>')
    note = (f'<div class="gen">{ic("sparkles", "i xs")}Generata con «Calcola tabella» dal formulario {kchip("formulario", "Cinematica")}: le celle sono '
            f'<span class="mono">=rif("o:…")</span>, <span class="mono">=variabili(A1)</span>, <span class="mono">=inverse(A1)</span>, <span class="mono">=usata_in(A1)</span>. Il formulario resta com\'è.</div>')
    blk = f'<div class="tblk">{top}<div class="tb-b"><div class="tb-m">{fb}<div class="gwrap"><div class="grid g4">{head}{rows}{more}</div></div>{legend()}</div></div></div>'
    return (f'<div class="dochead"><div class="dh-l">{kchip("formulario")}<h1>Cinematica</h1><p>Fisica 1 · 12 formule · forme inverse, variabili e usi calcolati dal motore</p></div>'
            f'<div class="dh-r"><button class="btn sm">{ic("arrow-up-right", "i xs")}Apri il formulario</button></div></div>' + note + blk)

CSS = (HERE / "tabella.css").read_text()

JS = """
const tok=h.slice(1).split(',');const views={pieno:'v-pieno',modifica:'v-modifica',errore:'v-errore','non-disponibile':'v-nondisp','in-corso':'v-corso',vuoto:'v-vuoto',formulario:'v-formulario'};
const first=tok.find(t=>views[t])||'pieno';
function show(id){$$('.view').forEach(v=>v.classList.toggle('on',v.id===id));$$('.mtab').forEach(t=>t.setAttribute('aria-selected',(t.dataset.go==='v-formulario')===(id==='v-formulario')));}
show(views[first]);
$$('.itog').forEach(b=>b.onclick=()=>{const t=b.closest('.tb-b');const o=t.classList.toggle('insp-open');t.classList.toggle('insp-closed',!o);$$('.itog',t).forEach(x=>x.setAttribute('aria-expanded',o))});
if(tok.includes('ispettore'))$('#v-pieno .tb-b').classList.add('insp-open');
$$('.mtab').forEach(t=>t.onclick=()=>show(t.dataset.go==='v-formulario'?'v-formulario':'v-pieno'));
"""

def build():
    views = [("v-pieno", "pieno"), ("v-modifica", "modifica"), ("v-errore", "errore"), ("v-nondisp", "nondisp"), ("v-corso", "corso")]
    secs = "".join(f'<section class="view" id="{i}" aria-label="Tabella calcolata: {s}">{doc(s)}</section>' for i, s in views)
    secs += f'<section class="view" id="v-vuoto" aria-label="Tabella vuota">{empty_view()}</section>'
    secs += f'<section class="view" id="v-formulario" aria-label="Formulario calcolato">{formulario_view()}</section>'
    main = ('<div class="vcol"><div class="maintabs" role="tablist"><button class="mtab" role="tab" data-go="v-pieno" aria-selected="true">' + kind_icon("nota") + 'Moto parabolico</button>'
            '<button class="mtab" role="tab" data-go="v-formulario" aria-selected="false">' + kind_icon("formulario") + 'Cinematica calcolata</button></div>'
            f'<div class="pane">{secs}</div></div>')
    cr = crumb("Quaderno", "Fisica 1", "Cinematica", "!Moto parabolico · tabella calcolata")
    out = page("Athena vault · VA-03 · Tabella calcolata", cr, tree_html("mp"), main, CSS, JS)
    OUT.write_text(out)
    print(OUT, len(out))

if __name__ == "__main__":
    build()
