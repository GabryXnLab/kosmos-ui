#!/usr/bin/env python3
"""Misura i traguardi di docs/PIANO.md (§Traguardi) e aggiunge una riga datata a docs/MISURE.md, sezione `## KPI`.

Uso:
  scripts/kpi.py [--data AAAA-MM-GG] [--da AAAA-MM-GG] [--a AAAA-MM-GG] [--etichetta TESTO] [--stampa]

  --data  data scritta nella riga (default: oggi). Le misure statiche si fanno sempre sul checkout corrente dei repo.
  --da/--a  periodo della misura git (default: 2026-11-09 .. --data), estremi inclusi, per data d'autore.
  --stampa  non scrive MISURE.md, stampa solo la riga.

Sola lettura sui repo delle app (git log, file letti): non scrive mai in ~/repos/athena né in ~/repos/Riftgate.

Definizioni, e sezione dell'analisi (docs/analisi-2026-11-23/) da cui vengono:
  K/100  Righe aggiunte in Kosmos ogni 100 righe aggiunte nelle app. riuso.md §5: Rust sotto crates/kosmos/src escluse
         righe di test (file *_tests.rs, tests.rs, cartelle tests/, da `#[cfg(test)]` a fine file), aggiunte lorde da
         `git log --numstat`; Athena = apps/athena-desktop/src senza backend/ e strings/ (§5 «Athena misurata su ... senza
         backend/ e strings/»); Riftgate = desktop-native/src (il §5 non lo include: lo mostra la colonna a parte
         «K/100 solo Athena», che è il numero dell'analisi). Le righe di test per file si tolgono contando solo i file
         non-test (il `#[cfg(test)]` interno non è separabile da numstat: scarto dichiarato in MISURE.md).
  catene Catene di layout `div()`, `h_flex()`, `v_flex()` nei file Athena che importano `kosmos` (riuso.md §1 «Catene di
         layout: 1.313»), per 100 righe di vista (PIANO.md traguardo 4: «oggi 5,5 in Athena»). Righe di vista = righe (anche vuote e
         commenti, fino a `#[cfg(test)]`; così l'analisi arriva a 23.778) dei file con `div()`, `h_flex()`, `v_flex()`, `IntoElement`
         o `AnyElement` (riuso.md, definizioni: «Righe UI»), in apps/athena-desktop/src.
  catene Riftgate  Le stesse catene nei file di desktop-native/src che importano `kosmos` (nessuna base nell'analisi: dal 2026-11-24).
  prim   Usi `Col::`, `Stack::`, `Cluster::`, `Grid::` (primitive di layout) in tutti i file Athena, senza `use` e test
         (riuso.md §1: «circa 35 usi di Col/Stack/Cluster/Grid»).
  px     `px(<numero>)` più utility di spaziatura numeriche (`.gap_2()`, `.px_1p5()`: CONTRATTI F1 §C1, da P-02) e `.gap(px(COSTANTE))` (P-19) in
         crates/kosmos/src/{components,modules,panels,overlays,data,instruments}, commenti e test esclusi (file `tests.rs`,
         `*_tests.rs`, `tests_*.rs`, cartelle `tests/`, e dal `#[cfg(test)]` che precede un `mod`); plot/ e math_edit/ sono
         geometria di disegno e tokens/, presets/ sono i token (passive.md §A «Scala di spaziatura», PIANO.md «~460 px(
         letterali»). Un sito a posto passa dalla scala del tema (`.gap(sp.s2)`) e non si conta; nemmeno una larghezza di
         layout nominata `const NOME: Pixels = px(N.);` con N > 48 (PIANO-SCALA §1.3-1.4). Stesso perimetro e stesso
         conteggio della guardia `spacing_ratchet` (`crates/kosmos/tests/it/style_guard.rs`), che congela anche le `const
         NOME: f32|Pixels` per file perché la conversione in costante non azzeri il numero.
  nofocus  Siti `.on_click(`, `.on_mouse_down(`, `.on_mouse_up(`, `.on_key_down(` in Kosmos (test, nucleo `components/interact/` e file `eccezione`/`non-controllo` §C3 del cricchetto esclusi, da P-04a) nei file senza `tab_index`/`tab_stop`/`focus_visible` (passive.md §B,
         «grep a zero»); norole = stessi siti nei file senza `.aria_label(` né `.role(Role::` (passive.md §F).
  hover  `.hover(` istantanei in Kosmos, test e nucleo esclusi (passive.md §B «Hover animato»: 34).
  senza uso  Tipi pubblici di Kosmos (struct/enum/trait di primo livello nelle otto famiglie) che nessuna app importa o nomina
         (A-07b; metodo di riuso-token.md §1.2, codice in `scripts/tipi_senza_uso.py`): «n / totale». Sono le app sul
         checkout corrente, quindi il numero scende quando le app adottano la v2.
  tok    Token stimati dell'indice del catalogo docs/catalogo/INDICE.md (PIANO.md traguardo 3: ≤ 6.000; generato da
         scripts/catalogo.py, A-01). Stima: caratteri / 4.
"""
SITO = r"\.on_click\(|\.on_mouse_down\(|\.on_mouse_up\(|\.on_key_down\("
SPACING_PX_CALL = r"\.(?:gap|gap_x|gap_y|p|px|py|pt|pb|pl|pr|m|mx|my|mt|mb|ml|mr)\(px\((?!-?[0-9.]+\))"
import argparse
import datetime
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import tipi_senza_uso

