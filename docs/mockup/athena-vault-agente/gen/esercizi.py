"""VA-04: esercizi.html. Libreria nella tab Esercizi, carte (vero/falso, scelta, teoria, passo passo, foto),
oggetti Esercizio e Raccolta nel vault, opzioni A e C di README §9 affiancate.

Token, guscio e componenti dal linguaggio v2 tramite ../../athena-vault/gen/qa_comune.py (nessuna copia a mano).
I numeri degli esempi sono calcolati qui sotto (CONTI) e controllati con assert: i conti li fa il motore (regola 3).
"""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "athena-vault" / "gen"))
import qa_comune as Q  # noqa: E402
from qa_comune import ic, kic, ring  # noqa: E402

OUT = Path(__file__).resolve().parents[1] / "esercizi.html"

# ---------------------------------------------------------------- conti degli esempi
G = 9.81
T_BALC = math.sqrt(2 * 6.0 / G)            # sasso dal balcone h = 6,0 m, v0 = 8,0 m/s
X_BALC = 8.0 * T_BALC
assert abs(T_BALC - 1.106) < 1e-3 and abs(X_BALC - 8.848) < 1e-3
assert abs(8.9 - X_BALC) / X_BALC < 0.01      # risultato dello studente entro l'1%
R45 = 20 ** 2 * math.sin(math.radians(90)) / G
H45 = (20 * math.sin(math.radians(45))) ** 2 / (2 * G)
V_TOP = 20 * math.cos(math.radians(45))
assert round(R45, 1) == 40.8 and round(H45, 1) == 10.2 and round(V_TOP, 1) == 14.1
V_FOSSO = 8.0 / math.sqrt(2 * 1.2 / G)
assert round(V_FOSSO, 1) == 16.2
T_ERR = math.sqrt(2 * 3.0 / G)                 # tentativo del 24/11: h = 3 m al posto di 6 m
assert round(T_ERR, 2) == 0.78
assert round(15 * math.cos(math.radians(30)), 2) == 12.99


def dec(x, d=2):
    return f"{x:.{d}f}".replace(".", ",")


def it(s):
    return f'<span class="math">{s}</span>'


EXTRA_ICONS = {
    "camera": '<path d="M14.5 4h-5L7 7H4a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V9a2 2 0 0 0-2-2h-3l-2.5-3z"/><circle cx="12" cy="13" r="3"/>',
    "upload": '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="17 8 12 3 7 8"/><line x1="12" x2="12" y1="3" y2="15"/>',
    "image": '<rect width="18" height="18" x="3" y="3" rx="2"/><circle cx="9" cy="9" r="2"/><path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"/>',
    "circle-dashed": '<path d="M10.1 2.182a10 10 0 0 1 3.8 0"/><path d="M13.9 21.818a10 10 0 0 1-3.8 0"/><path d="M17.609 3.721a10 10 0 0 1 2.69 2.7"/><path d="M2.182 13.9a10 10 0 0 1 0-3.8"/><path d="M20.279 17.609a10 10 0 0 1-2.7 2.69"/><path d="M21.818 10.1a10 10 0 0 1 0 3.8"/><path d="M3.721 6.391a10 10 0 0 1 2.7-2.69"/><path d="M6.391 20.279a10 10 0 0 1-2.69-2.7"/>',
    "life-buoy": '<circle cx="12" cy="12" r="10"/><path d="m4.93 4.93 4.24 4.24"/><path d="m14.83 9.17 4.24-4.24"/><path d="m14.83 14.83 4.24 4.24"/><path d="m9.17 14.83-4.24 4.24"/><circle cx="12" cy="12" r="4"/>',
    "loader": '<path d="M21 12a9 9 0 1 1-6.219-8.56"/>',
    "inbox": '<polyline points="22 12 16 12 14 15 10 15 8 12 2 12"/><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/>',
    "hard-drive": '<line x1="22" x2="2" y1="12" y2="12"/><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/><line x1="6" x2="6.01" y1="16" y2="16"/><line x1="10" x2="10.01" y1="16" y2="16"/>',
    "eye": '<path d="M2 12s3-7 10-7 10 7 10 7-3 7-10 7-10-7-10-7Z"/><circle cx="12" cy="12" r="3"/>',
    "list-ordered": '<line x1="10" x2="21" y1="6" y2="6"/><line x1="10" x2="21" y1="12" y2="12"/><line x1="10" x2="21" y1="18" y2="18"/><path d="M4 6h1v4"/><path d="M4 10h2"/><path d="M6 18H4c0-1 2-2 2-3s-1-1.5-2-1"/>',
    "circle-x": '<circle cx="12" cy="12" r="10"/><path d="m15 9-6 6"/><path d="m9 9 6 6"/>',
    "circle-check": '<circle cx="12" cy="12" r="10"/><path d="m9 12 2 2 4-4"/>',
    "circle-half": '<circle cx="12" cy="12" r="10"/><path d="M12 2a10 10 0 0 1 0 20z" fill="currentColor"/>',
    "clock": '<circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/>',
    "cloud-off": '<path d="m2 2 20 20"/><path d="M5.782 5.782A7 7 0 0 0 9 19h8.5a4.5 4.5 0 0 0 1.307-.193"/><path d="M21.532 16.5A4.5 4.5 0 0 0 17.5 10h-1.79A7.008 7.008 0 0 0 10 5.07"/>',
    "scan-text": '<path d="M3 7V5a2 2 0 0 1 2-2h2"/><path d="M17 3h2a2 2 0 0 1 2 2v2"/><path d="M21 17v2a2 2 0 0 1-2 2h-2"/><path d="M7 21H5a2 2 0 0 1-2-2v-2"/><path d="M7 8h8"/><path d="M7 12h10"/><path d="M7 16h6"/>',
    "flag": '<path d="M4 15s1-1 4-1 5 2 8 2 4-1 4-1V3s-1 1-4 1-5-2-8-2-4 1-4 1z"/><line x1="4" x2="4" y1="22" y2="15"/>',
    "lock": '<rect width="18" height="11" x="3" y="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>',
    "library-big": '<rect width="8" height="18" x="3" y="3" rx="1"/><path d="M7 3v18"/><path d="M20.4 18.9c.2.5-.1 1.1-.6 1.3l-1.9.7c-.5.2-1.1-.1-1.3-.6L11.1 5.1c-.2-.5.1-1.1.6-1.3l1.9-.7c.5-.2 1.1.1 1.3.6Z"/>',
}
Q.EXTRA.update(EXTRA_ICONS)
Q.KINDS["raccolta"] = ("5DD6A2", "14935F", "library-big")   # famiglia dell'Esercizio: stessa tinta, icona e forma diverse

# ---------------------------------------------------------------- dati
# (n, titolo, tipo, concetto, origine, pagina, stato, extra)
FOGLIO = [
    ("1", "Velocità nel punto più alto", "vf", "Moto del proiettile", "fonte", 1, "ok", ""),
    ("2", "Componenti della velocità iniziale", "num", "Scomposizione vettoriale", "fonte", 1, "ok", ""),
    ("3", "Sasso dal balcone", "foto", "Moto del proiettile", "fonte", 1, "redo", ""),
    ("4", "Gittata a 45°", "num", "Moto del proiettile", "fonte", 1, "help", ""),
    ("5", "Quota massima", "num", "Moto del proiettile", "fonte", 2, "ok", ""),
    ("6", "Angoli complementari", "scelta", "Moto del proiettile", "fonte", 2, "ok", ""),
    ("7", "Salto del fosso", "num", "Moto del proiettile", "fonte", 2, "new", "fig"),
    ("8", "Accelerazione centripeta", "num", "Moto circolare uniforme", "fonte", 3, "new", ""),
    ("9", "Periodo e frequenza", "num", "Moto circolare uniforme", "fonte", 3, "new", ""),
]
SCIOLTI = [
    ("", "Es. 4.2 · Tiro del cannone", "num", "Moto del proiettile", "tutor", None, "ok", ""),
    ("", "Componenti della velocità", "formula", "Scomposizione vettoriale", "mio", None, "ok", ""),
    ("", "Perché la gittata è massima a 45°", "teoria", "Moto del proiettile", "tutor", None, "help", ""),
    ("", "Lancio verso l'alto da 1,5 m", "num", "Moto uniformemente accelerato", "tutor", None, "new", ""),
]
TIPI = {"vf": ("Vero/falso", "circle-half"), "num": ("Numerico", "sigma"), "scelta": ("Scelta multipla", "list-checks"),
        "foto": ("Svolgimento", "camera"), "formula": ("Formula", "sigma"), "teoria": ("Teoria", "file-text")}
STATI = {"new": ("Nuovo", "circle-dashed"), "ok": ("Riuscito", "circle-check"), "redo": ("Da rifare", "rotate-ccw"),
         "help": ("Aiutato", "life-buoy"), "unk": ("Non disponibile", "cloud-off")}
ORIG = {"fonte": ("Dalla fonte", "book-open"), "tutor": ("Dal tutor", "sparkles"), "mio": ("Scritto da me", "pencil")}
FONTE = "Foglio 3 · Cinematica 2D"


def stato(s, when=""):
    lab, icn = STATI[s]
    w = f'<small>{when}</small>' if when else ""
    return f'<span class="xst xst-{s}">{ic(icn, "i")}{lab}{w}</span>'


def orig(o):
    lab, icn = ORIG[o]
    return f'<span class="xor xor-{o}">{ic(icn, "i")}{lab}</span>'


def tipo(t):
    lab, icn = TIPI[t]
    return f'<span class="xty">{ic(icn, "i")}{lab}</span>'


def fonte_pill(p, short=False):
    name = "Foglio 3" if short else FONTE
    return f'<button class="fpill" title="Apri la fonte alla pagina {p}">{ic("book-open", "i")}{name} · p. {p}{ic("arrow-up-right", "i")}</button>'


def keypill(state):
    if state == "ok":
        return f'<span class="kp kp-ok">{ic("shield-check", "i")}Chiave verificata dal motore</span>'
    if state == "no":
        return f'<span class="kp kp-no">{ic("triangle-alert", "i")}Chiave della fonte · non verificata</span>'
    return f'<span class="kp kp-unk">{ic("circle-help", "i")}Chiave non disponibile</span>'


