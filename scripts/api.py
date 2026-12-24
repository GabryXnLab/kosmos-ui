import os, re, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import non_esiste
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "crates", "kosmos")
SRC = os.path.normpath(os.path.join(ROOT, "src"))
CATALOGO = os.path.join(ROOT, "examples", "catalogo.rs")
MAX = 60
ITEM = re.compile(r"^(\s*)pub\s+(struct|enum|trait|fn|type|const|static)\s+(\w+)")
out = []

def files():
    for d, _, fs in os.walk(SRC):
        for f in sorted(fs):
            if f.endswith(".rs") and not f.endswith("_tests.rs"):
                yield os.path.join(d, f)

def read(p):
    with open(p, encoding="utf-8") as f:
        return f.read().split("\n")

def rel(p, base=os.path.join(ROOT, "..", "..")):
    return os.path.relpath(p, base).replace(os.sep, "/")  # "/" anche su Windows

def doc_above(L, i):
    j, d = i - 1, []
    while j >= 0 and (L[j].strip().startswith("#[") or L[j].strip().startswith("///")):
        if L[j].strip().startswith("///"):
            d.insert(0, L[j].rstrip())
        j -= 1
    return d

def signature(L, i):
    """righe della firma fino a `{` o `;` a parentesi chiuse."""
    sig, depth = [], 0
    for k in range(i, min(i + 30, len(L))):
        sig.append(L[k].rstrip())
        depth += sum(L[k].count(c) for c in "([") - sum(L[k].count(c) for c in ")]")
        s = L[k].rstrip()
        if depth <= 0 and (s.endswith("{") or s.endswith(";") or s.endswith(",") and k == i):
            break
    return sig

def enum_body(L, i):
    body = [L[i].rstrip()]
    for k in range(i + 1, len(L)):
        body.append(L[k].rstrip())
        if L[k].startswith(" " * (len(L[i]) - len(L[i].lstrip())) + "}"):
            break
    return body

def struct_body(L, i):
    s = L[i].rstrip()
    if not s.endswith("{"):
        return [s]
    body = [s]
    ind = len(L[i]) - len(L[i].lstrip())
    for k in range(i + 1, len(L)):
        if L[k].startswith(" " * ind + "}"):
            break
        if re.match(r"\s*pub ", L[k]):
            body.append(L[k].rstrip())
    body.append(" " * ind + "}  // campi non pub omessi")
    return body

def emit(doc, sig, first_doc_only=False):
    out.extend(doc[:1] if first_doc_only else doc[:3])
    out.extend(sig)

def methods(name, paths):
    pat = re.compile(r"^impl(<[^>]*>)?\s+" + re.escape(name) + r"(<[^>]*>)?\s*(where.*)?\{?\s*$")
    for p in paths:
        L = read(p)
        inside = False
        for i, l in enumerate(L):
            if pat.match(l):
                inside = True
            elif inside and l.startswith("}"):
                inside = False
            elif inside and re.match(r"^    pub fn ", l):
                yield doc_above(L, i), signature(L, i)

def example(name):
    if not os.path.exists(CATALOGO):
        return []
    L = read(CATALOGO)
    for i, l in enumerate(L):
        if re.search(r"\b" + re.escape(name) + r"(::|\s*\{|\()", l) and not l.lstrip().startswith(("use ", "//")):
            return ["// catalogo.rs:%d" % (i + 1)] + [x[:200] for x in L[i:i + 3] if x.strip()]
    return []

def symbol(name):
    found = []
    for p in files():
        L = read(p)
        for i, l in enumerate(L):
            m = ITEM.match(l)
            if m and m.group(3) == name and not m.group(1) and m.group(2) in ("struct", "enum", "trait", "fn", "type", "const", "static"):
                found.append((p, L, i, m.group(2)))
    return found

def show_symbol(found, name):
    for p, L, i, kind in found:
        out.append("// %s:%d" % (rel(p), i + 1))
        d = doc_above(L, i)
        if kind == "enum":
            emit(d, enum_body(L, i))
        elif kind == "struct":
            emit(d, struct_body(L, i))
        else:
            emit(d, signature(L, i))
        if kind in ("struct", "enum", "trait"):
            base = os.path.dirname(p)
            paths = [q for q in files() if os.path.dirname(q).startswith(base)] if os.path.basename(p) == "mod.rs" else [p]
            if len(found) == 1:
                paths = [q for q in files() if os.path.dirname(q).startswith(base)]
            for md, ms in methods(name, paths):
                emit(md, ms, True)
    out.extend(example(name))