HOME = Path.home() / "repos"
KOSMOS = Path(__file__).resolve().parent.parent  # il checkout che contiene lo script (anche una worktree)
APPS = {
    "kosmos": (KOSMOS, "crates/kosmos/src", []),
    "athena": (HOME / "athena", "apps/athena-desktop/src", ["backend/", "strings/"]),
    "riftgate": (HOME / "Riftgate", "desktop-native/src", []),
}


SPACING_UTILITY = r"\.(?:gap|gap_x|gap_y|p|px|py|pt|pb|pl|pr|m|mx|my|mt|mb|ml|mr)_[0-9]"


def file_esenti(ratchet: str) -> set:
    """File del cricchetto dell'interazione che non hanno controlli: `// eccezione §C3` (controllo con tastiera propria) o
    `// non-controllo §C3` (stop_propagation, tastiera di contenitore, trascinamento: focus e ruolo sono dei Control
    dentro o del nucleo; il cricchetto ne fissa il numero, quindi un sito nuovo fa comunque fallire la guardia)."""
    return {m.group(1) for m in re.finditer(r'\("([^"]+)", \d+\),\s*// (?:eccezione|non-controllo) §C3', ratchet)}


def is_test_file(rel: str) -> bool:
    name = rel.rsplit("/", 1)[-1]
    return name.endswith("_tests.rs") or name == "tests.rs" or name.startswith("tests_") or "/tests/" in "/" + rel


LAYOUT_CONST = r"^\s*(?:pub(?:\([a-z]+\))? )?const [A-Z][A-Z0-9_]*: Pixels = px\((\d+)\.?\);"


def px_count(files) -> int:
    """Siti px (definizione in testa): le righe `const NOME: Pixels = px(N.);` con N > 48 non si contano."""
    tot = 0
    for _, p in files:
        righe = [l for l in code_lines(p) if not ((m := re.match(LAYOUT_CONST, l)) and int(m.group(1)) > 48)]
        testo = "\n".join(righe)
        tot += sum(len(re.findall(pat, testo)) for pat in (r"\bpx\(-?[0-9.]+\)", SPACING_UTILITY, SPACING_PX_CALL))
    return tot


def code_lines_n(path: Path):
    """Come `code_lines`, ma con il numero di riga (da 1) del file."""
    out = []
    righe = path.read_text(errors="replace").splitlines()
    for n, line in enumerate(righe):
        s = line.strip()
        # Il modulo di test chiude il codice; un `#[cfg(test)]` su una funzione o un campo no.
        if s.startswith("#[cfg(test)]") and re.match(r"(pub(\([a-z]+\))? )?mod\b", (righe[n + 1] if n + 1 < len(righe) else "").strip()):
            break
        if s and not s.startswith("//"):
            out.append((n + 1, line))
    return out


def code_lines(path: Path):
    """Righe di codice: senza commenti `//`, righe vuote e dal primo `#[cfg(test)]` in poi."""
    return [l for _, l in code_lines_n(path)]


def raw_lines(path: Path):
    """Righe fino al primo `#[cfg(test)]`, commenti e vuote comprese (come il conteggio «righe UI» dell'analisi)."""
    out = []
    for line in path.read_text(errors="replace").splitlines():
        if line.strip().startswith("#[cfg(test)]"):
            break
        out.append(line)
    return out


def rs_files(root: Path, sub: str, excl=()):
    base = root / sub
    for p in sorted(base.rglob("*.rs")):
        rel = p.relative_to(base).as_posix()
        if is_test_file(rel) or any(rel.startswith(e) for e in excl):
            continue
        yield rel, p