# ---------------------------------------------------------------- CSS della tavola
CSS = r"""
/* ---------- tavola VA-04 ---------- */
.mk{display:flex;align-items:center;gap:6px;height:30px;margin:0 0 8px;padding:0 4px;overflow-x:auto;white-space:nowrap;font:500 11.5px/1 var(--font);color:var(--fg3)}
.mk b{font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3);margin:0 2px 0 8px}
.mk a{color:var(--fg2);text-decoration:none;padding:5px 9px;border-radius:999px;border:1px solid var(--line)}
.mk a[aria-current=true]{background:var(--accent-soft);color:var(--fg);border-color:transparent}
@media (min-width:1101px){.win{height:calc(100vh - 70px)}}
.win{height:calc(100vh - 70px)}
.view{display:none;flex:1;min-width:0;gap:12px}.view.on{display:flex}
.pane{min-height:0}
/* stati, origine, tipo: colore + icona + testo */
.xst{display:inline-flex;align-items:center;gap:5px;height:22px;padding:0 8px 0 6px;border-radius:999px;font:600 11.5px/1 var(--font);white-space:nowrap;color:var(--c);background:color-mix(in srgb,var(--c) 13%,transparent);border:1px solid color-mix(in srgb,var(--c) 26%,transparent)}
.xst .i{width:13px;height:13px}.xst small{font:400 11px/1 var(--font);color:var(--fg3);margin-left:2px}
.xst-new{--c:var(--fg2);background:var(--raised);border-color:var(--line2)}.xst-ok{--c:var(--ok)}.xst-redo{--c:var(--err)}.xst-help{--c:var(--warn)}
.xst-unk{--c:var(--fg3);background:transparent;border-style:dashed}
.xor,.xty{display:inline-flex;align-items:center;gap:5px;font:500 12px/1 var(--font);color:var(--fg2);white-space:nowrap}
.xor .i,.xty .i{width:14px;height:14px;color:var(--fg3)}
.xor-fonte .i{color:var(--k-fonte)}.xor-tutor .i{color:var(--accent)}
.fpill{display:inline-flex;align-items:center;gap:5px;height:22px;padding:0 8px;border-radius:7px;background:color-mix(in srgb,var(--k-fonte) 10%,transparent);border:1px solid color-mix(in srgb,var(--k-fonte) 28%,transparent);font:500 12px/1 var(--font);font-variant-numeric:tabular-nums;color:var(--fg);white-space:nowrap}
.fpill .i{width:12px;height:12px;color:var(--k-fonte)}
.kp{display:inline-flex;align-items:center;gap:6px;height:24px;padding:0 10px 0 8px;border-radius:999px;font:600 12px/1 var(--font);white-space:nowrap}
.kp .i{width:14px;height:14px}
.kp-ok{color:var(--ok);background:color-mix(in srgb,var(--ok) var(--soft),transparent)}
.kp-no{color:var(--warn);background:transparent;border:1px dashed color-mix(in srgb,var(--warn) 60%,transparent)}
.kp-unk{color:var(--fg3);border:1px dashed var(--line2)}
.figp{display:inline-flex;align-items:center;gap:5px;font:500 12px/1 var(--font);color:var(--accent)}.figp .i{width:13px;height:13px}
.hint{font:var(--small);color:var(--fg3)}
.sect-h{display:flex;align-items:center;gap:10px;margin:2px 0 8px}
.sect-h h3{white-space:nowrap;font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3)}
.sect-h .sp{flex:1}
/* libreria */
.p-side{width:228px;flex:none;background:var(--bg)}
.lhead .seg button{white-space:nowrap}
.side{flex:1;overflow:auto;padding:8px 8px 10px}
.side .tsec{margin-top:8px}
.side .tr{padding-left:10px}.side .tr::before{display:none}
.side .tr small{margin-left:auto;font:400 11.5px/1 var(--mono);color:var(--fg3)}
.side .tr .i{width:15px;height:15px}
.p-lib{flex:1;min-width:0}
.lib{flex:1;overflow:auto;padding:14px 16px 18px;display:flex;flex-direction:column;gap:14px}
.lhead{display:flex;align-items:flex-end;gap:14px}
.lhead h1{font:var(--heading);letter-spacing:var(--heading-ls)}
.lhead p{font:var(--small);color:var(--fg2);margin-top:4px}
.lhead .sp{flex:1}
.fil{display:flex;gap:6px;align-items:center;flex-wrap:wrap}
.fbtn{display:inline-flex;align-items:center;gap:6px;height:28px;padding:0 10px;border-radius:999px;border:1px solid var(--line2);background:var(--raised);font:500 12.5px/1 var(--font);color:var(--fg2);white-space:nowrap}
.fbtn .i{width:13px;height:13px}.fbtn b{color:var(--fg);font-weight:600}
.sets{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:10px}
.set{position:relative;background:var(--raised);border:1px solid var(--line);border-radius:var(--r-lg);padding:12px 14px;display:flex;flex-direction:column;gap:8px;min-width:0}
.set.sel{border-color:color-mix(in srgb,var(--k-raccolta) 55%,transparent);box-shadow:inset 0 0 0 1px color-mix(in srgb,var(--k-raccolta) 40%,transparent)}
.set .t1{display:flex;align-items:center;gap:7px;font:600 13.5px/1.25 var(--font);color:var(--fg);min-width:0}
.set .t1 span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.set .meta{display:flex;gap:6px;align-items:center;flex-wrap:wrap;font:12px/1 var(--font);color:var(--fg3)}
.scope{font:600 10.5px/1 var(--font);letter-spacing:.05em;text-transform:uppercase;padding:4px 7px;border-radius:6px;background:var(--bg);border:1px solid var(--line2);color:var(--fg2)}
.scope.ver{color:var(--k-esercizio);border-color:color-mix(in srgb,var(--k-esercizio) 40%,transparent)}
.bar{height:6px;border-radius:3px;background:var(--line2);overflow:hidden;display:flex}
.bar i{display:block;height:100%}
.bar .b-ok{background:var(--ok)}.bar .b-help{background:var(--warn)}.bar .b-redo{background:var(--err)}
.set .cnt{display:flex;justify-content:space-between;gap:8px;font:500 11.5px/1.2 var(--font);color:var(--fg3);white-space:nowrap}.set .cnt span{overflow:hidden;text-overflow:ellipsis}
.set .cnt b{color:var(--fg);font:600 12px/1 var(--mono)}
.xt{border:1px solid var(--line);border-radius:var(--r-lg);overflow:hidden;background:var(--surface)}
.xr{display:grid;grid-template-columns:28px minmax(0,1fr) 118px 140px 120px;align-items:center;gap:10px;min-height:42px;padding:0 12px;border-bottom:1px solid var(--line);font:13px/1.3 var(--font)}
.xr:last-child{border-bottom:0}
.xr.h{min-height:30px;background:var(--raised);font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3)}
.xr .n{font:500 12px/1 var(--mono);color:var(--fg3);text-align:right}
.xr .tt{min-width:0;display:flex;flex-direction:column;gap:3px}
.xr .tt b{font-weight:500;color:var(--fg);overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.xr .tt small{font:12px/1.2 var(--font);color:var(--fg3);display:flex;gap:8px;align-items:center;white-space:nowrap;overflow:hidden}
.xr .tt small .i{width:12px;height:12px}
.xr.sel{background:var(--accent-soft);box-shadow:inset 2.5px 0 0 var(--accent)}
.xr .dash{color:var(--fg3);font:12px/1 var(--mono)}
.xr.sk div{height:10px;border-radius:5px;background:var(--raised)}
.p-prev{width:310px;flex:none}
.prev{flex:1;overflow:auto;padding:14px 16px;display:flex;flex-direction:column;gap:12px}
.prev h2{font:var(--title);letter-spacing:var(--title-ls)}
.prev .q{font:var(--body);color:var(--fg)}
.kv{display:flex;flex-direction:column;gap:0}
.kv>div{display:flex;justify-content:space-between;align-items:center;gap:8px;padding:7px 0;border-bottom:1px solid var(--line);font:12.5px/1.2 var(--font)}
.kv>div>span:first-child{color:var(--fg3)}
.box{border-radius:var(--r-md);padding:10px 12px;font:12.5px/18px var(--font);display:flex;gap:10px;align-items:flex-start}
.box .i{width:16px;height:16px;flex:none;margin-top:1px}
.box b{font-weight:600;color:var(--fg)}
.box.warn{background:color-mix(in srgb,var(--warn) 9%,transparent);border:1px solid color-mix(in srgb,var(--warn) 32%,transparent);color:var(--fg2)}.box.warn>.i{color:var(--warn)}
.box.err{background:color-mix(in srgb,var(--err) 9%,transparent);border:1px solid color-mix(in srgb,var(--err) 36%,transparent);color:var(--fg2)}.box.err>.i{color:var(--err)}
.box.info{background:var(--raised);border:1px solid var(--line);color:var(--fg2)}.box.info>.i{color:var(--accent)}
.box.ok{background:color-mix(in srgb,var(--ok) 9%,transparent);border:1px solid color-mix(in srgb,var(--ok) 32%,transparent);color:var(--fg2)}.box.ok>.i{color:var(--ok)}
.box .acts{display:flex;gap:6px;margin-top:8px;flex-wrap:wrap}
.figbox{border:1px dashed var(--line2);border-radius:var(--r-md);padding:10px 12px;display:flex;align-items:center;gap:10px;font:12.5px/1.3 var(--font);color:var(--fg2)}
.figbox .i{width:18px;height:18px;color:var(--fg3)}
/* stato vuoto */
.empty{flex:1;display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;gap:12px;padding:30px}
.empty .ill{width:64px;height:64px;border-radius:20px;display:grid;place-items:center;background:var(--k-esercizio-soft);color:var(--k-esercizio);box-shadow:inset 0 0 0 1px color-mix(in srgb,var(--k-esercizio) 25%,transparent)}
.empty .ill .i{width:30px;height:30px}
.empty h2{font:var(--title)}.empty p{max-width:52ch;color:var(--fg2);font:var(--body)}
.empty .acts{display:flex;gap:8px;flex-wrap:wrap;justify-content:center}
.prog{display:flex;flex-direction:column;gap:8px;padding:12px 14px;border-radius:var(--r-lg);background:var(--raised);border:1px solid var(--line2)}
.prog .l1{display:flex;align-items:center;gap:10px;font:13px/1.3 var(--font);color:var(--fg)}
.prog .l1 .i{width:16px;height:16px;color:var(--accent)}
.prog .l1 .sp{flex:1}
.pbar{height:6px;border-radius:3px;background:var(--line2);overflow:hidden}.pbar i{display:block;height:100%;background:var(--accent);width:var(--p)}
.prog .wins{display:flex;gap:4px}.prog .wins i{flex:1;height:4px;border-radius:2px;background:var(--line2)}.prog .wins i.d{background:var(--accent)}.prog .wins i.c{background:color-mix(in srgb,var(--accent) 45%,transparent)}
/* sessione */
.p-ses{flex:1;min-width:0}
.sesh{display:flex;align-items:center;gap:10px;height:48px;padding:0 12px 0 10px;border-bottom:1px solid var(--line);flex:none}
.sesh .tt{display:flex;flex-direction:column;gap:2px;min-width:0}
.sesh .tt b{font:600 13px/1.2 var(--font);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.sesh .tt small{font:11.5px/1.2 var(--font);color:var(--fg3);white-space:nowrap}
.sesh .sp{flex:1}
.dots{display:flex;gap:4px;align-items:center}
.dots i{width:18px;height:6px;border-radius:3px;background:var(--line2)}
.dots i.ok{background:var(--ok)}.dots i.help{background:var(--warn)}.dots i.redo{background:var(--err)}.dots i.cur{background:var(--accent);box-shadow:0 0 0 2px var(--accent-soft)}
.ses{flex:1;overflow:auto;padding:18px 20px 22px}
.xc{max-width:780px;margin:0 auto;display:flex;flex-direction:column;gap:14px}
.xc.wide{max-width:1000px}
.xc-h{display:flex;align-items:center;gap:6px;flex-wrap:wrap}
.xc-h .sp{flex:1}
.xc h1{font:var(--heading);letter-spacing:var(--heading-ls);display:flex;align-items:baseline;gap:10px}
.xc h1 small{font:500 13px/1 var(--mono);color:var(--fg3)}
.stmt{font:var(--lead);letter-spacing:var(--lead-ls);color:var(--fg);background:var(--raised);border:1px solid var(--line);border-left:3px solid var(--k-esercizio);border-radius:var(--r-md);padding:12px 16px}
.stmt .src{display:block;margin-top:8px;font:var(--small);color:var(--fg3)}
.opts{display:grid;gap:8px}
.opts.two{grid-template-columns:1fr 1fr}
.opt{display:flex;align-items:center;gap:12px;min-height:52px;padding:10px 14px;border-radius:var(--r-md);border:1px solid var(--line2);background:var(--surface);font:15px/1.35 var(--font);color:var(--fg);text-align:left}
.opt kbd{flex:none}
.opt.sel{border-color:var(--accent);background:var(--accent-soft);box-shadow:inset 0 0 0 1px var(--accent)}
.opt.good{border-color:var(--ok);background:color-mix(in srgb,var(--ok) 10%,transparent);box-shadow:inset 0 0 0 1px var(--ok)}
.opt.dim{opacity:.6}
.opt .r{margin-left:auto;display:inline-flex;align-items:center;gap:5px;font:600 12px/1 var(--font);color:var(--ok)}.opt .r .i{width:15px;height:15px}
.opts.two .opt{justify-content:center;font:600 17px/1 var(--font);min-height:64px}
.conf{display:flex;align-items:center;gap:10px;flex-wrap:wrap;font:var(--small);color:var(--fg2)}
.conf .seg button{min-width:34px}
.foot{display:flex;align-items:center;gap:8px;flex-wrap:wrap;padding-top:4px}
.foot .sp{flex:1}
.res{border-radius:var(--r-lg);border:1px solid var(--line2);background:var(--surface);overflow:hidden}
.res-h{display:flex;align-items:center;gap:10px;padding:12px 14px;border-bottom:1px solid var(--line)}
.res-h .big{white-space:nowrap;display:inline-flex;align-items:center;gap:8px;font:600 16px/1 var(--font)}
.res-h .big .i{width:20px;height:20px}
.res-h .big.ok{color:var(--ok)}.res-h .big.part{color:var(--warn)}.res-h .big.ko{color:var(--err)}
.res-h .sp{flex:1}
.res-b{padding:12px 14px;display:flex;flex-direction:column;gap:10px;font:var(--body);color:var(--fg)}
.mast{display:flex;align-items:center;gap:8px;font:12.5px/1 var(--font);color:var(--fg2)}
.mast b{font:600 12.5px/1 var(--mono);color:var(--fg)}
.ta{min-height:120px;border:1px solid var(--line2);border-radius:var(--r-md);background:var(--surface);padding:12px 14px;font:var(--body);color:var(--fg)}
.ta .cur{display:inline-block;width:1.5px;height:17px;background:var(--accent);vertical-align:-3px}
.alt{display:flex;gap:8px;flex-wrap:wrap}
/* passo passo */
.steps{display:flex;flex-direction:column;gap:8px}
.step{display:grid;grid-template-columns:28px 1fr auto;gap:12px;align-items:start;padding:11px 14px;border-radius:var(--r-md);border:1px solid var(--line);background:var(--surface)}
.step .no{width:24px;height:24px;border-radius:50%;display:grid;place-items:center;font:600 12px/1 var(--mono);background:var(--raised);border:1px solid var(--line2);color:var(--fg2)}
.step .f{font-size:17px;color:var(--fg)}
.step .tx{font:var(--small);color:var(--fg2);margin-top:4px}
.step.hid{border-style:dashed;border-color:var(--line2);background:var(--raised);align-items:center}
.step.hid .tx{margin:0;color:var(--fg3)}
.vchk{display:inline-flex;align-items:center;gap:5px;font:600 11.5px/1 var(--font);color:var(--ok);white-space:nowrap}.vchk .i{width:14px;height:14px}
/* dock assistente */
.p-dock{width:320px;flex:none}
.dock-h{display:flex;align-items:center;gap:8px;height:48px;padding:0 10px 0 12px;border-bottom:1px solid var(--line);flex:none;font:600 13px/1 var(--font)}
.dock-h .owl{width:22px;height:22px;border-radius:7px}.dock-h .owl .i{width:13px;height:13px}
.dock-h .sp{flex:1}
.dock-b{flex:1;overflow:auto;padding:12px;display:flex;flex-direction:column;gap:12px}
.look{display:inline-flex;align-items:center;gap:6px;height:24px;padding:0 10px;border-radius:999px;background:var(--raised);border:1px solid var(--line);font:500 11.5px/1 var(--font);color:var(--fg2);align-self:flex-start;max-width:100%;overflow:hidden;white-space:nowrap;text-overflow:ellipsis}
.look .i{width:13px;height:13px;flex:none}
.sugg{display:flex;flex-direction:column;gap:6px}
.sugg button{text-align:left;padding:8px 10px;border-radius:var(--r-sm);border:1px solid var(--line);background:var(--surface);font:12.5px/1.3 var(--font);color:var(--fg2)}
.dock .comp{margin:0 12px 12px;flex:none;border:1px solid color-mix(in srgb,var(--warn) 45%,var(--line2));border-radius:var(--r-md);background:var(--raised);min-height:48px;display:flex;align-items:center;gap:8px;padding:6px 8px 6px 12px;color:var(--fg3);font:var(--small)}
.dock .comp span{flex:1}.dock .comp .go{width:30px;height:30px;border-radius:50%;background:var(--raised);border:1px solid var(--line2);color:var(--fg2);display:grid;place-items:center}.dock .comp .go .i{width:16px;height:16px}
.comp-n{margin:-6px 12px 10px;font:11.5px/1.3 var(--font);color:var(--warn);display:flex;gap:6px;align-items:center}.comp-n .i{width:13px;height:13px}
/* foto */
.stepper{display:flex;align-items:center;gap:6px;font:500 12.5px/1 var(--font);color:var(--fg3);flex-wrap:wrap}
.stepper span{display:inline-flex;align-items:center;gap:6px}
.stepper em{font-style:normal;width:20px;height:20px;border-radius:50%;display:grid;place-items:center;font:600 11px/1 var(--mono);border:1px solid var(--line2)}
.stepper .d{color:var(--fg2)}.stepper .d em{background:var(--ok);color:var(--onacc);border-color:transparent}
.stepper .c{color:var(--fg)}.stepper .c em{background:var(--accent);color:var(--onacc);border-color:transparent}
.stepper .ln{width:22px;height:1px;background:var(--line2)}
.stepper .e{color:var(--err)}.stepper .e em{background:var(--err);color:var(--onacc);border-color:transparent}
.drop{border:1.5px dashed var(--line2);border-radius:var(--r-lg);background:var(--surface);min-height:230px;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:10px;text-align:center;padding:24px}
.drop .ill{width:52px;height:52px;border-radius:16px;display:grid;place-items:center;background:var(--accent-soft);color:var(--accent)}.drop .ill .i{width:26px;height:26px}
.drop h3{font:var(--title)}.drop p{color:var(--fg2);font:var(--small);max-width:46ch}
.split{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1.15fr);gap:14px;align-items:start}
.photo{border:1px solid var(--line2);border-radius:var(--r-lg);overflow:hidden;background:var(--raised)}
.photo .ph-h{display:flex;align-items:center;gap:8px;padding:8px 10px;border-bottom:1px solid var(--line);font:12px/1 var(--font);color:var(--fg2)}
.photo .ph-h .i{width:14px;height:14px}.photo .ph-h .sp{flex:1}
.photo svg{display:block;width:100%;height:auto}
.trs{border:1px solid var(--line2);border-radius:var(--r-lg);background:var(--surface);overflow:hidden}
.trs-h{display:flex;align-items:center;gap:8px;padding:8px 12px;border-bottom:1px solid var(--line);font:600 12.5px/1 var(--font);color:var(--fg)}
.trs-h .sp{flex:1}.trs-h small{font:400 12px/1 var(--font);color:var(--fg3)}
.trs-b{padding:10px 14px;font:14px/1.9 var(--mono);color:var(--fg)}
.trs-b .ln{display:flex;gap:12px}.trs-b .ln u{text-decoration:none;color:var(--fg3);width:16px;flex:none;text-align:right;font-size:11.5px}
.dub{background:color-mix(in srgb,var(--warn) 20%,transparent);border-bottom:2px solid var(--warn);border-radius:3px;padding:0 2px}
.dub sup,.cit sup{font:700 9.5px/1 var(--font);margin-left:2px;vertical-align:4px}
.dub sup{color:var(--warn)}
.cit{border-radius:3px;padding:0 2px;background:color-mix(in srgb,var(--cc) 16%,transparent);box-shadow:inset 0 -2px 0 var(--cc)}
.cit sup{color:var(--cc)}
.cb{display:inline-grid;place-items:center;min-width:18px;height:18px;padding:0 4px;border-radius:5px;font:700 10.5px/1 var(--font);color:var(--onacc);background:var(--cc);margin-right:6px;vertical-align:1px}
.c1{--cc:var(--s0)}.c2{--cc:var(--s5)}.c3{--cc:var(--warn)}
.dubl{display:flex;flex-direction:column;gap:6px;padding:10px 12px;border-top:1px solid var(--line);background:var(--raised)}
.dubl>div{display:flex;align-items:center;gap:8px;font:12.5px/1.3 var(--font);color:var(--fg2);flex-wrap:wrap}
.dubl .nb{width:18px;height:18px;border-radius:50%;display:grid;place-items:center;background:var(--warn);color:var(--onacc);font:700 10.5px/1 var(--font);flex:none}
.dubl .sp{flex:1}.dubl .dt{min-width:0}
.crit{display:flex;flex-direction:column}
.split.es{grid-template-columns:minmax(0,.8fr) minmax(0,1.35fr)}
.cr .vchk{display:flex;margin-top:4px;font-weight:500}
.cr{display:grid;grid-template-columns:22px 104px minmax(0,1fr) auto;gap:10px;align-items:start;padding:10px 14px;border-bottom:1px solid var(--line);font:13px/1.4 var(--font)}
.cr:last-child{border-bottom:0}
.cr>.i{width:18px;height:18px;margin-top:1px}
.cr .nm{font-weight:600;color:var(--fg)}
.cr .nm small{display:block;font:400 11.5px/1.3 var(--font);color:var(--fg3);margin-top:2px}
.cr q{quotes:"«" "»";font:13px/1.5 var(--mono);color:var(--fg)}
.cr .why{display:block;color:var(--fg2);font:12.5px/1.4 var(--font);margin-top:3px}
.cr.eng{background:color-mix(in srgb,var(--ok) 5%,transparent)}
.ok-c{color:var(--ok)}.part-c{color:var(--warn)}.ko-c{color:var(--err)}
.conf-meter{display:flex;align-items:center;gap:8px;font:12px/1 var(--font);color:var(--fg3)}
.conf-meter b{font:600 12px/1 var(--mono);color:var(--fg)}
.optC{display:flex;align-items:center;gap:8px;font:12px/1.3 var(--font);color:var(--fg3);padding:8px 10px;border:1px dashed var(--line2);border-radius:var(--r-sm)}
.optC .i{width:14px;height:14px;flex:none}.optC b{color:var(--fg2);font-weight:600}
.skel{display:flex;flex-direction:column;gap:12px;padding:14px}
.skel i{display:block;height:11px;border-radius:6px;background:var(--raised)}
.spin{animation:sp 1.2s linear infinite}@keyframes sp{to{transform:rotate(360deg)}}
/* vault */
.task{border:1px solid var(--line2);border-left:3px solid var(--k-esercizio);border-radius:var(--r-lg);background:var(--raised);overflow:hidden;margin:12px 0}
.task-h{display:flex;align-items:center;gap:8px;padding:8px 10px 8px 12px;border-bottom:1px solid var(--line);background:color-mix(in srgb,var(--surface) 65%,var(--raised));flex-wrap:wrap}
.task-h .tt{font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3)}
.task-h .sp{flex:1}
.task-b{padding:12px 16px;font:var(--body);color:var(--fg)}
.task-b ol{margin:8px 0 0;padding-left:22px}
.slot{border:1px dashed var(--line2);border-radius:var(--r-md);padding:12px 14px;margin:10px 0;font:var(--body);color:var(--fg3)}
.slot.fill{border-style:solid;border-color:var(--line);background:var(--surface);color:var(--fg)}
.slot .lab{display:flex;align-items:center;gap:8px;font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3);margin-bottom:6px}
.slot .lab .sp{flex:1}
.slot .lab .pill{text-transform:none;letter-spacing:0}
.slot pre{margin:0;font:13.5px/1.75 var(--mono);color:var(--fg);white-space:pre-wrap}
.att{display:flex;flex-direction:column;gap:6px}
.at{background:var(--raised);border:1px solid var(--line);border-radius:var(--r-md);padding:9px 11px;display:flex;flex-direction:column;gap:6px}
.at .l1{display:flex;align-items:center;gap:8px;font:12.5px/1.2 var(--font);color:var(--fg2)}
.at .l1 .sp{flex:1}.at .l1 b{color:var(--fg);font-weight:600}
.at .q2{font:12px/1.45 var(--mono);color:var(--fg2)}
.thumb{width:44px;height:56px;border-radius:6px;overflow:hidden;border:1px solid var(--line2);flex:none}
.thumb svg{width:100%;height:100%;display:block}
.emb-x{display:grid;grid-template-columns:20px minmax(0,1fr) auto auto;gap:10px;align-items:center;padding:9px 12px;border:1px solid var(--line);border-left:3px solid var(--k-esercizio);border-radius:var(--r-md);background:var(--raised);margin:6px 0;font:13.5px/1.3 var(--font)}
.emb-x .t{display:flex;flex-direction:column;gap:3px;min-width:0}
.emb-x .t b{font-weight:500;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.emb-x .t small{font:12px/1.2 var(--font);color:var(--fg3);display:flex;gap:8px;align-items:center;white-space:nowrap;overflow:hidden}
.note-wrap{max-width:720px;margin:0 auto;padding:18px 26px 26px}
.note-wrap h1{font:var(--display);letter-spacing:var(--display-ls);margin:0 0 8px}
.note-wrap h2{font:var(--title);margin:18px 0 6px}
.props{display:flex;flex-wrap:wrap;gap:6px;align-items:center;padding:6px 0 12px;border-bottom:1px solid var(--line);margin-bottom:8px}
/* confronto A e C */
.cmpw{flex:1;overflow:auto;padding:16px 18px 22px;display:flex;flex-direction:column;gap:14px}
.cmph h1{font:var(--heading);letter-spacing:var(--heading-ls)}
.cmph p{color:var(--fg2);font:var(--body);margin-top:4px;max-width:96ch}
.cmpg{display:grid;grid-template-columns:1fr 1fr;gap:14px;align-items:stretch}
.opt-col{border:1px solid var(--line2);border-radius:var(--r-xl);background:var(--surface);display:flex;flex-direction:column;overflow:hidden;min-width:0}
.opt-col.rec{border-color:color-mix(in srgb,var(--accent) 55%,transparent);box-shadow:inset 0 0 0 1px color-mix(in srgb,var(--accent) 30%,transparent)}
.oc-h{display:flex;align-items:center;gap:10px;padding:12px 14px;border-bottom:1px solid var(--line);background:var(--raised)}
.oc-h .tag{font:700 13px/1 var(--mono);padding:6px 8px;border-radius:8px;background:var(--bg);border:1px solid var(--line2)}
.oc-h b{font:600 14px/1.3 var(--font)}
.oc-h .sp{flex:1}
.oc-b{padding:14px;display:flex;flex-direction:column;gap:12px;flex:1}
.mini{border:1px solid var(--line);border-radius:var(--r-lg);background:var(--bg);overflow:hidden}
.mini .mh{display:flex;align-items:center;gap:8px;height:34px;padding:0 10px;border-bottom:1px solid var(--line);font:600 12px/1 var(--font);color:var(--fg2)}
.mini .mh .i{width:14px;height:14px}.mini .mh .sp{flex:1}
.mini .mb{padding:8px}
.mini .tr{height:26px}
.cmpt{width:100%;border-collapse:collapse;font:12.5px/1.35 var(--font)}
.cmpt td{padding:7px 0;border-top:1px solid var(--line);vertical-align:top;color:var(--fg)}
.cmpt td:first-child{color:var(--fg3);width:34%;padding-right:10px}
.toast{display:flex;align-items:center;gap:10px;padding:9px 12px;border-radius:var(--r-md);background:var(--float);border:1px solid var(--line2);box-shadow:var(--sh-float);font:12.5px/1.3 var(--font);color:var(--fg)}
.toast .i{width:16px;height:16px;color:var(--ok)}.toast .sp{flex:1}
.newb{font:700 9.5px/1 var(--font);letter-spacing:.06em;text-transform:uppercase;color:var(--accent);background:var(--accent-soft);padding:3px 6px;border-radius:5px;margin-left:auto}
.propc{border:1px solid var(--line2);border-left:3px solid var(--gold);border-radius:var(--r-md);background:var(--raised);padding:10px 12px;display:flex;flex-direction:column;gap:8px}
.propc .ph2{display:flex;align-items:center;gap:6px;font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--gold)}
.propc .ph2 .i{width:13px;height:13px}
.propc ul{margin:0;padding-left:18px;font:12.5px/1.6 var(--font);color:var(--fg2)}
.recb{font:600 11px/1 var(--font);color:var(--accent);background:var(--accent-soft);padding:5px 8px;border-radius:999px;white-space:nowrap}
.ghost-row{opacity:.5}
/* risposte a 760 */
.dr-btn{display:none}
@media (max-width:1300px){.p-prev{width:290px}}
@media (max-width:900px){
 .mk{margin-bottom:6px}
 .p-side,.p-prev,.p-dock{position:absolute;top:12px;bottom:12px;z-index:30;box-shadow:var(--sh-float);transition:transform var(--d-slow) var(--spring);background:var(--surface)}
 .p-side{left:12px;width:280px;transform:translateX(calc(-100% - 24px))}
 .p-prev,.p-dock{right:12px;width:320px;transform:translateX(calc(100% + 24px))}
 .d-tree .p-side,.d-right .p-prev,.d-right .p-dock{transform:none}
 .dr-btn{display:inline-flex}
 .sets{grid-template-columns:1fr}
 .xr{grid-template-columns:24px minmax(0,1fr) 108px;gap:8px}.xr>:nth-child(3),.xr>:nth-child(4){display:none}
 .split,.split.es,.cmpg{grid-template-columns:1fr}
 .cr{grid-template-columns:20px minmax(0,1fr)}.cr .nm{grid-column:2}.cr>div:nth-child(3){grid-column:2}.cr>:nth-child(4){grid-column:2}
 .lhead{flex-wrap:wrap}.ses{padding:14px 12px}.hide-s{display:none!important}
 .sesh .dots{display:none}
 .note-wrap{padding:14px 14px 20px}
}
"""


