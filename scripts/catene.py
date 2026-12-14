#!/usr/bin/env python3
"""Censimento delle catene di layout (handoff/f3-agenti/CONTRATTI.md §C1). Sola lettura sulle app.

Uso:
  scripts/catene.py --totale                 catene per app (stessi numeri di `kpi.py --stampa`)
  scripts/catene.py --forme [--app A] [-n N]  forme (classe, testa normalizzata) con conteggio, quota, cumulata, esempio file:riga
  scripts/catene.py --per-file [--app A] [PREFISSO]   catene e righe per file (cricchetto, ondate)
  scripts/catene.py --json [--app A]         ogni catena: app, file, riga, classe, testa
  scripts/catene.py --import [--app A]       frequenza dei nomi importati da `gpui_kit` nei file di vista
  scripts/catene.py --riscrivi <cartella> [--app A] [--import-modo prelude|nomi] [--approssima]   codemod di §C5 (scripts/riscrivi.py): riscrive le
                                             teste riconosciute nelle primitive; rapporto delle non toccate con file:riga e motivo
  scripts/catene.py --copertura [--app A]    quota delle catene non «superficie» che una primitiva esprime (§C2), per
                                             classe, con i conteggi dei metodi e i motivi dei residui

Una catena è un `div()`, `h_flex()` o `v_flex()` nelle righe di codice dei file che importano `kosmos`, con le stesse
regole di `kpi.py` (selezione di file e righe importata da lì). La testa va dal costruttore alla prima `.child(`,
`.children(`, `.when*(`, `.map(` o alla fine dell'espressione. `h_flex()` vale `flex` + `items_center`, `v_flex()`
vale `flex` + `flex_col` (come in gpui-component).
"""
import argparse
import json
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import kpi

APPS = ("athena", "riftgate")
FINE_TESTA = re.compile(r"child|children|when\w*|map|map_or\w*|into_any_element|into_element")

# Classi, nell'ordine di prova (CONTRATTI §C1). Un metodo di stile fa la testa «superficie».
SUPERFICIE = re.compile(r"bg|border\w*|rounded\w*|shadow\w*|text_color|text_size|text_\w+|font_\w+|opacity|cursor\w*|line_height|whitespace_\w+|truncate|text_ellipsis|italic|underline|line_through")
LIBERE = {"id", "key_context", "track_focus", "tab_index", "tab_stop"} | {m for m in ()}
INTERAZIONE = re.compile(r"on_\w+|capture_\w+|hover|active|focus\w*|group\w*|occlude|block_mouse\w*|debug\w*|tooltip|when")
ALLINEA = re.compile(r"items_\w+|justify_\w+|content_\w+|self_\w+|place_\w+")
PASSO = re.compile(r"(gap\w*|p[xytblr]?)(?:\(px\)|_N)?$")
MISURA = re.compile(r"(size|w|h|min_w|min_h|max_w|max_h|aspect_ratio|top|bottom|left|right|inset|\w+_full|w_\w+|h_\w+|min_\w+|max_\w+|size_\w+|overflow_hidden|overflow_visible|flex_basis|basis_\w+)(\(px\))?$")
SPAZIO = re.compile(r"flex_N|min_w_N|min_h_N|flex_1|flex_none|flex_auto|flex_grow|flex_shrink\w*|flex_initial|grow|shrink\w*|min_w_0|min_h_0|min_w_full|min_h_full")
MARGINE = re.compile(r"m[xytblr]?(?:\(px\)|_N|_auto)?$")


def split_head(text: str, i: int):
    """Da `i` (dopo il costruttore) legge `.nome(args)` con parentesi bilanciate. Ritorna [(nome, args)]."""
    return split_head_pos(text, i)[0]


def split_head_pos(text: str, i: int, tutti: bool = False):
    """Come `split_head`, con la posizione dove la testa finisce: ([(nome, args)], fine). `tutti` non si ferma a
    `.child`, `.when`…: legge tutta la catena (per il codemod)."""
    out, n = [], len(text)
    while True:
        j = i
        while j < n and text[j].isspace():
            j += 1
        m = re.match(r"\.(\w+)\s*(::<[^>]*>)?\(", text[j:])
        if not m or (not tutti and FINE_TESTA.fullmatch(m.group(1))):
            return out, i
        k = j + m.end()
        depth, q = 1, False
        while k < n and depth:
            c = text[k]
            if q:
                if c == "\\":
                    k += 1
                elif c == '"':
                    q = False
            elif c == '"':
                q = True
            elif c == "(":
                depth += 1
            elif c == ")":
                depth -= 1
            k += 1
        if depth:
            return out, i
        out.append((m.group(1), text[j + m.end():k - 1]))
        i = k


