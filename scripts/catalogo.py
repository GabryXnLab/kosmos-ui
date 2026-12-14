"""Catalogo di Kosmos generato dal codice (voce A-01).

Dai sorgenti di crates/kosmos/src (commenti `///`, firme, `pub use`) scrive:
  docs/catalogo/INDICE.md       una riga per simbolo pubblico (≤ 6.000 token), raggruppate per famiglia
  docs/catalogo/<famiglia>.md   firme, doc e metodi pubblici di ogni simbolo della famiglia
  docs/catalogo/icone.md        le varianti di `IconName` (gpui-kit-assets della versione in Cargo.lock)
  llms.txt                      indice per agenti dei documenti del catalogo

Uso: python3 scripts/catalogo.py              rigenera
     python3 scripts/catalogo.py --controlla  esce 1 se i file sono indietro rispetto al codice (test guardie)
     python3 scripts/catalogo.py --changelog  riscrive CHANGELOG.md dai tag git (non controllato: si fa al rilascio)
"""
import glob, os, re, subprocess, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import api  # noqa: E402  (parser delle firme di scripts/api.sh)
import non_esiste  # noqa: E402  (tabella «non esiste → usa», A-10)

REPO = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SRC = api.SRC
OUT = os.path.join(REPO, "docs", "catalogo")
SUMMARY = 42  # caratteri del riassunto dei tipi nell'indice
MAX_TOKENS = 6000
KIND = {"action": "a", "macro": "S", "struct": "S", "enum": "E", "trait": "T", "fn": "f", "type": "ty", "const": "c", "static": "c"}
MOD = re.compile(r"^(pub(?:\(crate\))?\s+)?mod\s+(\w+)\s*;")


# --- albero dei moduli e superficie pubblica -------------------------------------------------------------------

class Module:
    def __init__(self, path, file, parent=None):
        self.path, self.file, self.parent = path, file, parent
        self.children = {}  # nome -> (pub, Module)
        self.lines = api.read(file)
        self._exports = None

    def child_file(self, name):
        base = os.path.dirname(self.file) if os.path.basename(self.file) in ("lib.rs", "mod.rs") \
            else self.file[:-3]
        for f in (os.path.join(base, name + ".rs"), os.path.join(base, name, "mod.rs")):
            if os.path.exists(f):
                return f
        return None


def build(path, file, parent=None):
    m = Module(path, file, parent)
    for i, l in enumerate(m.lines):
        g = MOD.match(l)
        if not g or g.group(2).startswith("test") or (i and "cfg(test)" in m.lines[i - 1]):
            continue
        f = m.child_file(g.group(2))
        if f:
            m.children[g.group(2)] = (g.group(1) is not None and "crate" not in g.group(1), build(path + [g.group(2)], f, m))
    return m


def use_statements(lines):
    """testo di ogni `pub use …;` a inizio riga, anche su più righe."""
    i = 0
    while i < len(lines):
        if lines[i].startswith("pub use "):
            s = lines[i]
            while not s.rstrip().endswith(";"):
                i += 1
                s += " " + lines[i].strip()
            yield s[len("pub use "):].rstrip().rstrip(";")
        i += 1


def parse_tree(s):
    """`a::{b, c as d, e::*}` -> [(["a","b"], "b"), (["a","c"], "d"), (["a","e","*"], "*")]."""
    s = re.sub(r"\s+", " ", s).strip()

    def split_top(t):
        parts, depth, cur = [], 0, ""
        for ch in t:
            depth += (ch == "{") - (ch == "}")
            if ch == "," and depth == 0:
                parts.append(cur)
                cur = ""
            else:
                cur += ch
        return [p.strip() for p in parts + [cur] if p.strip()]

    def walk(prefix, t):
        if "{" in t and (t.index("{") < t.index(" as ") if " as " in t else True):
            head, body = t.split("{", 1)
            head = [x for x in head.split("::") if x]
            res = []
            for p in split_top(body[: body.rindex("}")]):
                res += walk(prefix + head, p)
            return res
        alias = None
        if " as " in t:
            t, alias = [x.strip() for x in t.split(" as ")]
        segs = prefix + t.split("::")
        if segs[-1] == "self":
            segs = segs[:-1]
        return [(segs, alias or segs[-1])]

    return walk([], s)


def exports(m):
    """nome pubblico -> definizione: ("def", file, riga, tipo, nome) o ("ext", percorso)."""
    if m._exports is not None:
        return m._exports
    m._exports = {}
    out = {}
    for i, l in enumerate(m.lines):
        g = api.ITEM.match(l)
        if g and not g.group(1):
            out[g.group(3)] = ("def", m.file, i, g.group(2), g.group(3))
    for stmt in use_statements(m.lines):
        for segs, alias in parse_tree(stmt):
            out.update(resolve(m, segs, alias))
    m._exports = out
    return out