# ---------------------------------------------------------------- pezzi comuni
def pane(cls, inner, label):
    return f'<section class="pane {cls}" aria-label="{label}">{inner}</section>'


def row(n, title, t, concept, o, page, s, extra, sel=False, unk=False):
    sub = f'{ic("compass", "i")}{concept}'
    if extra == "fig":
        sub += f'<span class="figp">{ic("image", "i")}figura a p. {page}</span>'
    if extra == "keyno":
        sub += f'<span class="kp-no" style="border:0;color:var(--warn);font-weight:600">chiave non verificata</span>'
    fp = fonte_pill(page, True) if page else orig(o)
    st = stato("unk") if unk else stato(s)
    num = f'<span class="n">{n}</span>' if n else f'<span>{kic("esercizio")}</span>'
    return (f'<div class="xr{" sel" if sel else ""}">{num}<div class="tt"><b>{title}</b><small>{sub}</small></div>'
            f'{tipo(t)}{fp}{st}</div>')


def xhead():
    return ('<div class="xr h"><span>N.</span><span>Esercizio</span><span>Tipo</span><span>Origine · fonte</span>'
            '<span>Stato</span></div>')


def side(sel="foglio", unk=False, empty=False, running=False):
    def tr(icon_html, label, trail="", cls=""):
        return f'<div class="tr {cls}" style="--d:0">{icon_html}<span class="lb">{label}</span>{trail}</div>'
    if empty:
        body = (Q.section("--s2", "Geometria", 0)
                + tr(ic("layers", "i", "color:var(--fg3)"), "Tutti gli esercizi", "<small>0</small>", "sel")
                + f'<div class="tsec">Raccolte</div><div class="hint" style="padding:2px 10px 8px">Nessuna raccolta.</div>'
                + f'<div class="tsec">Pratica</div>' + tr(ic("sparkles", "i", "color:var(--accent)"), "Pratica generata", "<small>pronta</small>"))
    else:
        n = lambda x: "<small>—</small>" if unk else f"<small>{x}</small>"
        body = (Q.section("--s1", "Fisica 1", 27)
                + tr(ic("layers", "i", "color:var(--fg3)"), "Tutti gli esercizi", "<small>27</small>")
                + tr(kic("esercizio"), "Sciolti", "<small>4</small>")
                + '<div class="tsec">Raccolte</div>'
                + tr(kic("raccolta"), FONTE, n("6/9"), "sel" if sel == "foglio" else "")
                + tr(kic("raccolta"), "Mazzoldi cap. 2 · esercizi", n("3/14"))
                + tr(kic("raccolta"), "Verifica · Moto parabolico", n("0/6"))
                + tr(kic("raccolta"), "Ripasso per l'esame", n("11/20"))
                + ('<div class="tr" style="--d:0;color:var(--fg3)">' + ic("loader", "i spin", "color:var(--accent)")
                   + '<span class="lb">Foglio 4 · Dinamica</span><small>8…</small></div>' if running else "")
                + '<div class="tsec">Cartelle del vault</div>'
                + tr(ic("folder", "i", "color:var(--fg3)"), "Dalle fonti / Foglio 3 · Cinematica 2D", "<small>9</small>")
                + tr(ic("folder", "i", "color:var(--fg3)"), "Dalle fonti / Mazzoldi cap. 2", "<small>14</small>")
                + '<div class="tsec">Pratica</div>'
                + tr(ic("sparkles", "i", "color:var(--accent)"), "Pratica generata", "<small>5 oggi</small>"))
    head = (f'<div class="tree-h"><div class="tfilter">{ic("search", "i")}<span>Filtra esercizi…</span></div>'
            f'<button class="ibtn s" title="Nuova raccolta" aria-label="Nuova raccolta">{ic("plus", "i")}</button></div>')
    return pane("p-side", f'{head}<div class="side">{body}</div>', "Raccolte e cartelle")