def git_added(repo: Path, sub: str, excl, da: str, a: str) -> int:
    out = subprocess.run(
        ["git", "-C", str(repo), "log", "--no-merges", f"--since={da} 00:00:00", f"--until={a} 23:59:59",
         "--numstat", "--format=", "--", sub],
        capture_output=True, text=True, check=True).stdout
    tot = 0
    for l in out.splitlines():
        parts = l.split("\t")
        if len(parts) != 3 or not parts[0].isdigit() or not parts[2].endswith(".rs"):
            continue
        rel = parts[2][len(sub) + 1:]
        if is_test_file(rel) or any(rel.startswith(e) for e in excl):
            continue
        tot += int(parts[0])
    return tot


def rg_count(pattern: str, files) -> int:
    return sum(len(re.findall(pattern, "\n".join(code_lines(p)))) for _, p in files)


CATENA = r"\bdiv\(\)|\bh_flex\(\)|\bv_flex\(\)"


def usa_kosmos(p: Path) -> bool:
    return bool(re.search(r"\bkosmos\b", p.read_text(errors="replace")))


def is_view(p: Path) -> bool:
    """File di vista: nelle righe fino al `#[cfg(test)]` ha una catena, `IntoElement` o `AnyElement`."""
    return bool(re.search(CATENA + r"|\bIntoElement\b|\bAnyElement\b", "\n".join(raw_lines(p))))


def usa_gpui_kit(p: Path) -> bool:
    return bool(re.search(r"^\s*(?:pub )?use gpui_kit\b", p.read_text(errors="replace"), re.M))


def catene(files) -> int:
    """Catene di layout nei file che importano `kosmos`."""
    return rg_count(CATENA, [(rel, p) for rel, p in files if usa_kosmos(p)])


def misura(da: str, a: str) -> dict:
    r = {}
    add = {k: git_added(root, sub, ex, da, a) for k, (root, sub, ex) in APPS.items()}
    r["add"] = add
    r["k100"] = 100 * add["kosmos"] / max(1, add["athena"] + add["riftgate"])
    r["k100_athena"] = 100 * add["kosmos"] / max(1, add["athena"])

    root, sub, ex = APPS["athena"]
    files = list(rs_files(root, sub, ex))
    view = [(rel, p) for rel, p in files if is_view(p)]
    r["view_lines"] = sum(len(raw_lines(p)) for _, p in view)
    r["catene"], r["catene_rg"] = (catene(rs_files(*APPS[a][:1], APPS[a][1], APPS[a][2])) for a in ("athena", "riftgate"))
    r["catene100"] = 100 * r["catene"] / max(1, r["view_lines"])
    r["gk_view"] = {a: sum(usa_gpui_kit(p) for _, p in rs_files(*APPS[a][:1], APPS[a][1], APPS[a][2]) if is_view(p))
                    for a in ("athena", "riftgate")}
    r["prim"] = rg_count(r"\b(?:Col|Stack|Cluster|Grid)::", files)

    root, sub, ex = APPS["kosmos"]
    kfiles = list(rs_files(root, sub, ex))
    spac = [(rel, p) for rel, p in kfiles if rel.split("/")[0] in ("components", "modules", "panels", "overlays", "data", "instruments")]
    r["px"] = px_count(spac)
    # Interazione: solo i siti fuori dal nucleo `components/interact/` (CONTRATTI §C3), che ne dà focus, ruolo e hover.
    outside = [(rel, p) for rel, p in kfiles if not rel.startswith("components/interact/")]
    # Come la guardia: le righe `// componente` (metodo di un componente) e i file con eccezione motivata §C3 nel cricchetto non sono siti.
    ratchet = (Path(root) / sub / ".." / "tests/it/interact_guard/ratchet.rs").read_text()
    eccezioni = file_esenti(ratchet)
    # Come la guardia: `// componente: <Tipo>` esenta solo se Tipo è un `pub struct`/`pub trait` di Kosmos e il file lo nomina.
    tipi = {m.group(1) for _, p in kfiles for m in re.finditer(r"^\s*pub (?:struct|trait) (\w+)", p.read_text(errors="replace"), re.M)}
    def esente(l, testo):
        m = re.search(r"// componente:?\s*(\w+)", l)
        return bool(m) and m.group(1) in tipi and testo.count(m.group(1)) > 1
    def siti(f):
        testo = f[1].read_text(errors="replace")
        return sum(len(re.findall(SITO, l)) for l in code_lines(f[1]) if not esente(l, testo))
    click = [f for f in outside if f[0] not in eccezioni and siti(f)]
    r["clic"] = sum(siti(f) for f in click)
    r["nofocus"] = sum(siti(f) for f in click
                       if not re.search(r"tab_index|tab_stop|focus_visible", "\n".join(code_lines(f[1]))))
    r["norole"] = sum(siti(f) for f in click
                      if not re.search(r"\.aria_label\(|\.role\(Role::", "\n".join(code_lines(f[1]))))
    r["hover"] = rg_count(r"\.hover\(", outside)

    tipi, _, senza = tipi_senza_uso.misura()
    r["senza_uso"] = (len(senza), len(tipi))

    src = KOSMOS / "docs" / "catalogo" / "INDICE.md"
    r["tok"] = len(src.read_text()) // 4
    r["tok_src"] = src.name
    return r