def normalizza(ctor: str, metodi) -> tuple:
    """Nomi dei metodi senza argomenti, numeri tolti, con `(px)` se l'argomento è una misura, ordinati."""
    nomi = {"h_flex": ["flex", "items_center"], "v_flex": ["flex", "flex_col"]}.get(ctor, [])[:]
    for nome, args in metodi:
        nome = re.sub(r"_\d+(?:p\d+)?$", "_N", nome)
        if "px(" in args or "rems(" in args:
            nome += "(px)"
        nomi.append(nome)
    return tuple(sorted(set(nomi)))


def classe(testa) -> str:
    nomi = [re.sub(r"\(px\)$", "", n) for n in testa]
    if not nomi:
        return "nudo"
    if any(SUPERFICIE.fullmatch(n) for n in nomi):
        return "superficie"
    if any(n in ("absolute", "relative") for n in nomi):
        return "strato"
    if any(re.fullmatch(r"overflow_(x_|y_)?scroll", n) for n in nomi):
        return "scorrimento"
    if "flex_col" in nomi or "flex_col_reverse" in nomi:
        return "colonna"
    if "flex" in nomi or any(n in ("flex_row", "flex_wrap", "grid") for n in nomi) or any(ALLINEA.fullmatch(n) for n in nomi):
        return "riga"
    liberi = [n for n in nomi if n not in LIBERE and not INTERAZIONE.fullmatch(n)]
    if not liberi:
        return "nudo"
    if all(SPAZIO.fullmatch(n) for n in liberi):
        return "spaziatore"
    if all(PASSO.fullmatch(n) or MARGINE.fullmatch(n) or SPAZIO.fullmatch(n) for n in liberi):
        return "inserto"
    if all(MISURA.fullmatch(n) or SPAZIO.fullmatch(n) or PASSO.fullmatch(n) or MARGINE.fullmatch(n) for n in liberi):
        return "cornice"
    return "altro"


def chiavi_catene(app: str):
    """Genera (file, riga, classe, testa, costruttore) per ogni catena dell'app, con la selezione di `kpi.catene`."""
    for t in teste_grezze(app):
        yield t[:5]


def teste_grezze(app: str):
    """Come `chiavi_catene`, con in più i metodi della testa non normalizzati: [(nome, argomenti)]."""
    root, sub, excl = kpi.APPS[app]
    for rel, p in kpi.rs_files(root, sub, excl):
        if not kpi.usa_kosmos(p):
            continue
        righe = kpi.code_lines_n(p)
        text = "\n".join(l for _, l in righe)
        inizi, pos = [], 0
        for n, l in righe:
            inizi.append((pos, n))
            pos += len(l) + 1
        k = 0
        for m in re.finditer(kpi.CATENA, text):
            while k + 1 < len(inizi) and inizi[k + 1][0] <= m.start():
                k += 1
            ctor = m.group(0)[:-2]
            metodi = split_head(text, m.end())
            testa = normalizza(ctor, metodi)
            yield rel, inizi[k][1], classe(testa), testa, ctor, metodi


def tutte(app: str):
    return list(chiavi_catene(app))


def righe_vista(app: str) -> int:
    root, sub, excl = kpi.APPS[app]
    return sum(len(kpi.raw_lines(p)) for _, p in kpi.rs_files(root, sub, excl) if kpi.is_view(p))


def solo_testo(testa) -> bool:
    """Superficie senza sfondo, bordo, raggio, ombra né opacità: solo testo (il lavoro di `Text`, non di un contenitore)."""
    return not any(re.fullmatch(r"bg|border\w*|rounded\w*|shadow\w*|opacity", re.sub(r"\(px\)$", "", n)) for n in testa)


def etichetta(testa) -> str:
    return " ".join(testa) or "(nessun metodo)"


