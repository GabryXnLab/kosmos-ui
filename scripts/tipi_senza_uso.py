#!/usr/bin/env python3
"""Tipi pubblici di Kosmos che nessuna app usa (metodo di docs/analisi-2026-11-24/riuso-token.md §1.2).

Tipi: `pub struct/enum/trait` di primo livello nelle famiglie components, modules, plot (senza net), math_edit, panels,
instruments, data, overlays. Un tipo è «usato» da un'app se il suo nome compare in un `use kosmos::...;` (anche a gruppi),
in un percorso `kosmos::…::Nome`, oppure (import `kosmos::prelude::*` / `kosmos::*`) come nome non qualificato. Sola lettura sulle app.

  scripts/tipi_senza_uso.py [Nome …]   # senza argomenti: totali e primi senza uso; con nomi: dove sono usati
"""
import re
import sys
from pathlib import Path

KOSMOS = Path(__file__).resolve().parent.parent
FAMIGLIE = ("components", "modules", "plot", "math_edit", "panels", "instruments", "data", "overlays")
APPS = {"athena": (Path.home() / "repos/athena", ["apps", "crates"]), "riftgate": (Path.home() / "repos/Riftgate", ["desktop-native"])}
TIPO = re.compile(r"^pub (?:struct|enum|trait) (\w+)", re.M)


def tipi() -> dict:
    out = {}
    src = KOSMOS / "crates/kosmos/src"
    for fam in FAMIGLIE:
        for p in sorted((src / fam).rglob("*.rs")):
            rel = p.relative_to(src).as_posix()
            if rel.startswith("plot/net") or rel.endswith("tests.rs") or "_tests" in rel or "/tests/" in rel:
                continue
            for m in TIPO.finditer(p.read_text(errors="replace")):
                out[m.group(1)] = fam
    return out


def parole(file: Path) -> set:
    """Nomi che il file importa da kosmos o che nomina con percorso; con un import a glob, ogni parola del file."""
    t = re.sub(r"//[^\n]*", "", file.read_text(errors="replace"))
    if "kosmos" not in t:
        return set()
    w = set()
    glob = False
    for m in re.finditer(r"\buse\s+kosmos\b[^;]*;", t):
        w |= set(re.findall(r"\w+", m.group(0)))
        glob |= bool(re.search(r"::\*\s*[;,}]|prelude::\*", m.group(0)))
    for m in re.finditer(r"\bkosmos::(?:\w+::)*\w+", t):
        # solo il primo nome maiuscolo del percorso: in `kosmos::Items::Center` il tipo è `Items`
        w |= {next((x for x in m.group(0).split("::")[1:] if x[:1].isupper()), "")}
    # con il glob un nome conta solo se non è un membro (`Items::Center`, `x.Split`)
    return w | set(re.findall(r"(?<![:\w.])([A-Z]\w*)", t)) if glob else w


def usi(nomi) -> dict:
    """nome -> {app: [file, …]}; i file di test (`tests/`, `*_tests.rs`) contano come uso."""
    r = {n: {} for n in nomi}
    for app, (root, subs) in APPS.items():
        for sub in subs:
            for p in sorted((root / sub).rglob("*.rs")) if (root / sub).is_dir() else []:
                if "/target/" in p.as_posix() or "/vendor/" in p.as_posix() or "/.claude/" in p.as_posix():
                    continue
                for n in parole(p) & r.keys():
                    r[n].setdefault(app, []).append(p.relative_to(root).as_posix())
    return r


def misura():
    t = tipi()
    u = usi(t)
    senza = sorted(n for n in t if not u[n])
    return t, u, senza


if __name__ == "__main__":
    t, u, senza = misura()
    if sys.argv[1:]:
        for n in sys.argv[1:]:
            print(n, t.get(n, "?"), {a: f[:3] for a, f in u.get(n, {}).items()} or "nessun uso")
    else:
        print(f"{len(senza)} su {len(t)} tipi senza uso ({100 * len(senza) / len(t):.0f}%)")
