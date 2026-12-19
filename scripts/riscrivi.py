#!/usr/bin/env python3
"""Codemod delle catene di layout (handoff/f3-agenti/CONTRATTI.md §C5), chiamato da `catene.py --riscrivi`.

Riscrive solo la testa (`div().flex().gap_2()…` fino al primo `.child`, `.when`, `.map`) nella primitiva di §C2 e lascia
il resto della catena com'è. Una testa si tocca solo se ogni sua chiamata è nella tabella di `catene.traduci`, se dopo
la testa non restano metodi di stile (la primitiva non è `Styled`) e se i nomi nuovi non collidono con quelli del file.
Non si tocca nemmeno: una catena dentro una `fn … -> Div|Stateful<Div>|Option<Div>` (salvo l'argomento di `.child(`), un
braccio di `match`/`if`/`else`, un `let x: Div =`, una `let` il cui nome riceve poi metodi di stile, uno `Spacer` con figli;
`Scroll`/`Reel` vogliono l'id nel costruttore, senza id la testa resta `div`.
Il resto finisce nel rapporto con `file:riga` e il motivo. Idempotente, non riformatta, non tocca i test.
Mai sul checkout principale di un'app: sempre in una sua worktree.
"""
import re
import sys
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import catene
import kpi
import regola_testo

NOMI = ("Cluster", "Ink", "Inset", "Items", "Justify", "Row", "Spacer", "Spacing", "Stack", "Text", "Tone", "TypeRole", "Weight")
# Metodi di stile: su una primitiva non esistono (nessuna manopola di stile), quindi una testa seguita da uno di questi, o
# usata da un `.when(|d| d.bg(..))`, non compilerebbe: resta `div`.
STILE = re.compile(r"gap\w*|p[xytblr]?(?:_\w+)?|m[xytblr]?(?:_\w+)?|flex\w*|bg|border\w*|rounded\w*|shadow\w*|text_\w+|"
                   r"font_\w+|opacity|cursor\w*|[wh]|[wh]_\w+|min_\w+|max_\w+|size\w*|items_\w+|justify_\w+|self_\w+|"
                   r"content_\w+|overflow\w*|absolute|relative|top|left|right|bottom|inset\w*|truncate|grid\w*|col_\w+|"
                   r"row_\w+|z_index|aspect_ratio|whitespace\w*|line_height|underline|italic|line_clamp|invisible|visible|"
                   r"block|hidden|order\w*|basis\w*|grow|shrink\w*|hover|active|focus\w*|child_\w+")
CODA_OK = re.compile(r"child|children|when\w*|map\w*|into_any_element|into_element|" + catene.LIBERI.pattern)
# Dentro una `fn … -> Div` si tocca solo la catena passata a `.child(`: il valore di ritorno (coda, `return`, braccio di
# `match`, `let mut col = div()`) deve restare `Div`, ma ciò che un figlio riceve è un `IntoElement` qualunque.
ARGOMENTO_CHILD = re.compile(r"\.child\s*\(\s*$")
SEGUE_FIGLI = re.compile(r"\s*\.(?:child|children|when\w*|map\w*)\b")
# Posizioni in cui il tipo della catena è imposto da fuori: braccio di `match` o di `if/else` (gli altri rami possono restare
# `Div` o altri tipi), annotazione `: Div =`. Una primitiva non è `Div`: lì la catena non si tocca.
RAMO = re.compile(r"=>\s*(?:\{\s*)?$|\belse\s*\{\s*$|\bif\b[^{};]*\{\s*$")
ANNOTATA = re.compile(r":\s*(?:Option<\s*)?(?:Stateful<\s*)?Div\s*>*\s*=\s*$")
LET = re.compile(r"\blet\s+(?:mut\s+)?(\w+)\s*(?::[^=;]+)?=\s*$")