def family(fam):
    hits = []
    for p in files():
        r = os.path.relpath(p, SRC)
        parts = r[:-3].split(os.sep)
        if fam in parts[:-1] or parts[-1] == fam or (parts[-1] == "mod" and len(parts) > 1 and parts[-2] == fam):
            hits.append(p)
    if not hits:
        sys.exit("nessun simbolo o famiglia «%s» (scripts/api.sh senza argomenti elenca le famiglie)" % fam)
    for p in hits:
        L = read(p)
        for i, l in enumerate(L):
            m = ITEM.match(l)
            if m and not m.group(1):
                s = signature(L, i)[0]
                out.append("%s  // %s:%d" % (s.rstrip(" {"), rel(p, SRC), i + 1))

INDICE = os.path.normpath(os.path.join(ROOT, "..", "..", "docs", "catalogo", "INDICE.md"))


def index_sections():
    """famiglia -> righe dell'indice generato (scripts/catalogo.py)."""
    secs, cur = {}, None
    for l in read(INDICE):
        m = re.match(r"^## (\w+) · ", l)
        if m:
            cur = secs.setdefault(m.group(1), [])
        elif cur is not None and l and not l.startswith("```"):
            cur.append(l)
    return secs


def list_families():
    out.append("Famiglie (docs/catalogo/INDICE.md; `scripts/api.sh <famiglia>` elenca i pub item, `<Simbolo>` le firme):")
    for fam, rows in index_sections().items():
        out.append("  %-16s %3d simboli  docs/catalogo/%s.md" % (fam, len(rows), fam))


# nomi ovvi che non sono un simbolo né una famiglia -> i simboli che fanno quella cosa
VICINI = {"Table": ("DataTable", "TableSource", "Cell", "Column", "DataView")}


def show_near(name):
    rows = {r.split(" ", 1)[0]: r for rs in index_sections().values() for r in rs}
    out.append("// «%s» non è un tipo di Kosmos; `scripts/api.sh <Simbolo>` per le firme di:" % name)
    out.extend(rows[n] for n in VICINI[name])


def from_index(name):
    """simboli che il sorgente non definisce con quel nome (ri-esportati da gpui-kit o rinominati con `as`)."""
    for fam, rows in index_sections().items():
        for r in rows:
            if r.split(" ", 1)[0] == name:
                path = os.path.join(os.path.dirname(INDICE), fam + ".md")
                L = read(path)
                i = L.index("### `%s`" % name) if "### `%s`" % name in L else next(
                    k for k, x in enumerate(L) if x.startswith("### `%s` " % name))
                j = next((k for k in range(i + 1, len(L)) if L[k].startswith("### ")), len(L))
                out.append("// docs/catalogo/%s.md" % fam)
                out.extend(x for x in L[i:j] if x)
                return True
    return False


def main():
    sys.stdout.reconfigure(encoding="utf-8")  # Windows: di default cp1252 su pipe
    if len(sys.argv) < 2:
        list_families()
    else:
        name = sys.argv[1]
        f = symbol(name)
        if f:
            if hit := [r for r in non_esiste.exact(name) if r[3] == "layout"]:
                out.append("// attenzione, in un layout «%s» non è questo tipo:" % name)
                out.extend("//   usa %s" % r[2] for r in hit)
            show_symbol(f, name)
        elif not from_index(name):
            hit = non_esiste.lookup(name)
            if hit:
                out.append("// «%s» non esiste in Kosmos (docs/catalogo/non-esiste.md):" % name)
                out.extend("%s  ->  usa %s  (%d volte, %s)" % (r[0], r[2], r[1], r[3]) for r in hit)
            elif name in VICINI:
                show_near(name)
            else:
                family(name)
    total = len(out)
    for l in out[:MAX]:
        print(l)
    if total > MAX:
        print("// … altre %d righe omesse: rg -n 'pub fn' sul file indicato" % (total - MAX))


if __name__ == "__main__":
    main()