def resolve(m, segs, alias):
    cur, rest = m, list(segs)
    if rest[0] == "crate":
        while cur.parent:
            cur = cur.parent
        rest = rest[1:]
    while rest and rest[0] in ("self", "super"):
        cur = cur.parent if rest[0] == "super" else cur
        rest = rest[1:]
    if rest[0] not in cur.children and cur is m and rest[0] not in ("*",):
        return {alias: ("ext", "::".join(segs), m.file)} if alias != "*" else {}
    for k, s in enumerate(rest):
        if s == "*":
            return dict(exports(cur))
        if k == len(rest) - 1:
            if s in exports(cur):
                return {alias: exports(cur)[s]}
            # struct scritta da una macro del modulo (`labels!` in labels.rs): la riga `Nome {` dell'invocazione
            k = next((k for k, l in enumerate(cur.lines) if re.match(r"^\s+%s\s*\{\s*$" % re.escape(s), l)), None)
            if k is not None and s not in cur.children:
                return {alias: ("def", cur.file, k, "macro", s)}
            # azione di `actions!(…)` di gpui: il nome da solo su una riga
            k = next((k for k, l in enumerate(cur.lines) if re.match(r"^\s+%s\s*,?\s*$" % re.escape(s), l)), None)
            if k is not None and s not in cur.children:
                return {alias: ("def", cur.file, k, "action", s)}
            return {}  # un modulo ri-esportato è un percorso, non un simbolo
        if s not in cur.children:
            return {}
        cur = cur.children[s][1]
    return {}


def public_surface(root):
    """definizione -> (percorso pubblico più corto, modulo che la espone)."""
    best = {}
    stack = [root]
    while stack:
        m = stack.pop()
        if m.path == ["prelude"]:  # rimette in fila i nomi di altri moduli e del renderer: non è una superficie nuova
            continue
        for name, d in exports(m).items():
            key = d[1:3] if d[0] == "def" else d
            p = "::".join(["kosmos"] + m.path + [name])
            if key not in best or len(p) < len(best[key][0]):
                best[key] = (p, d, m)
        stack += [c for pub, c in m.children.values() if pub]
    return best.values()


def family_of(d, m):
    f = d[1] if d[0] == "def" else d[2]
    r = os.path.relpath(f, SRC)
    top = r.split(os.sep)[0]
    return top[:-3] if top.endswith(".rs") else top


# --- testi --------------------------------------------------------------------------------------------------------

def doc_text(lines):
    return " ".join(l.strip()[3:].strip() for l in lines).strip()


def summary(d):
    if d[0] == "ext":
        return "ri-esportato da `%s`" % d[1]
    t = doc_text(api.doc_above(api.read(d[1]), d[2]))
    t = re.sub(r"\[(`[^`]+`)\](\([^)]*\))?", r"\1", t)  # [`Tipo`] -> `Tipo`
    t = re.split(r"(?<=[\w\)`»])[.:;] | — ", t)[0].rstrip(".:")
    if len(t) > SUMMARY:
        t = t[: SUMMARY - 1].rsplit(" ", 1)[0] + "…"
    return t


def symbol_block(path, d):
    name = path.rsplit("::", 1)[1]
    if d[0] == "ext":
        icone = " Varianti in [icone.md](icone.md)." if name == "IconName" else ""
        return ["### `%s`" % name, "", "`%s`, ri-esportato da `%s`.%s" % (path, d[1], icone), ""]
    _, f, i, kind, orig = d
    L = api.read(f)
    head = "### `%s`" % name + (" (`%s`)" % orig if orig != name else "")
    res = [head, "", "`%s` · `%s`" % (path, os.path.relpath(f, REPO)), ""]
    doc = doc_text(api.doc_above(L, i))
    if doc:
        res += [doc, ""]
    body = {"action": lambda L, i: ["actions!(…, [%s])  // azione gpui" % L[i].strip().rstrip(",")],
            "enum": api.enum_body, "macro": api.enum_body, "struct": api.struct_body}.get(kind, api.signature)(L, i)
    res += ["```rust"] + body
    if kind in ("struct", "enum", "trait", "macro"):
        base = os.path.dirname(f)
        paths = [q for q in api.files() if os.path.dirname(q).startswith(base)] \
            if os.path.basename(f) == "mod.rs" else [f]
        for md, ms in api.methods(orig, paths):
            res += [x.replace("    ///", "    //", 1) for x in md[:1]] + ms
    res += ["```", ""]
    return res