def riga(d: str, da: str, a: str, r: dict, etichetta: str) -> str:
    c = lambda x, n=1: f"{x:.{n}f}".replace(".", ",")
    return (f"| {d} | {da} … {a} | {c(r['k100'], 0)} ({c(r['k100_athena'], 0)}) | {r['catene']} ({c(r['catene100'])}) | {r['catene_rg']} | "
            f"{r['prim']} | {r['gk_view']['athena']} / {r['gk_view']['riftgate']} | {r['px']} | {r['nofocus']} / {r['norole']} | {r['hover']} | {r['tok']} | {r['senza_uso'][0]} / {r['senza_uso'][1]} | {etichetta} |")


INTESTA = """## KPI

Misurati da `scripts/kpi.py` (definizioni in testa allo script); traguardi in `docs/PIANO.md` §Traguardi. Una riga a ogni
chiusura di fase. Colonne: **K/100** righe aggiunte in Kosmos ogni 100 nelle app (tra parentesi: solo Athena, come
l'analisi); **catene** `div()/h_flex()/v_flex()` nei file Athena che usano Kosmos (tra parentesi: ogni 100 righe di vista); **catene Riftgate** le stesse in `desktop-native/src`;
**prim.** usi di Col/Stack/Cluster/Grid; **vista con gpui_kit** file di vista (come per le catene) con un `use gpui_kit` (Athena / Riftgate; C3 di F3); **px** letterali `px(N)` e utility di spaziatura numeriche in Kosmos (da P-02); **senza focus / senza ruolo** siti
`.on_click(` in file senza `tab_index` / senza `aria_label` o ruolo; **hover** `.hover(` istantanei; **token** stimati del
catalogo (caratteri / 4); **tipi senza uso** tipi pubblici che nessuna app usa, su tutti (A-07b).

| data | periodo | K/100 | catene | catene Riftgate | prim. | vista con gpui_kit | px | senza focus / ruolo | hover | token | tipi senza uso | nota |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
"""


def scrivi(rg: str):
    f = KOSMOS / "docs" / "MISURE.md"
    t = f.read_text()
    if "\n## KPI\n" not in t:
        t = t.rstrip("\n") + "\n\n" + INTESTA + rg + "\n"
    else:
        head, tail = t.split("\n## KPI\n", 1)
        nxt = re.search(r"\n## ", tail)
        sez, resto = (tail[:nxt.start()], tail[nxt.start():]) if nxt else (tail, "")
        # la riga va in fondo alla prima tabella (quella dei KPI), prima delle note e delle altre tabelle
        lines = sez.split("\n")
        last = next(i for i, l in enumerate(lines) if l.startswith("|---"))
        while last + 1 < len(lines) and lines[last + 1].startswith("| "):
            last += 1
        lines.insert(last + 1, rg)
        t = head + "\n## KPI\n" + "\n".join(lines) + resto
    f.write_text(t)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--data", default=datetime.date.today().isoformat())
    ap.add_argument("--da", default="2026-11-09")
    ap.add_argument("--a")
    ap.add_argument("--etichetta", default="")
    ap.add_argument("--stampa", action="store_true")
    o = ap.parse_args()
    a = o.a or o.data
    r = misura(o.da, a)
    rg = riga(o.data, o.da, a, r, o.etichetta)
    print(rg)
    print(f"# aggiunte {r['add']}, righe di vista Athena {r['view_lines']}, siti on_click {r['clic']}, "
          f"token da {r['tok_src']}", file=sys.stderr)
    if not o.stampa:
        scrivi(rg)


if __name__ == "__main__":
    main()