def forme(app: str, limite: int):
    cs = tutte(app)
    tot = len(cs)
    conta, esempio = Counter(), {}
    for rel, n, cl, testa, _ in cs:
        conta[(cl, testa)] += 1
        esempio.setdefault((cl, testa), f"{rel}:{n}")
    cum = 0
    righe = []
    for (cl, testa), c in conta.most_common():
        cum += c
        righe.append((cl, etichetta(testa), c, 100 * c / tot, 100 * cum / tot, esempio[(cl, testa)]))
    return tot, righe[:limite], conta


def per_classe(app: str):
    cs = tutte(app)
    c = Counter(cl for _, _, cl, _, _ in cs)
    return len(cs), c


def importati(app: str):
    """Nomi importati da `gpui_kit` nei file di vista (`*` = glob). Ritorna (file di vista, file con gpui_kit, Counter)."""
    root, sub, excl = kpi.APPS[app]
    nomi, viste, con = Counter(), 0, 0
    for _, p in kpi.rs_files(root, sub, excl):
        if not kpi.is_view(p):
            continue
        viste += 1
        t = "\n".join(kpi.code_lines(p))
        trovato = False
        for m in re.finditer(r"\buse\s+gpui_kit((?:::\w+)*)(?:::(\*|\w+(?:\s+as\s+\w+)?|\{.*?\}))?\s*;", t, re.S):
            trovato = True
            prefisso, corpo = m.group(1), m.group(2)
            if corpo is None:
                nomi[prefisso.split("::")[-1] or "gpui_kit"] += 1
            elif corpo.startswith("{"):
                for x in re.split(r",", re.sub(r"\s+", " ", corpo[1:-1])):
                    x = x.strip().split(" as ")[0].strip()
                    if x:
                        nomi[(prefisso.lstrip(":") + "::" if prefisso else "") + x] += 1
            else:
                nomi[(prefisso.lstrip(":") + "::" if prefisso else "") + corpo.split(" as ")[0]] += 1
        con += trovato
    return viste, con, nomi


def prelude_copertura(u: Counter):
    """Quota degli usi coperta da `kosmos::prelude` (C3): i nomi nominati in `prelude.rs`, più quelli che Kosmos già
    definisce (`Text`). Le uscite per scelta si contano a parte; l'elenco dice cosa manca, per frequenza."""
    src = (Path(__file__).resolve().parent.parent / "crates/kosmos/src/prelude.rs").read_text()
    nel = set(re.findall(r"\b\w+\b", "\n".join(l for l in src.splitlines() if not l.lstrip().startswith("//"))))
    fuori = {"div", "h_flex", "v_flex", "px", "rems", "Styled", "rgb", "hsla", "Hsla", "Animation"}
    kosmos = {"Text", "Frame", "Slot", "Surface"}
    tot = sum(u.values())
    dentro = sum(c for n, c in u.items() if n in nel or n in kosmos)
    scelta = sum(c for n, c in u.items() if n in fuori)
    mancano = [(n, c) for n, c in u.most_common() if n not in nel and n not in fuori and n not in kosmos]
    print(f"-- prelude: {100 * dentro / tot:.1f}% degli usi coperti; {100 * scelta / tot:.1f}% fuori per scelta; "
          f"{100 * dentro / (tot - scelta):.1f}% al netto di quelli")
    print("   mancano: " + ", ".join(f"{n} {c}" for n, c in mancano[:30]) + (f" … (+{len(mancano) - 30})" if len(mancano) > 30 else ""))


def vocabolario() -> set:
    """Nomi liberi (struct, enum, trait, type, fn, const, macro) di `gpui` = ciò che `use gpui_kit::*` porta in scena.
    Dai sorgenti di gpui-pre nel registro cargo; vuoto se non ci sono."""
    voc = set()
    for src in sorted((Path.home() / ".cargo/registry/src").glob("*/gpui-pre-0.3.14/src")):
        for f in src.rglob("*.rs"):
            for m in re.finditer(r"^pub(?:\([a-z]+\))? (?:const |unsafe |async )*(?:struct|enum|trait|type|const|fn) (\w+)|^\s*macro_rules! (\w+)", f.read_text(errors="replace"), re.M):
                voc.add(m.group(1) or m.group(2))
    return voc