def icons():
    lock = open(os.path.join(REPO, "Cargo.lock"), encoding="utf-8").read()
    ver = re.search(r'name = "gpui-kit-assets"\nversion = "([^"]+)"', lock).group(1)
    home = os.environ.get("CARGO_HOME", os.path.expanduser("~/.cargo"))
    dirs = glob.glob(os.path.join(home, "registry", "src", "*", "gpui-kit-assets-" + ver))
    if not dirs:
        sys.exit("gpui-kit-assets %s non trovato in %s/registry/src: cargo fetch" % (ver, home))
    d = dirs[0]
    stems = sorted(f[:-4] for f in os.listdir(os.path.join(d, "assets", "icons")) if f.endswith(".svg"))
    variant = lambda s: "".join(p[:1].upper() + p[1:].lower() for p in re.split(r"[-_.]", s) if p)
    base = {l.strip()[len("icons/"):-4] for l in open(os.path.join(d, "default-icons.txt")) if l.strip()}
    names = sorted(variant(s) for s in stems)
    basic = sorted(variant(s) for s in stems if s in base)
    return ver, names, basic


def render():
    root = build([], os.path.join(SRC, "lib.rs"))
    fams = {}
    for path, d, m in public_surface(root):
        fams.setdefault(family_of(d, m), []).append((path, d))
    files = {}
    n_sym = sum(len(v) for v in fams.values())
    idx = ["# Indice del catalogo di Kosmos", "",
           "Generato da `scripts/catalogo.py` dai sorgenti: non modificarlo a mano. Una riga per simbolo pubblico (%d): "
           "nome, tipo (S struct, E enum, T trait, ty type, f fn, c const, a azione gpui, re ri-esportato da gpui-kit) e, per i tipi, "
           "l'inizio della doc. Firme, doc intera e metodi nel file della famiglia o con `scripts/api.sh <Simbolo>`; "
           "icone in [icone.md](icone.md); nomi che non esistono (Trash2, Text::caption su gpui_kit…) in [non-esiste.md](non-esiste.md); guida d'uso e pattern in `docs/CATALOGO.md`." % n_sym, ""]
    for fam in sorted(fams):
        items = sorted(fams[fam], key=lambda x: x[0].rsplit("::", 1)[1].lower())
        idx += ["## %s · [%s.md](%s.md)" % (fam, fam, fam), "", "```text"]
        for path, d in items:
            name = path.rsplit("::", 1)[1]
            k = KIND[d[3]] if d[0] == "def" else "re"
            s = summary(d) if k in ("S", "E", "T", "ty") else ""
            idx.append("%s %s%s" % (name, k, (" " + s) if s else ""))
        idx += ["```", ""]
        body = ["# Kosmos · %s" % fam, "",
                "Generato da `scripts/catalogo.py`: non modificarlo a mano. %d simboli; indice in [INDICE.md](INDICE.md)."
                % len(items), ""]
        for path, d in items:
            body += symbol_block(path, d)
        files[os.path.join(OUT, fam + ".md")] = "\n".join(body).rstrip() + "\n"
    files[os.path.join(OUT, "INDICE.md")] = "\n".join(idx).rstrip() + "\n"
    tok = len(files[os.path.join(OUT, "INDICE.md")]) // 4  # stessa stima di kpi.py
    if tok > MAX_TOKENS:
        sys.exit("INDICE.md ~%d token, oltre %d (PIANO.md traguardo 3): accorcia SUMMARY o le prime frasi delle doc"
                 % (tok, MAX_TOKENS))
    files[os.path.join(OUT, "non-esiste.md")] = "\n".join([
        "# Non esiste → usa", "",
        "Generato da `scripts/catalogo.py` da `scripts/non_esiste.py`: i nomi inventati più spesso dagli agenti "
        "(errori di compilazione nei transcript), con cosa usare. `scripts/api.sh <nome>` risponde con la stessa riga. "
        "Tipo: alias = esiste ora in Kosmos (le deprecate dicono cosa usare), importa = il nome c'è, manca un `use`, "
        "icona = variante di `IconName` con altro nome, gpui = manca in GPUI.", ""] + non_esiste.table() + [""])
    ver, names, basic = icons()
    only_all = [n for n in names if n not in set(basic)]
    files[os.path.join(OUT, "icone.md")] = "\n".join([
        "# Icone (`IconName`)", "",
        "Generato da `scripts/catalogo.py` da gpui-kit-assets %s. `IconName::<Variante>`; le %d di `Assets` (set di base) "
        "bastano con `with_assets(Assets)`, le altre %d vogliono `AllAssets` (catalogo Lucide completo)." % (ver, len(basic), len(only_all)),
        "", "## In `Assets` (%d)" % len(basic), "", " ".join(basic), "",
        "## Solo in `AllAssets` (%d)" % len(only_all), "", " ".join(only_all), ""])
    llms = ["# Kosmos", "",
            "> Design system e componenti GPUI comuni alle app desktop (Athena, Riftgate, Iris): l'app dà un `Theme`, "
            "i componenti leggono solo i token. Catalogo generato dal codice da `scripts/catalogo.py`.", "",
            "## Catalogo", "",
            "- Un solo `use kosmos::prelude::*;` in testa a ogni schermata (componenti, moduli, primitive di layout, token, `Labels` e i nomi del renderer che una vista nomina); fuori per scelta `div`, `px`, `Styled`, `Hsla`, colori e `Animation`: `crates/kosmos/src/prelude.rs`",
            "- [Indice](docs/catalogo/INDICE.md): una riga per simbolo pubblico, da leggere per primo",
            "- [Icone](docs/catalogo/icone.md): varianti di `IconName`",
            "- [Non esiste → usa](docs/catalogo/non-esiste.md): nomi inventati dagli agenti e il nome giusto",
            "- [Guida d'uso](docs/CATALOGO.md): regole, esempi compilati, pattern",
            "- [Ricette](docs/ricette/): schemi di schermata",
            "- [Storia delle versioni](CHANGELOG.md)", "",
            "## Famiglie", ""]
    llms += ["- [%s](docs/catalogo/%s.md): %d simboli" % (f, f, len(fams[f])) for f in sorted(fams)]
    files[os.path.join(REPO, "llms.txt")] = "\n".join(llms) + "\n"
    return files