def subj_seg(active="Fisica 1"):
    b = "".join(f'<button aria-pressed="{"true" if s == active else "false"}">{s}</button>' for s in ("Analisi 1", "Fisica 1", "Geometria"))
    return f'<div class="seg">{b}</div>'


def lib_head(subject="Fisica 1", count="27 esercizi · 4 raccolte", empty=False):
    if empty:
        return (f'<div class="lhead"><div><h1>Esercizi</h1><p>{count}</p></div><span class="sp"></span>{subj_seg(subject)}</div>'
                f'<div class="fil"><button class="btn s dr-btn" data-drawer="d-tree">{ic("menu", "i")}Raccolte</button></div>')
    return (f'<div class="lhead"><div><h1>Esercizi</h1><p>{count} · lo stato viene dai tuoi tentativi, la chiave dal motore</p></div>'
            f'<span class="sp"></span>{subj_seg(subject)}</div>'
            f'<div class="fil"><button class="btn s dr-btn" data-drawer="d-tree">{ic("menu", "i")}Raccolte</button>'
            f'<span class="fbtn">{ic("filter", "i")}Tipo: <b>tutti</b></span><span class="fbtn">Stato: <b>tutti</b></span>'
            f'<span class="fbtn">Origine: <b>tutte</b></span><span class="sp" style="flex:1"></span>'
            f'<button class="btn s ghost hide-s">{ic("sparkles", "i")}Chiedi al tutor nuovi esercizi</button>'
            f'<button class="btn s dr-btn" data-drawer="d-right">{ic("panel-right", "i")}Anteprima</button>'
            f'<button class="btn s pri">{ic("play", "i")}Inizia la raccolta</button></div>')


def set_card(title, scope, src, ok, help_, redo, total, sel=False, unk=False, ver=False):
    done = ok + help_ + redo
    w = lambda k: f"{100 * k / total:.1f}%"
    bar = ('<div class="bar" style="background:transparent;border:1px dashed var(--line2)"></div>' if unk else
           f'<div class="bar"><i class="b-ok" style="width:{w(ok)}"></i><i class="b-help" style="width:{w(help_)}"></i><i class="b-redo" style="width:{w(redo)}"></i></div>')
    cnt = (f'<div class="cnt"><span>stato non disponibile</span><b>—/{total}</b></div>' if unk else
           f'<div class="cnt"><span>svolti{" · " + str(redo) + " da rifare" if redo else ""}</span><b>{done}/{total}</b></div>')
    return (f'<div class="set{" sel" if sel else ""}"><div class="t1">{kic("raccolta")}<span>{title}</span></div>'
            f'<div class="meta"><span class="scope{" ver" if ver else ""}">{scope}</span>{src}</div>{bar}{cnt}</div>')


def sets(unk=False):
    return ('<div class="sets">'
            + set_card(FONTE, "foglio", fonte_pill(1, True).replace(" · p. 1", ""), 4, 1, 1, 9, True, unk)
            + set_card("Mazzoldi cap. 2 · esercizi", "foglio", '<span class="xor">' + ic("book-open", "i") + "Mazzoldi</span>", 2, 1, 0, 14, unk=unk)
            + set_card("Verifica · Moto parabolico", "verifica", '<span class="xor">' + ic("compass", "i") + "Moto del proiettile</span>", 0, 0, 0, 6, unk=unk, ver=True)
            + set_card("Ripasso per l'esame", "libera", "", 8, 2, 1, 20, unk=unk)
            + "</div>")