def usati(app: str, voc: set):
    """Per i file di vista con `use gpui_kit::*`: in quanti file compare ciascun nome del vocabolario (approssimato:
    un nome definito altrove nello stesso file conta lo stesso). Ritorna (file, Counter)."""
    root, sub, excl = kpi.APPS[app]
    c, n = Counter(), 0
    for _, p in kpi.rs_files(root, sub, excl):
        if not kpi.is_view(p) or not re.search(r"^\s*use gpui_kit::\*;", p.read_text(errors="replace"), re.M):
            continue
        n += 1
        corpo = "\n".join(l for l in kpi.code_lines(p) if not l.lstrip().startswith(("use ", "pub use ")))
        corpo = re.sub(r'"(?:\\.|[^"\\])*"', '""', corpo)
        # un nome minuscolo conta solo se chiamato come funzione libera: `.text(`, `fn text(` e i campi sono altro
        nomi = set(re.findall(r"\b[A-Z]\w*", corpo)) | set(re.findall(r"(?<![\w.])(?<!fn )([a-z_]\w*)\s*[(!]", corpo))
        c.update((nomi & voc) - {"fn"})
    return n, c


# Tabella testa → primitiva (CONTRATTI §C2, A-02a). Un metodo della testa diventa un metodo della primitiva; un
# metodo assente qui lascia la catena a `div` (residuo, col motivo). I passi: `gap_N`/`p_N` per nome della scala, `px(N.)`
# per valore nella densità dell'app (Athena e Riftgate desktop: scala comoda, `tokens/space.rs`).
PRIMITIVA = {"riga": "Row", "colonna": "Stack", "spaziatore": "Spacer", "inserto": "Inset", "nudo": "Inset",
             "cornice": "Frame", "strato": "Layer", "scorrimento": "Scroll"}
PASSI_NOME = {"0": "S0", "0p5": "S0_5", "1": "S1", "1p5": "S1_5", "2": "S2", "2p5": "S2_5", "3": "S3", "3p5": "S3_5", "4": "S4",
              "5": "S5", "6": "S6", "8": "S8", "10": "S10", "12": "S12"}
PASSI_PX = {"athena": {0: "S0", 2: "S0_5", 4: "S1", 6: "S1_5", 8: "S2", 10: "S2_5", 12: "S3", 14: "S3_5", 16: "S4", 20: "S5",
                       24: "S6", 32: "S8", 40: "S10", 48: "S12"},
            # Riftgate desktop usa la scala comoda (misurato in MIG-04/07/08: 12 px = S3, 16 px = S4), come Athena.
            "riftgate": {0: "S0", 2: "S0_5", 4: "S1", 6: "S1_5", 8: "S2", 10: "S2_5", 12: "S3", 14: "S3_5", 16: "S4", 20: "S5",
                         24: "S6", 32: "S8", 40: "S10", 48: "S12"}}
FLEX = {"flex": "", "flex_row": "", "gap": "gap", "items_start": "items(Items::Start)", "items_center": "items(Items::Center)",
        "items_end": "items(Items::End)", "items_stretch": "items(Items::Stretch)", "justify_start": "justify(Justify::Start)",
        "justify_center": "justify(Justify::Center)", "justify_end": "justify(Justify::End)",
        "justify_between": "justify(Justify::Between)"}
COMUNI = {"p": "pad", "px": "pad_x", "py": "pad_y", "pt": "pad_top", "pb": "pad_bottom", "flex_1": "grow", "flex_none": "fixed",
          "size_full": "fill", "w_full": "fill_w", "min_w_0": "no_min_w", "min_h_0": "no_min_h",
          "self_start": "align_self(Items::Start)", "self_center": "align_self(Items::Center)",
          "self_end": "align_self(Items::End)", "self_stretch": "align_self(Items::Stretch)"}
# Restano com'erano dopo la testa nuova: `InteractiveElement` della primitiva (`.id` per ultimo).
LIBERI = re.compile(r"id|key_context|track_focus|track_scroll|tab_index|tab_stop|tooltip|hoverable_tooltip|occlude|block_mouse\w*|"
                    r"on_\w+|capture_\w+|drag_over|can_drop|debug_selector|group")
A02B = {}
# A-02b: misure fisse (`w(px(150.))` → `w(Extent::Units(38))`, arrotondato ai 4 px della griglia: scarto ≤ 2 px), strati e scorrimento.
MISURE = {"w": "w", "h": "h", "size": "size", "min_w": "min_w", "min_h": "min_h", "max_w": "max_w", "max_h": "max_h",
          "overflow_hidden": "clip", "aspect_ratio": "ratio"}