def git(*args):
    return subprocess.run(["git", "-C", REPO] + list(args), capture_output=True, text=True, check=True).stdout


def changelog():
    tags = git("tag", "-l", "--sort=v:refname", "--format=%(refname:short)\t%(creatordate:short)\t%(contents:subject)")
    rows, prev = [], None
    for line in tags.splitlines():
        tag, date, subj = line.split("\t", 2)
        subj = re.sub(r"^(Kosmos\s+)?v?%s\s*:?\s*" % re.escape(tag.lstrip("v")), "", subj).strip()
        if subj.startswith("chore(release)") and prev:
            # tag su un commit di rilascio: le voci sono i commit feat, fix e merge dal tag precedente
            log = git("log", "--first-parent", "--format=%s", "%s..%s" % (prev, tag)).splitlines()
            log = [re.sub(r"^\w+(\([^)]*\))?!?:\s*", "", x) for x in log if re.match(r"(feat|fix|merge)\b", x)]
            subj = "; ".join(log[:5]) + (" (e altri %d)" % (len(log) - 5) if len(log) > 5 else "")
        rows.append("- **%s** (%s) %s" % (tag, date, subj))
        prev = tag
    res = ["# Storia delle versioni", "",
           "Dai tag git (messaggio del tag, o i commit feat, fix e merge dal tag precedente); rotture di firma della v2 in "
           "`docs/MIGRAZIONE-2.md`. Si riscrive al rilascio con `python3 scripts/catalogo.py --changelog`.", ""]
    with open(os.path.join(REPO, "CHANGELOG.md"), "w", encoding="utf-8") as f:
        f.write("\n".join(res + rows[::-1]) + "\n")


def main():
    if "--changelog" in sys.argv:
        return changelog()
    files = render()
    if "--controlla" in sys.argv:
        stale = [p for p, t in files.items()
                 if not os.path.exists(p) or open(p, encoding="utf-8").read() != t]
        extra = [p for p in glob.glob(os.path.join(OUT, "*.md")) if p not in files]
        for p in stale + extra:
            print("catalogo indietro: %s" % os.path.relpath(p, REPO))
        if stale or extra:
            sys.exit("rigenera con: python3 scripts/catalogo.py")
        return
    os.makedirs(OUT, exist_ok=True)
    for p in glob.glob(os.path.join(OUT, "*.md")):
        if p not in files:
            os.remove(p)
    for p, t in files.items():
        with open(p, "w", encoding="utf-8") as f:
            f.write(t)
    print("catalogo: %d file, indice ~%d token" % (len(files), len(files[os.path.join(OUT, "INDICE.md")]) // 4))


if __name__ == "__main__":
    main()