def preview(unk=False):
    key = keypill("unk") if unk else keypill("no")
    st = stato("unk") if unk else stato("new")
    body = f"""<div class="xc-h">{Q.kic("esercizio")}<span class="t-eyebrow fg3">Es. 7 · {FONTE}</span></div>
<h2>Salto del fosso</h2>
<div class="q">Un'auto salta un fosso largo 8,0 m; la sponda d'arrivo è 1,2 m più in basso di quella di partenza. Qual è la minima velocità orizzontale per non cadere nel fosso?</div>
<div class="figbox">{ic("image", "i")}<span>Il testo rimanda a una figura.<br><a class="figp" href="#">Vedi la figura a pagina 2 {ic("arrow-up-right", "i")}</a></span></div>
<div class="kv"><div><span>Tipo</span>{tipo("num")}</div><div><span>Concetto</span><span class="xor">{ic("compass", "i")}Moto del proiettile</span></div>
<div><span>Origine</span>{orig("fonte")}</div><div><span>Fonte</span>{fonte_pill(2, True)}</div><div><span>Stato</span>{st}</div><div><span>Chiave</span>{key}</div></div>"""
    if unk:
        body += f'<div class="box err">{ic("cloud-off", "i")}<div><b>Non riesco a leggere i tentativi.</b> Stato e chiave non sono disponibili: non vuol dire «nuovo» né «senza chiave».<div class="acts"><button class="btn xs">{ic("refresh-cw", "i")}Riprova</button></div></div></div>'
    else:
        body += (f'<div class="box warn">{ic("triangle-alert", "i")}<div><b>Chiave della fonte: 16 m/s, non verificata.</b> '
                 f'Il motore non ricostruisce il problema senza la figura: l\'esito si mostrerà «non verificato» finché non confermi i dati.'
                 f'<div class="acts"><button class="btn xs">{ic("sigma", "i")}Conferma i dati al motore</button></div></div></div>')
    body += (f'<div class="foot"><button class="btn s acc">{ic("play", "i")}Risolvi</button>'
             f'<button class="btn s">{ic("notebook", "i")}Apri nel quaderno</button></div>')
    head = (f'<div class="obar"><span class="t-eyebrow fg3">Anteprima</span><span class="sp"></span>'
            f'<button class="ibtn s dr-btn" data-drawer="d-right" aria-label="Chiudi">{ic("x", "i")}</button></div>')
    return pane("p-prev", head + f'<div class="prev">{body}</div>', "Anteprima dell'esercizio")


def library(mode="pieno"):
    unk = mode == "nd"
    rows = "".join(row(*r, sel=(r[0] == "7"), unk=unk) for r in FOGLIO)
    loose = "".join(row(*r, unk=unk) for r in SCIOLTI)
    banner = ""
    if unk:
        banner = (f'<div class="box err">{ic("cloud-off", "i")}<div><b>Lo stato degli esercizi non è disponibile.</b> '
                  f'Non riesco a leggere lo storico dei tentativi (database occupato da un\'altra finestra). Gli esercizi ci sono; '
                  f'«non disponibile» non vuol dire «nuovo».<div class="acts"><button class="btn xs">{ic("refresh-cw", "i")}Riprova</button></div></div></div>')
    if mode == "corso":
        banner = (f'<div class="prog"><div class="l1">{ic("loader", "i spin")}<span>Leggo gli esercizi di <b>Foglio 4 · Dinamica.pdf</b> · 2 finestre di 5 lette (40%), leggo la 3ª · 8 esercizi ritagliati finora</span>'
                  f'<span class="sp"></span><button class="btn xs ghost">Interrompi</button></div>'
                  f'<div class="wins"><i class="d"></i><i class="d"></i><i class="c"></i><i></i><i></i></div>'
                  f'<span class="hint">Il testo di ogni esercizio è ritagliato dalla fonte dal codice; i numerati non trovati diventano un dubbio della fonte.</span></div>')
    sec = (f'<div><div class="sect-h"><h3>{FONTE}</h3><span class="scope">foglio</span>{fonte_pill(1)}<span class="sp"></span>'
           f'<span class="hint hide-s">Cartella «Dalle fonti / {FONTE}»</span></div><div class="xt">{xhead()}{rows}</div></div>'
           f'<div><div class="sect-h"><h3>Sciolti</h3><span class="hint">esercizi fuori da ogni raccolta</span></div><div class="xt">{xhead()}{loose}</div></div>')
    if mode == "corso":
        sk = "".join('<div class="xr sk"><div></div><div style="width:70%"></div><div></div><div></div><div></div><div></div></div>' for _ in range(3))
        sec += (f'<div><div class="sect-h"><h3>Foglio 4 · Dinamica</h3><span class="scope">foglio</span>'
                f'<span class="xst xst-new">{ic("loader", "i spin")}in lettura</span></div><div class="xt">{xhead()}{sk}</div></div>')
    lib = f'<div class="obar" style="display:none"></div><div class="lib">{lib_head()}{banner}{sets(unk)}{sec}</div>'
    return side(unk=unk, running=mode == "corso") + pane("p-lib", lib, "Libreria degli esercizi") + preview(unk)


def library_empty():
    lib = (f'<div class="lib">{lib_head("Geometria", "0 esercizi", True)}<div class="empty"><div class="ill">{kic("esercizio", "lg")}</div>'
           '<h2>Nessun esercizio in Geometria</h2>'
           '<p>Gli esercizi arrivano dalle fonti che carichi (fogli, libri, temi d\'esame) o dal tutor. '
           'Le 2 fonti di Geometria sono di sola teoria: non c\'è niente da ritagliare.</p>'
           f'<div class="acts"><button class="btn pri">{ic("book-plus", "i")}Aggiungi un foglio di esercizi</button>'
           f'<button class="btn">{ic("sparkles", "i")}Chiedi al tutor di proporne</button></div>'
           f'<span class="hint">Intanto la <b>pratica generata</b> sui concetti in scadenza è pronta (5 esercizi).</span></div></div>')
    return side(empty=True) + pane("p-lib", lib, "Libreria degli esercizi")


# ---------------------------------------------------------------- sessione
def dock(look="Es. 3 · Sasso dal balcone"):
    b = (f'<span class="look">{ic("eye", "i")}Sta guardando: {look}</span>'
         f'<div class="box warn">{ic("life-buoy", "i")}<div><b>Chiedere al tutor vale come aiuto.</b> Con un esercizio aperto, '
         f'anche in «Verifica conoscenza», una domanda qui segna il tentativo come <b>aiutato</b>: non conta come padronanza.</div></div>'
         '<div class="hint">Puoi chiedere senza perdere l\'esercizio. Per esempio:</div>'
         '<div class="sugg"><button>Da dove parto?</button><button>Controlla solo l\'impostazione</button><button>Ricordami la legge oraria verticale</button></div>')
    comp = (f'<div class="comp"><span>Chiedi al tutor…</span><button class="go" aria-label="Invia">{ic("arrow-up", "i")}</button></div>'
            f'<div class="comp-n">{ic("life-buoy", "i")}L\'invio segna l\'esercizio come aiutato</div>')
    head = (f'<div class="dock-h"><span class="owl">{ic("sparkles", "i")}</span>Assistente<span class="sp"></span>'
            f'<button class="ibtn s dr-btn" data-drawer="d-right" aria-label="Chiudi">{ic("x", "i")}</button>'
            f'<button class="ibtn s hide-s" aria-label="Comprimi">{ic("panel-right", "i")}</button></div>')
    return pane("p-dock dock", head + f'<div class="dock-b">{b}</div>' + comp, "Assistente")


def sesh(n, total=9, cur=3, setname=FONTE, extra=""):
    marks = ["ok", "ok", "redo", "help", "ok", "ok", "", "", ""]
    d = "".join(f'<i class="{"cur" if i + 1 == cur else marks[i]}"></i>' for i in range(total))
    return (f'<div class="sesh"><button class="btn s ghost">{ic("arrow-left", "i")}<span class="hide-s">Libreria</span></button>'
            f'<div class="tt"><b>{setname}</b><small>Esercizio {n} di {total}</small></div><div class="dots">{d}</div>'
            f'<span class="sp"></span>{extra}<button class="btn s dr-btn" data-drawer="d-right">{ic("sparkles", "i")}Assistente</button></div>')


def card_head(t, concept, o, page, key):
    fp = fonte_pill(page) if page else ""
    return (f'<div class="xc-h">{tipo(t)}<span class="xor">{ic("compass", "i")}{concept}</span>{orig(o)}{fp}'
            f'<span class="sp"></span>{key}</div>')


def conf(n=None):
    b = "".join(f'<button aria-pressed="{"true" if n == i else "false"}">{i}</button>' for i in range(1, 6))
    return f'<div class="conf"><span>Quanto sei sicuro? (obbligatorio)</span><span class="fg3">per niente</span><div class="seg">{b}</div><span class="fg3">certissimo</span></div>'


def session(card, dock_look="Es. 3 · Sasso dal balcone", n=3, cur=3, setname=FONTE, total=9, extra=""):
    main = sesh(n, total, cur, setname, extra) + f'<div class="ses">{card}</div>'
    return pane("p-ses", main, "Esercizio") + dock(dock_look)


def card_vf():
    c = f"""<div class="xc">{card_head("vf", "Moto del proiettile", "fonte", 1, keypill("ok"))}
<h1>Velocità nel punto più alto <small>Es. 1</small></h1>
<div class="stmt">Nel moto parabolico senza attrito, nel punto più alto della traiettoria la velocità del proiettile è nulla.<span class="src">Testo ritagliato dalla fonte · {FONTE}, p. 1</span></div>
<div class="opts two"><button class="opt dim"><kbd>V</kbd>Vero</button><button class="opt good"><kbd>F</kbd>Falso<span class="r">{ic("check", "i")}la tua risposta</span></button></div>
<div class="res"><div class="res-h"><span class="big ok">{ic("circle-check", "i")}Corretto</span><span class="sp"></span><span class="kp kp-ok">{ic("shield-check", "i")}verificato dal motore</span></div>
<div class="res-b"><span>Nel punto più alto si annulla solo {it("<i>v</i><sub><i>y</i></sub>")}; resta {it("<i>v</i><sub><i>x</i></sub> = <i>v</i><sub>0</sub> cos <i>θ</i>")}. Con {it("<i>v</i><sub>0</sub>")} = 20 m/s e {it("<i>θ</i>")} = 45° vale {dec(V_TOP, 1)} m/s.</span>
<div class="mast">Padronanza di Moto del proiettile <b>74%</b>{ic("arrow-right", "i sm")}<b style="color:var(--ok)">77%</b><span class="fg3">· sicurezza dichiarata 4 su 5</span></div></div></div>
<div class="foot"><button class="btn s">{ic("notebook-pen", "i")}Apri nel quaderno</button><span class="sp"></span><button class="btn pri">Prossimo esercizio{ic("arrow-right", "i")}</button></div></div>""".replace(",", ",", 1)
    return session(c, "Es. 1 · Velocità nel punto più alto", 1, 1)


def card_choice():
    opts = [("A", "0"), ("B", '<span class="frac"><span>1</span><span>2</span></span>'), ("C", "1"), ("D", "+∞")]
    o = "".join(f'<button class="opt{" sel" if k == "B" else ""}"><kbd>{k}</kbd>{it(v)}</button>' for k, v in opts)
    c = f"""<div class="xc">{card_head("scelta", "Limiti notevoli", "tutor", None, keypill("ok"))}
<h1>Un limite notevole <small>Pratica · Analisi 1</small></h1>
<div class="stmt">Quanto vale {it('lim<sub><i>x</i>→0</sub> <span class="frac"><span>1 − cos <i>x</i></span><span><i>x</i><sup>2</sup></span></span>')}?<span class="src">Proposto dal tutor · la chiave è un risultato del motore e coincide con un'opzione</span></div>
<div class="opts">{o}</div>
<span class="hint">Tasti 1-9 o frecce per scegliere, Invio per inviare</span>
{conf(3)}
<div class="foot"><div class="alt"><button class="btn s">{ic("list-ordered", "i")}Passo passo<span class="fg3">· vale come aiuto</span></button></div><span class="sp"></span><button class="btn pri">Invia</button></div></div>"""
    return session(c, "Un limite notevole", 2, 2, "Pratica generata · Analisi 1", 5)


def card_theory():
    c = f"""<div class="xc">{card_head("teoria", "Teorema di Lagrange", "tutor", None, '<span class="kp kp-unk">' + ic("file-text", "i") + "Valutata per criteri</span>")}
<h1>Il teorema di Lagrange <small>Verifica · Analisi 1</small></h1>
<div class="stmt">Enuncia il teorema di Lagrange (del valor medio) e spiega perché serve la continuità su tutto {it("[<i>a</i>, <i>b</i>]")} e non solo la derivabilità in {it("(<i>a</i>, <i>b</i>)")}.<span class="src">Risposta aperta · criteri: enunciato, ipotesi, ruolo della continuità. Il valutatore cita le tue parole; il codice controlla che le citazioni ci siano.</span></div>
<div class="ta">Se f è continua in [a, b] e derivabile in (a, b), esiste c in (a, b) tale che f'(c) = (f(b) − f(a)) / (b − a). La continuità agli estremi serve perché senza di essa la corda può non avere una tangente parallela: per esempio se f salta in b<span class="cur"></span></div>
<div class="alt"><button class="btn s">{ic("camera", "i")}Rispondi in foto</button><span class="hint" style="align-self:center">Hai scritto su carta? Una foto basta: la trascrizione la confermi tu.</span></div>
{conf()}
<div class="foot"><span class="hint">Scegli quanto sei sicuro (1-5) prima di inviare</span><span class="sp"></span><button class="btn pri" disabled>Invia</button></div></div>"""
    return session(c, "Il teorema di Lagrange", 3, 3, "Verifica · Analisi 1", 6)