def maschera(testo: str):
    """(testo senza le righe di commento `//`, a parità di offset; fine del codice prima del `#[cfg(test)] mod`)."""
    righe = testo.splitlines(keepends=True)
    out, pos, limite = [], 0, len(testo)
    for n, r in enumerate(righe):
        s = r.strip()
        if s.startswith("#[cfg(test)]") and re.match(r"(pub(\([a-z]+\))? )?mod\b", righe[n + 1].strip() if n + 1 < len(righe) else ""):
            limite = pos
            break
        out.append(re.sub(r"[^\n]", " ", r) if s.startswith("//") else r)
        pos += len(r)
    return "".join(out), limite


def motivo_coda(scan: str, fine: int):
    """Motivo per cui la coda della catena (dopo la testa) non regge una primitiva, o None."""
    coda, _ = catene.split_head_pos(scan, fine, tutti=True)
    for nome, args in coda:
        if not CODA_OK.fullmatch(nome):
            return f"metodo dopo la testa: {nome}"
        if re.fullmatch(r"when\w*|map\w*", nome):
            for par in re.findall(r"\|\s*(\w+)[^|]*\|", args):
                for m in re.finditer(rf"\b{par}\s*\.\s*(\w+)", args):
                    if STILE.fullmatch(m.group(1)):
                        return f"stile in una chiusura di {nome}: {m.group(1)}"
    return None


# `gap_2`, `p_4`… sono in rem e `Root` mette rem = corpo del testo (`TypeScale::body`): 14,5 px in Athena, 13 in Riftgate.
# Un passo di `Space` vale una misura fissa, quindi `gap_2` (7,25 px in Athena) non coincide con `S2` (8 px).
REM = {"athena": 14.5, "riftgate": 13.0}


def passo_esatto(app: str, nome: str, args: str, prim: str):
    """Motivo se `gap_N`/`p_N` e il passo scelto da `catene.passo` non sono la stessa misura, altrimenti None."""
    m = re.fullmatch(r"\w+?_(\d+(?:p5)?)", nome)
    if args or not m or nome in ("flex_1", "min_w_0", "min_h_0") or not catene.base_passo(nome) != nome:
        return None
    n = float(m.group(1).replace("p5", ".5"))
    step = catene.passo(app, nome, args)
    px = {v: k for k, v in catene.PASSI_PX[app].items()}.get(step)
    if px is not None and abs(n * REM[app] / 4 - px) < 1e-6:
        return None
    return f"passo non esatto: {nome} = {n * REM[app] / 4:g} px, {step} = {px} px"


def testa_nuova(app: str, cl: str, ctor: str, metodi, esatto: bool = True):
    """(costruttore, metodi nuovi, metodi liberi) oppure (None, motivo, None)."""
    nomi = {n for n, _ in metodi}
    if cl == "colonna" and "flex_wrap" in nomi:
        return None, "colonna con flex_wrap", None
    prim, fatti, motivo = catene.traduci(app, cl, ctor, metodi)
    if motivo:
        return None, motivo, None
    if esatto:
        for n, a in metodi:
            motivo = passo_esatto(app, n, a, prim)
            if motivo:
                return None, motivo, None
    liberi = [f".{n}({a})" for n, a in metodi if catene.LIBERI.fullmatch(n)]
    if prim in ("Scroll", "Reel"):
        # `Scroll::new(id)`: l'id è del costruttore, senza non compila e un id inventato può collidere in un ciclo.
        ids = [a for n, a in metodi if n == "id"]
        if not ids:
            return None, "scorrimento senza id: aggiungilo a mano", None
        liberi = [f".{n}({a})" for n, a in metodi if catene.LIBERI.fullmatch(n) and n != "id"]
        ctor = f"{prim}::new({ids[0]})"
    pre = []
    if prim in ("Stack", "Cluster"):
        # i default di Stack (gutter, tutta la larghezza) e Cluster (gutter/2, items center) non sono `div().flex()…`
        if not any(f.startswith("gap(") for f in fatti):
            pre.append("gap(Spacing::S0)")
        if prim == "Stack":
            if "fill_w" in fatti:
                fatti.remove("fill_w")
            else:
                pre.insert(0, "hug()")
    if not any(f.startswith("items(") for f in fatti):
        implicito = "Center" if ctor == "h_flex" else "Stretch" if prim == "Cluster" else None
        if implicito and not (prim == "Cluster" and implicito == "Center"):
            pre.append(f"items(Items::{implicito})")
    if prim == "Cluster" and "items(Items::Center)" in fatti:
        fatti.remove("items(Items::Center)")
    return ctor if prim in ("Scroll", "Reel") else f"{prim}::new", [f if "(" in f else f + "()" for f in pre + fatti], liberi