BORDI = {"top": "top", "right": "right", "bottom": "bottom", "left": "left"}
PIN = {frozenset({"top", "left"}): "TopLeft", frozenset({"top", "right"}): "TopRight", frozenset({"bottom", "left"}): "BottomLeft",
       frozenset({"bottom", "right"}): "BottomRight", frozenset(BORDI): "Fill"}


def passo(app: str, nome: str, args: str):
    """Il passo di `gap_2`, `pt(px(8.))`: nome di `Spacing` o None se fuori scala o non letterale."""
    m = re.fullmatch(r"\w+?_(\d+(?:p5)?)", nome)
    if m and not args:
        return PASSI_NOME.get(m.group(1))
    m = re.fullmatch(r"\s*px\(\s*(\d+(?:\.\d*)?)\s*\)\s*", args)
    return PASSI_PX[app].get(float(m.group(1))) if m and float(m.group(1)).is_integer() else None


_COSTANTI: dict = {}


def costanti(app: str) -> dict:
    """`const NOME: f32 = 320.;` e `const NOME: Pixels = px(320.);` dell'app: nome → valore (una costante omonima con valori diversi è scartata)."""
    if app not in _COSTANTI:
        root, sub, excl = kpi.APPS[app]
        trovate: dict = {}
        for _, p in kpi.rs_files(root, sub, excl):
            for n, v in re.findall(r"\bconst\s+([A-Z][A-Z0-9_]*)\s*:\s*(?:f32|Pixels)\s*=\s*(?:px\(\s*)?(\d+(?:\.\d*)?)\s*\)?\s*;", p.read_text()):
                trovate.setdefault(n, set()).add(float(v))
        _COSTANTI[app] = {n: next(iter(v)) for n, v in trovate.items() if len(v) == 1}
    return _COSTANTI[app]


def misura(app: str, args: str):
    """`px(150.)` o `px(NAME_W)` con costante letterale → 38 (passi di 4 px, arrotondato); None altrimenti."""
    m = re.fullmatch(r"\s*px\(\s*(\d+(?:\.\d*)?|[A-Z][A-Z0-9_]*)\s*\)\s*", args)
    if not m:
        return None
    v = m.group(1)
    v = float(v) if v[0].isdigit() else costanti(app).get(v)
    return None if v is None else round(v / 4)


def base_passo(nome: str) -> str:
    """`gap_2` → `gap`, `pt_4` → `pt`; gli altri nomi restano (`flex_1` non è `flex`)."""
    m = re.fullmatch(r"(gap|p[xytb]?)_\d+(?:p5)?", nome)
    return m.group(1) if m else nome


def metodo_tabella(nome: str):
    """Il metodo della primitiva per un metodo di testa (senza contare il passo), o None."""
    b = base_passo(nome)
    if b in FLEX:
        return FLEX[b].split("(")[0] or None
    return COMUNI.get(b, "").split("(")[0] or None