def card_steps():
    st = [
        ('∫ <i>x</i> e<sup><i>x</i></sup> d<i>x</i> = <i>x</i> e<sup><i>x</i></sup> − ∫ e<sup><i>x</i></sup> d<i>x</i>',
         "Per parti con f = x (si deriva) e g′ = eˣ (si integra).", "uguale al testo"),
        ('= <i>x</i> e<sup><i>x</i></sup> − e<sup><i>x</i></sup> = (<i>x</i> − 1) e<sup><i>x</i></sup>', "La primitiva di eˣ è eˣ; si raccoglie eˣ.",
         "equivalente al passo 1"),
    ]
    rows = "".join(f'<div class="step"><span class="no">{i + 1}</span><div><div class="f">{it(f)}</div><div class="tx">{tx}</div></div>'
                   f'<span class="vchk">{ic("shield-check", "i")}{v}</span></div>' for i, (f, tx, v) in enumerate(st))
    rows += (f'<div class="step hid"><span class="no">3</span><div class="tx">Passo 3 di 3 nascosto: valutare la primitiva fra 0 e 1.</div>'
             f'<button class="btn xs">{ic("eye", "i")}Mostra · vale come aiuto</button></div>')
    c = f"""<div class="xc">{card_head("num", "Integrazione per parti", "tutor", None, keypill("ok"))}
<h1>Integrale per parti <small>Pratica · Analisi 1</small></h1>
<div class="stmt">Calcola {it('∫<sub>0</sub><sup>1</sup> <i>x</i> e<sup><i>x</i></sup> d<i>x</i>')}.<span class="src">Passi del risolutore; ogni passo è confrontato dal motore col precedente</span></div>
<div class="box warn">{ic("life-buoy", "i")}<div><b>Aiutato · 2 passi mostrati su 3.</b> Puoi rispondere dopo ogni passo; il credito segue la regola degli aiuti (un passo mostrato riduce il credito, non lo azzera).</div></div>
<div class="steps">{rows}</div>
<div class="ta" style="min-height:0;display:flex;align-items:center;gap:10px"><span class="fg3">Risultato</span>{it("= 1")}<span class="cur"></span></div>
{conf(4)}
<div class="foot"><span class="sp"></span><button class="btn pri">Invia</button></div></div>"""
    return session(c, "Integrale per parti", 4, 4, "Pratica generata · Analisi 1", 5)


# ---------------------------------------------------------------- foto
STMT_BALC = (f'Un sasso è lanciato orizzontalmente da un balcone alto {it("<i>h</i>")} = 6,0 m con velocità {it("<i>v</i><sub>0</sub>")} = 8,0 m/s. '
             'a) Dopo quanto tempo tocca terra? b) A che distanza dalla base del balcone?')


def stepper(cur, err=False):
    names = ["Foto", "Trascrizione", "Conferma", "Esito"]
    out = []
    for i, nm in enumerate(names, 1):
        cls = "d" if i < cur else ("e" if (i == cur and err) else ("c" if i == cur else ""))
        mark = "✓" if i < cur else ("!" if (i == cur and err) else str(i))
        out.append(f'<span class="{cls}"><em>{mark}</em>{nm}</span>')
    return '<div class="stepper">' + '<span class="ln"></span>'.join(out) + "</div>"


def photo_svg(boxes=True, cits=False):
    lines = [
        (40, "a)  y(t) = h − ½ g t²"),
        (78, "0 = 6,0 − 4,905 t²"),
        (116, "t = √(6,0 / 4,905) = 1,11"),
        (160, "b)  x = v₀ t = 8,0 · 1,11"),
        (198, "x = 8,9 m"),
    ]
    o = ['<svg viewBox="0 0 360 236" role="img" aria-label="Foto dello svolgimento a mano">',
         '<rect width="360" height="236" fill="#EDE6D6"/>', '<rect x="0" y="0" width="360" height="236" fill="#D9CDB2" opacity=".25"/>']
    for y in range(26, 236, 19):
        o.append(f'<line x1="0" x2="360" y1="{y}" y2="{y}" stroke="#9FB3C8" stroke-width=".6" opacity=".55"/>')
    o.append('<line x1="26" x2="26" y1="0" y2="236" stroke="#D98C8C" stroke-width=".8" opacity=".6"/>')
    for y, t in lines:
        o.append(f'<text x="36" y="{y}" font-family="Georgia,serif" font-style="italic" font-size="17" fill="#26314F" transform="rotate(-1.2 36 {y})">{t}</text>')
    if boxes:
        o.append('<rect x="101" y="62" width="50" height="22" rx="3" fill="none" stroke="#C77E00" stroke-width="2" stroke-dasharray="4 2"/>'
                 '<circle cx="151" cy="62" r="8" fill="#C77E00"/><text x="151" y="66" text-anchor="middle" font-family="Geist,sans-serif" font-weight="700" font-size="10" fill="#fff">1</text>'
                 '<rect x="176" y="100" width="46" height="22" rx="3" fill="none" stroke="#C77E00" stroke-width="2" stroke-dasharray="4 2"/>'
                 '<circle cx="222" cy="100" r="8" fill="#C77E00"/><text x="222" y="104" text-anchor="middle" font-family="Geist,sans-serif" font-weight="700" font-size="10" fill="#fff">2</text>')
    o.append("</svg>")
    return "".join(o)


def photo_box(boxes=True, label="svolgimento.jpg · 1,8 MB"):
    return (f'<div class="photo"><div class="ph-h">{ic("image", "i")}<span>{label}</span><span class="sp"></span>'
            f'<button class="btn xs ghost">{ic("maximize-2", "i")}Ingrandisci</button></div>{photo_svg(boxes)}</div>')


def foto_head(compact=False):
    st = (f'<div class="stmt" style="font:var(--body);padding:9px 14px">{STMT_BALC}</div>' if compact else
          f'<div class="stmt">{STMT_BALC}<span class="src">Testo ritagliato dalla fonte · {FONTE}, p. 1</span></div>')
    return (f'{card_head("foto", "Moto del proiettile", "fonte", 1, keypill("ok"))}'
            f'<h1>Sasso dal balcone <small>Es. 3</small></h1>{st}')


OPT_C = (f'<div class="optC">{ic("hard-drive", "i")}<span><b>Domanda C aperta:</b> C1 la foto resta in locale accanto al tentativo, mai sincronizzata · '
         f'C2 la foto si scarta dopo la conferma. Confronto: <a class="figp" href="#opzione-c">tavola C</a></span></div>')


def foto_carica():
    c = f"""<div class="xc">{foto_head()}{stepper(1)}
<div class="drop"><div class="ill">{ic("camera", "i")}</div><h3>Carica la foto dello svolgimento</h3>
<p>Trascina qui l'immagine o incollala (Ctrl V). Prima di valutare ti mostro cosa ho letto: correggi e confermi tu.</p>
<div class="alt"><button class="btn pri">{ic("upload", "i")}Scegli un file…</button><button class="btn">{ic("pencil", "i")}Scrivi invece la risposta</button></div>
<span class="hint">JPG, PNG o HEIC · una o più pagine</span></div>{OPT_C}</div>"""
    return session(c)


def foto_ocr():
    c = f"""<div class="xc wide">{foto_head(True)}{stepper(2)}
<div class="split">{photo_box(False)}<div class="trs"><div class="trs-h">{ic("loader", "i spin")}Trascrivo la foto…<span class="sp"></span><small>di solito 5-10 s</small></div>
<div class="skel"><i style="width:62%"></i><i style="width:48%"></i><i style="width:70%"></i><i style="width:55%"></i><i style="width:30%"></i></div>
<div class="dubl"><div>{ic("clock", "i")}Nessun tentativo è registrato finché non confermi la trascrizione.<span class="sp"></span><button class="btn xs ghost">Annulla</button></div></div></div></div></div>"""
    return session(c)


TRANS = [
    ("a)  y(t) = h − ½ g t²", ""),
    ('0 = 6,0 − <span class="dub">4,905<sup>1</sup></span> t²', ""),
    ('t = √(6,0 / 4,905) = <span class="dub">1,11<sup>2</sup></span>', ""),
    ("b)  x = v₀ t = 8,0 · 1,11", ""),
    ("x = 8,9 m", ""),
]


def transcript(lines, head, foot=""):
    b = "".join(f'<div class="ln"><u>{i + 1}</u><span>{t}</span></div>' for i, (t, _) in enumerate(lines))
    return f'<div class="trs"><div class="trs-h">{head}</div><div class="trs-b">{b}</div>{foot}</div>'


def foto_trascrizione():
    dub = (f'<div class="dubl"><div><span class="nb">1</span><span class="dt">«4,905»: la terza cifra è 9 o 8?</span>'
           f'<span class="sp"></span><button class="btn xs">È 4,905</button><button class="btn xs ghost">È 4,985</button></div>'
           f'<div><span class="nb">2</span><span class="dt">«1,11»: macchia dopo il numero, unità assente?</span>'
           f'<span class="sp"></span><button class="btn xs">Lascia così</button><button class="btn xs ghost">Aggiungi «s»</button></div></div>')
    tr = transcript(TRANS, f'{ic("scan-text", "i")}Cosa ho letto<span class="sp"></span><small>2 dubbi · modificabile</small>', dub)
    c = f"""<div class="xc wide">{foto_head(True)}{stepper(3)}
<div class="split">{photo_box(True)}{tr}</div>
<div class="box info">{ic("pencil", "i")}<div>Correggi il testo se serve. <b>Si valuta solo la trascrizione confermata</b>: un dubbio rimasto abbassa l'affidabilità della lettura, non il tuo credito.</div></div>
{conf(4)}
<div class="foot"><button class="btn s ghost">{ic("camera", "i")}Rifai la foto</button><span class="sp"></span><button class="btn pri">{ic("check", "i")}Confermo, valuta</button></div></div>"""
    return session(c)