def componi(corpo: str, metodi, liberi, testa_orig: str) -> str:
    parti = [f".{m}" for m in metodi] + liberi
    m = re.search(r"\n([ \t]*)\.", testa_orig)
    sep = "\n" + m.group(1) if m else ""
    return corpo + ("" if corpo.endswith(")") else "()") + "".join(sep + p for p in parti)


def regioni_div(scan: str):
    """Intervalli dei corpi delle `fn … -> Div {` (o `Stateful<Div>`, `Option<Div>`): il tipo di ritorno non è una primitiva."""
    out = []
    for m in re.finditer(r"->\s*(?:Option<\s*)?(?:Stateful<\s*Div\s*>|Div)\s*>?\s*(?:where[^{]*)?\{", scan):
        d, k = 1, m.end()
        while k < len(scan) and d:
            d += {"{": 1, "}": -1}.get(scan[k], 0)
            k += 1
        out.append((m.end(), k))
    return out


def conflitti(testo: str, nomi) -> list:
    """Nomi che il file definisce o importa da un'altra parte (non da `kosmos`)."""
    out = []
    for n in nomi:
        if re.search(rf"\b(?:struct|enum|trait|type|fn)\s+{n}\b", testo):
            out.append(n)
        for u in re.findall(r"^\s*(?:pub(?:\([a-z]+\))? )?use\s+([^;]*);", testo, re.M):
            if re.search(rf"\b{n}\b", u) and not u.strip().startswith("kosmos"):
                out.append(n)
    return sorted(set(out))


def aggiungi_import(testo: str, usati, modo: str) -> str:
    if re.search(r"^\s*use kosmos::(?:prelude::)?\*;", testo, re.M):
        return testo
    if modo == "prelude":
        riga = "use kosmos::prelude::*;"
    else:
        gia = " ".join(re.findall(r"^\s*use kosmos::([^;]*);", testo, re.M))
        mancano = sorted(n for n in usati if not re.search(rf"\b{n}\b", gia))
        if not mancano:
            return testo
        riga = "use kosmos::{" + ", ".join(mancano) + "};" if len(mancano) > 1 else f"use kosmos::{mancano[0]};"
    ultimo = None
    for m in re.finditer(r"^use [^;]*;[ \t]*\n", testo, re.M):
        ultimo = m
    if ultimo is None:
        return riga + "\n" + testo
    return testo[:ultimo.end()] + riga + "\n" + testo[ultimo.end():]