def traduci(app: str, cl: str, ctor: str, metodi):
    """(primitiva, [metodi tradotti], motivo del residuo o None)."""
    prim = PRIMITIVA.get(cl)
    if not prim:
        return A02B.get(cl, cl), [], f"classe {cl}"
    nomi = {n for n, _ in metodi} | ({"flex"} if ctor in ("h_flex", "v_flex") else set())
    pin, bordi = None, {}
    if cl == "scorrimento":
        if "flex_wrap" in nomi or {"overflow_x_scroll", "overflow_y_scroll"} <= nomi:
            return prim, [], "scorrimento su due assi o con a capo"
        prim = "Reel" if "overflow_x_scroll" in nomi else "Scroll"
    if cl == "strato":
        if "flex" in nomi or ctor in ("h_flex", "v_flex"):
            return prim, [], "strato con flex"
        if "absolute" in nomi:
            for nome, args in metodi:
                b = re.sub(r"_\d+(?:p5)?$", "", nome)
                if b in BORDI:
                    s = passo(app, nome, args) if (args or nome != b) else "S0"
                    if not s:
                        return prim, [], f"bordo fuori scala: {nome}({args})"
                    bordi[b] = s
            pin = PIN.get(frozenset(bordi))
            if not pin or len(set(bordi.values())) > 1:
                return prim, [], "strato assoluto con bordi non riducibili a un Pin"
            prim = "Layer::pin"
    if cl in ("riga", "colonna") and "flex" not in nomi:
        return prim, [], "allineamento senza flex"
    if cl == "riga" and "flex_wrap" in nomi:
        prim = "Cluster"
    if cl == "spaziatore" and not ({"flex_1", "flex_grow"} & nomi):
        prim = "Inset"
    fatti = [f"pin(Pin::{pin})"] + ([f"inset(Spacing::{next(iter(bordi.values()))})"] if set(bordi.values()) != {"S0"} else []) if pin else []
    for nome, args in metodi:
        base = base_passo(nome)
        if nome in ("flex_col", "flex_wrap", "relative", "absolute", "overflow_x_scroll", "overflow_y_scroll") or (nome == "flex_1" and prim == "Spacer"):
            continue
        if base in BORDI and pin:
            continue
        if base in MISURE and nome == base and args and not nome.endswith("_N"):
            n = misura(app, args)
            if n is None:
                return prim, fatti, f"misura non letterale: {nome}({args})"
            fatti.append(f"{MISURE[base]}(Extent::Units({n}))" if base != "overflow_hidden" else "clip")
        elif base == "overflow_hidden" and not args:
            fatti.append("clip")
        elif base == "aspect_ratio":
            fatti.append("ratio")
        elif prim in ("Row", "Stack", "Cluster", "Scroll", "Reel") and base in FLEX:
            if base == "gap":
                s = passo(app, nome, args)
                if not s:
                    return prim, fatti, f"passo fuori scala: {nome}({args})"
                fatti.append(f"gap(Spacing::{s})")
            elif FLEX[base]:
                fatti.append(FLEX[base])
        elif base in COMUNI and base in ("p", "px", "py", "pt", "pb"):
            s = passo(app, nome, args)
            if not s:
                return prim, fatti, f"passo fuori scala: {nome}({args})"
            fatti.append(f"{COMUNI[base]}(Spacing::{s})")
        elif nome in COMUNI and not args:
            fatti.append(COMUNI[nome])
        elif LIBERI.fullmatch(nome):
            continue
        else:
            return prim, fatti, f"metodo {re.sub(r'_[0-9]+(p5)?$', '_N', nome)}{'(px)' if 'px(' in args else ''}"
    return prim, fatti, None