def foto_esito():
    lines = [
        ('a)  <span class="cit c1">y(t) = h − ½ g t²<sup>A</sup></span>', ""),
        ('<span class="cit c2">0 = 6,0 − 4,905 t²<sup>B</sup></span>', ""),
        ('<span class="cit c3">t = √(6,0 / 4,905) = 1,11<sup>C</sup></span>', ""),
        ("b)  x = v₀ t = 8,0 · 1,11", ""),
        ('<span class="cit" style="--cc:var(--ok)">x = 8,9 m<sup>R</sup></span>', ""),
    ]
    tr = transcript(lines, f'{ic("file-check", "i")}Trascrizione confermata<span class="sp"></span><small>26/11 · 14:32</small>')
    crit = f"""<div class="crit">
<div class="cr eng">{ic("circle-check", "i ok-c")}<div class="nm">Risultato<small>deciso dal motore</small></div><div><span class="cb" style="--cc:var(--ok)">R</span><q>x = 8,9 m</q><span class="why">Chiave {dec(X_BALC)} m (t = {dec(T_BALC, 3)} s): scarto 0,6%, entro la tolleranza dell'1%.</span></div><span class="kp kp-ok">{ic("shield-check", "i")}verificato</span></div>
<div class="cr">{ic("circle-check", "i ok-c")}<div class="nm">Impostazione<small>valutatore</small></div><div><span class="cb c1">A</span><q>y(t) = h − ½ g t²</q><span class="why">Legge oraria verticale con l'origine a terra: corretta.</span><span class="vchk">{ic("check", "i")}citazione ritrovata nella trascrizione</span></div></div>
<div class="cr">{ic("circle-check", "i ok-c")}<div class="nm">Passaggi<small>valutatore</small></div><div><span class="cb c2">B</span><q>0 = 6,0 − 4,905 t²</q><span class="why">Condizione di arrivo a terra e ½ g = 4,905 m/s²: corretti.</span><span class="vchk">{ic("check", "i")}citazione ritrovata nella trascrizione</span></div></div>
<div class="cr">{ic("circle-half", "i part-c")}<div class="nm">Unità<small>valutatore</small></div><div><span class="cb c3">C</span><q>t = √(6,0 / 4,905) = 1,11</q><span class="why">Il tempo è scritto senza unità (s); la distanza ha i metri.</span><span class="vchk">{ic("check", "i")}citazione ritrovata nella trascrizione</span></div></div>
</div>"""
    res = (f'<div class="res"><div class="res-h"><span class="big part">{ic("circle-half", "i")}In parte corretto</span>'
           f'<span class="conf-meter hide-s">senza aiuti · affidabilità della lettura <b>0,7</b> (concordi 0,9 − 2 dubbi)</span>'
           f'<span class="sp"></span><span class="hint hide-s">3 criteri su 4 · nella libreria</span>{stato("redo")}</div>{crit}</div>')
    c = f"""<div class="xc wide">{card_head("foto", "Moto del proiettile", "fonte", 1, keypill("ok"))}<h1>Sasso dal balcone <small>Es. 3</small></h1>{stepper(4)}
<div class="split es">{tr}{res}</div>
<div class="mast">Padronanza di Moto del proiettile <b>74%</b>{ic("arrow-right", "i sm")}<b style="color:var(--ok)">76%</b><span class="fg3">· il credito pieno arriva con tutte e quattro le voci</span></div>
{OPT_C}
<div class="foot"><button class="btn s">{ic("notebook-pen", "i")}Salva lo svolgimento nel quaderno</button><button class="btn s ghost">{ic("flag", "i")}Contesta l'esito</button><span class="sp"></span><button class="btn pri">Prossimo esercizio{ic("arrow-right", "i")}</button></div></div>"""
    return session(c)


def foto_errore():
    c = f"""<div class="xc wide">{foto_head(True)}{stepper(2, err=True)}
<div class="split">{photo_box(False)}<div class="trs"><div class="trs-h" style="color:var(--err)">{ic("circle-x", "i")}Lettura non riuscita</div>
<div class="res-b"><div class="box err">{ic("cloud-off", "i")}<div><b>Non sono riuscito a leggere la foto.</b> Il servizio di trascrizione non ha risposto (timeout dopo 30 s).
<br>Non è una risposta vuota: <b>nessun tentativo è registrato</b> e l'esercizio resta aperto.<div class="acts"><button class="btn xs">{ic("refresh-cw", "i")}Riprova</button><button class="btn xs">{ic("camera", "i")}Un'altra foto</button><button class="btn xs ghost">{ic("pencil", "i")}Scrivi la risposta</button></div></div></div>
<div class="box info">{ic("scan-text", "i")}<div>Diverso da questo: se la foto si legge ma non contiene uno svolgimento, vedrai «Nessuno svolgimento riconosciuto» con la trascrizione da confermare.</div></div></div></div></div></div>"""
    return session(c)


# ---------------------------------------------------------------- vault
def vault_tree(sel):
    r = [Q.section("--s1", "Fisica 1", 118),
         Q.row(1, "folder", "Cinematica", '<span class="ct">24</span>', folder=False),
         Q.row(1, "folder", "Dalle fonti", '<span class="ct">23</span>', folder=True),
         Q.row(2, "folder", FONTE, '<span class="ct">10</span>', folder=True),
         Q.row(3, "raccolta", "Raccolta · " + FONTE, "", "sel" if sel == "set" else ""),
         Q.row(3, "esercizio", "Es. 1 · Velocità nel punto più alto"),
         Q.row(3, "esercizio", "Es. 2 · Componenti della velocità"),
         Q.row(3, "esercizio", "Es. 3 · Sasso dal balcone", "", "sel" if sel == "ex" else ""),
         Q.row(3, "esercizio", "Es. 4 · Gittata a 45°"),
         Q.row(3, "esercizio", "Es. 7 · Salto del fosso", '<span class="wd" title="chiave non verificata"></span>'),
         Q.row(2, "folder", "Mazzoldi cap. 2", '<span class="ct">13</span>', folder=False),
         Q.row(1, "folder", "Oscillazioni", '<span class="ct">19</span>', folder=False),
         Q.section("--s0", "Analisi 1", 112, False), Q.section("--s2", "Geometria", 74, False)]
    head = (f'<div class="tree-h"><div class="tfilter">{ic("search", "i")}<span>Filtra 304 oggetti…</span></div>'
            f'<button class="ibtn s" aria-label="Nuovo">{ic("plus", "i")}</button></div>')
    return pane("p-tree p-side", head + f'<div class="tree">{"".join(r)}</div>', "Albero del vault")


def vault_ex():
    bar = (f'<div class="obar"><button class="btn s dr-btn" data-drawer="d-tree">{ic("menu", "i")}Albero</button>'
           f'<span class="kchip kd-esercizio">{kic("esercizio")}Esercizio</span><span class="path hide-s">Fisica 1 › Dalle fonti › {FONTE}</span>'
           f'<span class="sp"></span><span class="acts"><button class="btn s pri">{ic("play", "i")}Risolvi</button>'
           f'<button class="btn s dr-btn" data-drawer="d-right">{ic("clock", "i")}Tentativi</button></span></div>')
    body = f"""<div class="sheet"><div class="note-wrap"><h1>Es. 3 · Sasso dal balcone</h1>
<div class="props">{tipo("foto")}<span class="pill">risposta: foto o testo</span>{fonte_pill(1)}<span class="pill">{ic("compass", "i", "color:var(--k-concetto)")}Moto del proiettile</span>{stato("redo", "26/11")}</div>
<div class="task"><div class="task-h">{kic("esercizio")}<span class="tt">Consegna · testo ritagliato dalla fonte</span><span class="sp"></span>{keypill("ok")}</div>
<div class="task-b">Un sasso è lanciato orizzontalmente da un balcone alto {it("<i>h</i>")} = 6,0 m con velocità {it("<i>v</i><sub>0</sub>")} = 8,0 m/s.<ol type="a"><li>Dopo quanto tempo tocca terra?</li><li>A che distanza dalla base del balcone?</li></ol></div></div>
<div class="slot fill"><div class="lab">Svolgimento (a, b)<span class="sp"></span><span class="pill">{ic("camera", "i")}parole tue · dalla foto confermata il 26/11</span></div>
<pre>y(t) = h − ½ g t²
0 = 6,0 − 4,905 t²   →   t = √(6,0 / 4,905) = 1,11
x = v₀ t = 8,0 · 1,11 = 8,9 m</pre><div class="hint" style="margin-top:8px;color:var(--warn)">Ultimo esito: in parte corretto · il tempo è senza unità (s)</div></div>
<div class="slot"><div class="lab">Note mie</div>Scrivi qui cosa ti ha bloccato, o trascina un oggetto del vault…</div>
<p class="hint">La chiave e lo stato non stanno nel quaderno: vengono dal motore e dai tentativi. Questo oggetto è nella raccolta {Q.kic("raccolta")} <b>{FONTE}</b>.</p>
</div></div>"""
    tent = f"""<div class="att">
<div class="at"><div class="l1">{stato("redo")}<span class="sp"></span><span>26/11 · 14:32</span></div><div class="q2">In parte corretto · x = 8,9 m (motore ✓) · unità di t mancante</div>
<div class="l1"><span class="thumb">{photo_svg(False)}</span><span>Foto conservata in locale · non sincronizzata<br><span class="fg3">(opzione C1; con C2 qui c'è solo la trascrizione)</span></span></div>
<div class="l1"><span class="fg3">Foto · senza aiuti · sicurezza 4 su 5</span></div></div>
<div class="at"><div class="l1">{stato("redo")}<span class="sp"></span><span>24/11 · 18:05</span></div><div class="q2">Errato · t = {dec(T_ERR)} s: hai usato h = 3,0 m (metà altezza)</div><div class="l1"><span class="fg3">Risposta scritta · sicurezza 3 su 5</span></div></div>
</div>
<div class="kv" style="margin-top:12px"><div><span>Chiave</span><span class="mono">t = {dec(T_BALC)} s · x = {dec(X_BALC)} m</span></div><div><span>Da</span><span>soluzione a p. 4, confermata dal motore</span></div></div>"""
    right = (f'<div class="rtabs"><div class="seg"><button aria-pressed="false">Chat</button><button aria-pressed="false">Collegamenti</button>'
             f'<button aria-pressed="true">Tentativi<b>2</b></button></div></div><div class="rtab on">{tent}</div>')
    return vault_tree("ex") + pane("p-doc", bar + body, "Esercizio") + pane("p-right p-prev", right, "Tentativi")


def vault_set():
    bar = (f'<div class="obar"><button class="btn s dr-btn" data-drawer="d-tree">{ic("menu", "i")}Albero</button>'
           f'<span class="kchip kd-raccolta">{kic("raccolta")}Raccolta</span><span class="path hide-s">Fisica 1 › Dalle fonti › {FONTE}</span>'
           f'<span class="sp"></span><span class="acts"><button class="btn s pri">{ic("play", "i")}Inizia la raccolta</button></span></div>')

    def emb(n, title, t, s, extra=""):
        return (f'<div class="emb-x">{Q.kic("esercizio")}<div class="t"><b>Es. {n} · {title}</b><small>{tipo(t)}{extra}</small></div>'
                f'{stato(s)}<button class="btn xs ghost">{ic("arrow-up-right", "i")}Apri</button></div>')
    body = f"""<div class="sheet"><div class="note-wrap"><h1>{FONTE}</h1>
<div class="props"><span class="pill"><span class="scope">foglio</span>scopo</span>{fonte_pill(1)}<span class="pill">{ic("compass", "i", "color:var(--k-concetto)")}Cinematica bidimensionale</span><span class="pill mono">6/9 svolti</span></div>
<div class="box info">{ic("book-open", "i")}<div>Ritagliata dalla fonte il 22/11: 9 esercizi su 9 numerati. Il corpo di una raccolta contiene solo esercizi incorporati e titoli.</div></div>
<h2>Moto parabolico</h2>
{emb(1, "Velocità nel punto più alto", "vf", "ok")}{emb(2, "Componenti della velocità iniziale", "num", "ok")}{emb(3, "Sasso dal balcone", "foto", "redo")}
{emb(4, "Gittata a 45°", "num", "help")}{emb(5, "Quota massima", "num", "ok")}{emb(6, "Angoli complementari", "scelta", "ok")}
{emb(7, "Salto del fosso", "num", "new", '<span class="figp">' + ic("image", "i") + 'figura a p. 2</span><span style="color:var(--warn);font-weight:600">chiave non verificata</span>')}
<h2>Moto circolare uniforme</h2>
{emb(8, "Accelerazione centripeta", "num", "new")}{emb(9, "Periodo e frequenza", "num", "new")}
</div></div>"""
    return vault_tree("set") + pane("p-doc", bar + body, "Raccolta")


# ---------------------------------------------------------------- opzioni A e C
def cmp_table(rows):
    return '<table class="cmpt">' + "".join(f"<tr><td>{a}</td><td>{b}</td></tr>" for a, b in rows) + "</table>"