def riscrivi_testo(app: str, testo: str, modo: str = "prelude", esatto: bool = True):
    """(testo nuovo, teste riscritte, [(riga, motivo)])."""
    scan, limite = maschera(testo)
    scan = scan[:limite]
    modifiche, saltate, fine_prec = [], [], 0
    in_div = regioni_div(scan)
    for m in re.finditer(kpi.CATENA, scan):
        riga = testo.count("\n", 0, m.start()) + 1
        ctor = m.group(0)[:-2]
        metodi, fine = catene.split_head_pos(scan, m.end())
        if m.start() < fine_prec:
            saltate.append((riga, "dentro la testa di un'altra"))
            continue
        cl = catene.classe(catene.normalizza(ctor, metodi))
        diretto = None
        if cl == "superficie":
            diretto, fine_d = regola_testo.sostituzione(scan, m.end())
            if diretto is None:
                saltate.append((riga, fine_d or "classe superficie"))
                continue
            corpo, fatti, liberi, fine = diretto, [], [], fine_d
        else:
            corpo, fatti, liberi = testa_nuova(app, cl, ctor, metodi, esatto)
        if corpo is None:
            saltate.append((riga, fatti))
            continue
        if any(a <= m.start() < b for a, b in in_div) and not ARGOMENTO_CHILD.search(scan[:m.start()]):
            saltate.append((riga, "dentro una fn che restituisce Div"))
            continue
        prima = scan[:m.start()]
        if RAMO.search(prima) or ANNOTATA.search(prima):
            saltate.append((riga, "ramo di match/if o tipo annotato: i rami restano dello stesso tipo"))
            continue
        let = LET.search(prima)
        if let and any(STILE.fullmatch(u) for u in re.findall(rf"\b{let.group(1)}\s*\.\s*(\w+)", scan[fine:])):
            saltate.append((riga, f"variabile {let.group(1)} usata dopo con metodi di stile"))
            continue
        if corpo == "Spacer::new" and SEGUE_FIGLI.match(scan, fine):
            saltate.append((riga, "Spacer con figli: può spostare il campo, controllalo a mano"))
            continue
        if "//" in scan[m.start():fine]:
            saltate.append((riga, "commento nella testa"))
            continue
        if diretto:
            modifiche.append((m.start(), fine, riga, corpo, [], [], True))
            fine_prec = fine
            continue
        if not metodi and not SEGUE_FIGLI.match(scan, fine):
            saltate.append((riga, "div() senza figli né metodi: valore"))
            continue
        motivo = motivo_coda(scan, fine)
        if motivo:
            saltate.append((riga, motivo))
            continue
        modifiche.append((m.start(), fine, riga, corpo, fatti, liberi, False))
        fine_prec = fine
    usati = {n for n in NOMI if any(re.search(rf"\b{n}\b", c[3] + " ".join(c[4]) + " ".join(c[5])) for c in modifiche)}
    brutti = conflitti(testo, usati)
    if brutti:
        return testo, 0, saltate + [(c[2], f"nome in conflitto nel file: {', '.join(brutti)}") for c in modifiche]
    nuovo = testo
    for ini, fine, riga, corpo, fatti, liberi, intera in reversed(modifiche):
        nuovo = nuovo[:ini] + (corpo if intera else componi(corpo, fatti, liberi, testo[ini:fine])) + nuovo[fine:]
    if modifiche:
        nuovo = aggiungi_import(nuovo, usati, modo)
    return nuovo, len(modifiche), sorted(saltate)


def riscrivi(app: str, cartella: Path, modo: str = "prelude", scrivi: bool = True, esatto: bool = True) -> str:
    """Riscrive ogni file `.rs` della cartella che usa kosmos; ritorna il rapporto."""
    tot, fatti, per_motivo, righe = 0, 0, Counter(), []
    for p in sorted(cartella.rglob("*.rs")):
        rel = p.relative_to(cartella).as_posix()
        if kpi.is_test_file(rel) or not kpi.usa_kosmos(p):
            continue
        testo = p.read_text()
        nuovo, n, saltate = riscrivi_testo(app, testo, modo, esatto)
        tot += n + len(saltate)
        fatti += n
        for riga, motivo in saltate:
            per_motivo[re.sub(r": .*", "", motivo) if motivo.startswith("passo") else motivo] += 1
            if motivo != "classe superficie":
                righe.append(f"{p}:{riga}  {motivo}")
        if scrivi and nuovo != testo:
            p.write_text(nuovo)
    sup = per_motivo.pop("classe superficie", 0)
    out = [f"riscritte {fatti} teste su {tot}; non toccate {tot - fatti} (di cui superficie {sup})"]
    out += [f"  {v:>4}  {k}" for k, v in per_motivo.most_common()]
    return "\n".join(out + righe)