def copertura(app: str, teste) -> str:
    """Quota coperta dal nucleo di A-02a per classe, conteggi dei metodi della tabella e motivi dei residui."""
    impag = [t for t in teste if t[2] != "superficie"]
    tot = len(impag)
    soglia = min(0.01 * tot, 30)
    per_cl, coperte, motivi, uso, forme = Counter(), Counter(), Counter(), Counter(), Counter()
    for rel, n, cl, testa, ctor, metodi in impag:
        per_cl[cl] += 1
        forme.update({metodo_tabella(m) for m, _ in metodi} - {None})
        prim, fatti, motivo = traduci(app, cl, ctor, metodi)
        if motivo:
            motivi[motivo] += 1
        else:
            coperte[cl] += 1
            uso[prim + "::new"] += 1
            uso.update(re.sub(r"\(.*", "", f) for f in fatti)
    c = sum(coperte.values())
    b = sum(per_cl[k] for k in A02B)
    out = [f"## {app}: {tot} catene non «superficie», coperte dalle primitive {c} ({100 * c / tot:.1f}%)",
           "classe        coperte / catene"]
    out += [f"{k:<12} {coperte[k]:>5} / {v:<5} {100 * coperte[k] / v:5.1f}%" for k, v in per_cl.most_common()]
    out.append(f"metodi: teste non «superficie» che contengono la forma (soglia §C2: 1% = {0.01 * tot:.0f} o 30 → {soglia:.0f}) "
               "e teste coperte che lo usano")
    out += [f"  {k:<14} {forme[k]:>5} {uso[k]:>5}{'' if forme[k] >= soglia else '  sotto soglia'}" for k, _ in (forme + uso).most_common()
            if "::" not in k]
    out.append("  " + ", ".join(f"{k} {v}" for k, v in uso.most_common() if "::" in k))
    out.append("residui (prime 25 cause)")
    out += [f"  {v:>5}  {k}" for k, v in motivi.most_common(25)]
    return "\n".join(out)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--totale", action="store_true")
    ap.add_argument("--forme", action="store_true")
    ap.add_argument("--per-file", action="store_true")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--import", dest="imp", action="store_true")
    ap.add_argument("--copertura", action="store_true")
    ap.add_argument("--riscrivi", metavar="CARTELLA", help="codemod di §C5 (scripts/riscrivi.py) sulla cartella: solo in una worktree dell'app")
    ap.add_argument("--import-modo", dest="modo", choices=("prelude", "nomi"), default="prelude",
                    help="con --riscrivi: `use kosmos::prelude::*;` (default) o `use kosmos::{nomi usati};`")
    ap.add_argument("--approssima", action="store_true",
                    help="con --riscrivi: `gap_N`/`p_N` al passo più vicino anche se la misura cambia (rem ≠ 4 px per N/…); default: solo passi esatti")
    ap.add_argument("--radice", help="radice del repo dell'app (una sua worktree) al posto del checkout principale, per --per-file e --totale")
    ap.add_argument("--app", choices=APPS)
    ap.add_argument("-n", type=int, default=25)
    ap.add_argument("prefisso", nargs="?", default="")
    o = ap.parse_args()
    apps = [o.app] if o.app else list(APPS)
    if o.radice:
        for a in apps:
            kpi.APPS[a] = (Path(o.radice), *kpi.APPS[a][1:])
    if o.riscrivi:
        import riscrivi
        cartella = Path(o.riscrivi).resolve()
        app = o.app or next((a for a in APPS if a in str(cartella).lower()), None)
        if not app:
            sys.exit("--riscrivi: indica --app athena|riftgate")
        print(riscrivi.riscrivi(app, cartella, o.modo, esatto=not o.approssima))
        return
    if o.totale:
        for a in apps:
            tot, c = per_classe(a)
            vl = righe_vista(a)
            print(f"{a}: {tot} catene, {vl} righe di vista, {100 * tot / max(1, vl):.1f} ogni 100")
            print("  " + ", ".join(f"{k} {v} ({100 * v / tot:.1f}%)" for k, v in c.most_common()))
            st = sum(1 for _, _, cl, tt, _ in tutte(a) if cl == "superficie" and solo_testo(tt))
            print(f"  superficie di cui solo testo {st} ({100 * st / tot:.1f}% delle catene)")
    elif o.forme:
        for a in apps:
            tot, righe, _ = forme(a, o.n)
            print(f"## {a}: {tot} catene")
            for r in righe:
                print(f"{r[0]:<11} {r[2]:>5} {r[3]:5.1f}% {r[4]:5.1f}%  {r[1]}   {r[5]}")
    elif o.per_file:
        for a in apps:
            conta = Counter(rel for rel, *_ in tutte(a) if rel.startswith(o.prefisso))
            root, sub, _ = kpi.APPS[a]
            for rel, c in conta.most_common():
                print(f"{a}\t{rel}\t{c}\t{len(kpi.raw_lines(root / sub / rel))}")
    elif o.json:
        print(json.dumps([{"app": a, "file": rel, "riga": n, "classe": cl, "testa": list(t)}
                          for a in apps for rel, n, cl, t, _ in tutte(a)], ensure_ascii=False, indent=0))
    elif o.copertura:
        for a in apps:
            print(copertura(a, list(teste_grezze(a))))
    elif o.imp:
        for a in apps:
            viste, con, nomi = importati(a)
            print(f"## {a}: {viste} file di vista, {con} con `use gpui_kit`")
            for nome, c in nomi.most_common():
                print(f"{c:>5}  {nome}")
            voc = vocabolario()
            if voc:
                n, u = usati(a, voc)
                tot, cum = sum(u.values()), 0
                print(f"## {a}: nomi di gpui usati nei {n} file con `use gpui_kit::*` (file che li usano; quota sugli usi)")
                for nome, c in u.most_common(o.n):
                    cum += c
                    print(f"{c:>5} {100 * c / tot:5.1f}% {100 * cum / tot:5.1f}%  {nome}")
                k, cum = 0, 0
                for _, c in u.most_common():
                    cum += c
                    k += 1
                    if cum >= 0.95 * tot:
                        break
                print(f"-- {k} nomi su {len(u)} coprono il 95% degli usi")
                prelude_copertura(u)
    else:
        ap.print_help()


if __name__ == "__main__":
    main()