def opzione_a():
    a1_tree = (f'<div class="mini"><div class="mh">{ic("list-tree", "i")}Quaderno · Fisica 1<span class="sp"></span></div><div class="mb">'
               + Q.row(0, "folder", "Dalle fonti", "", folder=True)
               + Q.row(1, "folder", "Foglio 4 · Dinamica", '<span class="newb">nuova</span>', folder=True)
               + Q.row(2, "raccolta", "Raccolta · Foglio 4 · Dinamica")
               + Q.row(2, "esercizio", "Es. 1 · Piano inclinato liscio")
               + Q.row(2, "esercizio", "Es. 2 · Due blocchi e una fune")
               + '<div class="hint" style="padding:4px 10px">… altri 10 esercizi</div></div></div>')
    a1 = (f'<div class="toast">{ic("circle-check", "i")}<span>12 esercizi da <b>Foglio 4 · Dinamica</b> sono in «Dalle fonti». '
          f'2 numerati non letti: 7, 12.</span><span class="sp"></span><button class="btn xs ghost">Annulla</button></div>'
          + a1_tree
          + cmp_table([("Clic per averli", "0: entrano da soli dopo l'ingestione"),
                       ("Dove li vedi subito", "tab Esercizi e cartella «Dalle fonti / Foglio 4 · Dinamica»"),
                       ("Se il ritaglio sbaglia", "l'esercizio non entra (àncora non trovata); i numerati mancanti diventano un dubbio della fonte"),
                       ("Per rimediare", "«Annulla» sull'avviso o Cestino; niente da approvare"),
                       ("Costo", "nessun passo in più; un errore di ritaglio si vede dal rimando alla pagina"),
                       ("Garanzia sul testo", "ritagliato dal codice, mai scritto dall'LLM (D72)")]))
    a2 = (f'<div class="mini"><div class="mh">{ic("inbox", "i")}Vassoio delle proposte<span class="sp"></span><span class="rbd2">1</span></div><div class="mb">'
          f'<div class="propc"><div class="ph2">{ic("book-open", "i")}Esercizi dalla fonte</div>'
          f'<b style="font:600 13px/1.3 var(--font)">12 esercizi da «Foglio 4 · Dinamica» · 1 raccolta</b>'
          '<ul><li>Es. 1 · Piano inclinato liscio</li><li>Es. 2 · Due blocchi e una fune</li><li>… altri 10 · 2 numerati non letti: 7, 12</li></ul>'
          f'<div class="alt"><button class="btn s pri">{ic("check", "i")}Accetta tutti</button><button class="btn s">Rivedi uno per uno</button><button class="btn s ghost">Scarta</button></div></div></div></div>'
          f'<div class="mini ghost-row"><div class="mh">{ic("list-tree", "i")}Quaderno · Fisica 1</div><div class="mb"><div class="hint" style="padding:6px 10px">«Dalle fonti / Foglio 4 · Dinamica» compare dopo «Accetta».</div></div></div>'
          + cmp_table([("Clic per averli", "1 per fonte («Accetta tutti»)"),
                       ("Dove li vedi subito", "solo nel vassoio; la tab Esercizi resta vuota finché non accetti"),
                       ("Se il ritaglio sbaglia", "lo stesso controllo di A1, più la tua occhiata prima di entrare"),
                       ("Per rimediare", "«Scarta» la proposta; nulla si cancella"),
                       ("Costo", "una proposta in più nel vassoio per ogni fonte con esercizi"),
                       ("Garanzia sul testo", "uguale ad A1: ritagliato dal codice (D72)")]))
    return f"""<div class="cmpw"><div class="cmph"><span class="t-eyebrow fg3">Domanda A · README §9 · la scegli tu</span><h1>Esercizi dalle fonti: entrano da soli o passano dal vassoio?</h1>
<p>Stesso caso nei due riquadri: hai appena caricato «Foglio 4 · Dinamica.pdf» (14 esercizi numerati; 12 ritagliati, 2 non letti). Stessa scala, stessi dati; cambia solo come arrivano nel quaderno.</p></div>
<div class="cmpg"><div class="opt-col rec"><div class="oc-h"><span class="tag">A1</span><b>Entrano da soli in «Dalle fonti / &lt;fonte&gt;»</b><span class="sp"></span><span class="recb">raccomandata</span></div><div class="oc-b">{a1}</div></div>
<div class="opt-col"><div class="oc-h"><span class="tag">A2</span><b>Una proposta per fonte nel vassoio, un clic</b></div><div class="oc-b">{a2}</div></div></div></div>"""


def opzione_c():
    c1 = (f'<div class="mini"><div class="mh">{ic("clock", "i")}Tentativo del 26/11 · Es. 3<span class="sp"></span>{stato("redo")}</div><div class="mb" style="display:flex;gap:10px;align-items:flex-start">'
          f'<span class="thumb" style="width:92px;height:62px">{photo_svg(False)}</span><div style="display:flex;flex-direction:column;gap:6px;font:12.5px/1.4 var(--font);color:var(--fg2)">'
          f'<span>{ic("lock", "i sm")} Foto in locale · 1,8 MB · <b>mai sincronizzata</b></span><span>Trascrizione confermata: 5 righe</span>'
          f'<div class="alt"><button class="btn xs">{ic("flag", "i")}Contesta: foto e trascrizione affiancate</button><button class="btn xs ghost">{ic("trash-2", "i")}Elimina la foto</button></div></div></div></div>'
          + cmp_table([("Ricontrollo", "rivedi la pagina originale accanto all'esito, anche mesi dopo"),
                       ("Contestazione", "confronto foto ↔ trascrizione ↔ citazioni dei criteri"),
                       ("Spazio", "~1,8 MB a foto · 60 svolgimenti per esame ≈ 110 MB, solo su questo computer"),
                       ("Riservatezza", "mai sincronizzata né inviata dopo la trascrizione; eliminabile una per una"),
                       ("Altri dispositivi", "vedono il tentativo e la trascrizione, non la foto")]))
    c2 = (f'<div class="mini"><div class="mh">{ic("clock", "i")}Tentativo del 26/11 · Es. 3<span class="sp"></span>{stato("redo")}</div><div class="mb" style="display:flex;gap:10px;align-items:flex-start">'
          f'<span class="thumb" style="width:92px;height:62px;display:grid;place-items:center;border-style:dashed;color:var(--fg3)">{ic("image", "i")}</span><div style="display:flex;flex-direction:column;gap:6px;font:12.5px/1.4 var(--font);color:var(--fg2)">'
          f'<span>Foto scartata dopo la conferma (26/11 · 14:32)</span><span>Trascrizione confermata: 5 righe</span>'
          f'<div class="alt"><button class="btn xs">{ic("flag", "i")}Contesta: solo trascrizione e citazioni</button></div></div></div></div>'
          + cmp_table([("Ricontrollo", "solo sul testo che hai confermato"),
                       ("Contestazione", "possibile sulla trascrizione; un errore di lettura confermato per sbaglio non si recupera"),
                       ("Spazio", "nessuno oltre al testo"),
                       ("Riservatezza", "nessuna immagine resta sul disco"),
                       ("Altri dispositivi", "uguale a C1: tentativo e trascrizione")]))
    return f"""<div class="cmpw"><div class="cmph"><span class="t-eyebrow fg3">Domanda C · README §9 · la scegli tu</span><h1>Foto degli svolgimenti: conservate in locale o scartate?</h1>
<p>Stesso tentativo nei due riquadri (Es. 3 · Sasso dal balcone, esito «in parte corretto»). In entrambi la valutazione usa solo la trascrizione confermata; cambia ciò che resta dopo.</p></div>
<div class="cmpg"><div class="opt-col rec"><div class="oc-h"><span class="tag">C1</span><b>Conservate in locale accanto al tentativo</b><span class="sp"></span><span class="recb">raccomandata</span></div><div class="oc-b">{c1}</div></div>
<div class="opt-col"><div class="oc-h"><span class="tag">C2</span><b>Scartate dopo la trascrizione confermata</b></div><div class="oc-b">{c2}</div></div></div></div>"""


# ---------------------------------------------------------------- pagina
VIEWS = [  # id, etichetta nella striscia, gruppo, briciole, rail, html
    ("libreria", "pieno", "Libreria", ["Esercizi", "Fisica 1"], "esercizi", lambda: library()),
    ("vuoto", "vuoto", "Libreria", ["Esercizi", "Geometria"], "esercizi", library_empty),
    ("non-disponibile", "non disponibile", "Libreria", ["Esercizi", "Fisica 1"], "esercizi", lambda: library("nd")),
    ("in-corso", "in corso", "Libreria", ["Esercizi", "Fisica 1"], "esercizi", lambda: library("corso")),
    ("vero-falso", "vero/falso", "Carte", ["Esercizi", "Fisica 1", FONTE], "esercizi", card_vf),
    ("scelta", "scelta multipla", "Carte", ["Esercizi", "Analisi 1", "Pratica generata"], "esercizi", card_choice),
    ("teoria", "teoria", "Carte", ["Esercizi", "Analisi 1", "Verifica"], "esercizi", card_theory),
    ("passi", "passo passo", "Carte", ["Esercizi", "Analisi 1", "Pratica generata"], "esercizi", card_steps),
    ("foto-carica", "1 carica", "Foto", ["Esercizi", "Fisica 1", FONTE], "esercizi", foto_carica),
    ("foto-ocr", "2 in corso", "Foto", ["Esercizi", "Fisica 1", FONTE], "esercizi", foto_ocr),
    ("foto-trascrizione", "3 trascrizione", "Foto", ["Esercizi", "Fisica 1", FONTE], "esercizi", foto_trascrizione),
    ("foto-esito", "4 esito", "Foto", ["Esercizi", "Fisica 1", FONTE], "esercizi", foto_esito),
    ("foto-errore", "errore OCR", "Foto", ["Esercizi", "Fisica 1", FONTE], "esercizi", foto_errore),
    ("vault-esercizio", "esercizio", "Vault", ["Quaderno", "Fisica 1", "Dalle fonti", "Es. 3 · Sasso dal balcone"], "quaderno", vault_ex),
    ("vault-raccolta", "raccolta", "Vault", ["Quaderno", "Fisica 1", "Dalle fonti", FONTE], "quaderno", vault_set),
    ("opzione-a", "A · fonti", "Domande", ["Esercizi", "Domanda A"], "esercizi", opzione_a),
    ("opzione-c", "C · foto", "Domande", ["Esercizi", "Domanda C"], "esercizi", opzione_c),
]


def strip():
    out, last = ['<nav class="mk" aria-label="Stati della tavola"><span>VA-04 esercizi</span>'], None
    for vid, lab, grp, *_ in VIEWS:
        if grp != last:
            out.append(f"<b>{grp}</b>")
            last = grp
        out.append(f'<a href="#{vid}" data-v="{vid}">{lab}</a>')
    return "".join(out) + "</nav>"


JS = r"""
const views=%s;
const crumbs=%s;
const rails=%s;
const ex=document.querySelector('.rail a[data-ex]'),qd=document.querySelector('.rail a[href="quaderno.html"]');
function show(v){$$('.view').forEach(e=>e.classList.toggle('on',e.id==='v-'+v));
 $$('.mk a').forEach(a=>a.setAttribute('aria-current',a.dataset.v===v));
 const c=crumbs[v],sep='<svg class="i sm" aria-hidden="true"><use href="#i-chevron-right"/></svg>';
 $('#crumb').innerHTML=c.map((x,i)=>i===c.length-1?'<b>'+x+'</b>':'<a href="#">'+x+'</a>').join(sep);
 const q=rails[v]==='quaderno';qd.toggleAttribute('aria-current',q);if(q)qd.setAttribute('aria-current','page');
 ex.toggleAttribute('aria-current',!q);if(!q)ex.setAttribute('aria-current','page');
 main.classList.remove('d-tree','d-right');}
const parts=h.replace('#','').split(',');
show(views.find(v=>parts.includes(v))||'libreria');
if(h.includes('cassetto-albero'))drawer('d-tree',true);if(h.includes('cassetto-destro'))drawer('d-right',true);
window.addEventListener('hashchange',()=>{const p=location.hash.replace('#','').split(',');const v=views.find(x=>p.includes(x));if(v)show(v)});
"""


def build():
    import json
    rail_html = Q.RAIL.replace(
        '<a class="nav" href="quaderno.html" aria-current="page"',
        '<a class="nav" href="#libreria" data-ex title="Esercizi"><svg class="i" aria-hidden="true"><use href="#i-check-square"/></svg>Esercizi</a>'
        '<a class="nav" href="quaderno.html"')
    assert "data-ex" in rail_html
    Q.RAIL = rail_html
    views = "".join(f'<div class="view" id="v-{vid}">{fn()}</div>' for vid, _, _, _, _, fn in VIEWS)
    js = JS % (json.dumps([v[0] for v in VIEWS]), json.dumps({v[0]: v[3] for v in VIEWS}, ensure_ascii=False),
               json.dumps({v[0]: v[4] for v in VIEWS}))
    html = Q.page("Athena · Esercizi", "../athena-vault-agente/gen/esercizi.py", CSS, ["Esercizi", "Fisica 1"], views, js)
    html = html.replace('<div class="page"><div class="win">', '<div class="page">' + strip() + '<div class="win">', 1)
    html = html.replace("/* Tavola athena-vault generata da gen/", "/* Tavola athena-vault-agente (VA-04) generata da gen/")
    OUT.write_text(html)
    print("scritto", OUT, len(html))


if __name__ == "__main__":
    build()
