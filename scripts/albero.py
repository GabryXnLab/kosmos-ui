#!/usr/bin/env python3
"""Controllo d'accessibilità della vetrina sui dump dell'ispettore (P-06, CONTRATTI §C5).

    scripts/albero.py [--tema athena,mono] [--pagine 0,campi,…] [--larghezza 1280] [--paralleli 4] [--tieni DIR]
    scripts/albero.py --json a.json [b.json …]        solo il controllo, su dump già scritti
    scripts/albero.py --app ~/repos/athena:athena-desktop --schermate subjects,study[:VAR=v;VAR2=w]   le schermate demo di un'app
        (A-06, CONTRATTI §C4): `scatta.sh --app … --albero`, stesso controllo, difetti per schermata. Le variabili sono quelle di
        `regressione.sh --app` (per athena-desktop vale ATHENA_DEV_DEMO=1 ATHENA_DEV_SCREEN=<nome>). L'app deve chiamare
        `kosmos::inspect::dump_on_env` dove apre la finestra, altrimenti: «ALBERO NON SCRITTO». I difetti sono dell'app: vanno
        nel suo handoff, non si correggono da qui.

Compila `vetrina` una volta (lock comune con scatta.sh e regressione.sh, copia del binario), apre ogni pagina con la
rail su un Xvfb proprio con `KOSMOS_DUMP_TREE` e controlla l'albero di `kosmos::inspect`:
- ogni nodo `interactive` ha un nome (`label` o `text`); se non è disabilitato è `focusable`;
- ogni nodo interattivo visibile e abilitato misura almeno `min_target` (token `Controls::min_target`) per lato, oppure
  rispetta l'eccezione di spaziatura di WCAG 2.5.8: un cerchio di diametro `min_target` centrato sul nodo non tocca
  altri controlli (né i loro cerchi, se anche loro sono piccoli); i controlli che lo contengono non contano;
- titoli, immagini, avvisi, tabelle e titoli di colonna hanno un testo; i titoli hanno il livello.
Esce 1 con l'elenco dei difetti, 0 se non ce ne sono, 3 se una cattura fallisce.
"""
import argparse
import json
import math
import os
import shutil
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

KOSMOS = Path(__file__).resolve().parent.parent
NAMED = {"heading", "image", "alert", "table", "columnheader", "field"}


def rect(n):
    b = n["bounds"]
    return b["x"], b["y"], b["w"], b["h"]


def contains(o, i):
    return o[0] <= i[0] and o[1] <= i[1] and i[0] + i[2] <= o[0] + o[2] and i[1] + i[3] <= o[1] + o[3]


def circle_hits_rect(cx, cy, r, q):
    nx = min(max(cx, q[0]), q[0] + q[2])
    ny = min(max(cy, q[1]), q[1] + q[3])
    return math.hypot(cx - nx, cy - ny) < r


VALUE = {"textinput", "combobox", "spinbutton", "slider"}


def name(n):
    """Nome accessibile: per i controlli a valore solo l'etichetta (il testo è il valore), per gli altri il testo."""
    if n["role"] in VALUE:
        return (n.get("label") or "").strip()
    return (n.get("label") or n.get("text") or "").strip()


def describe(n):
    x, y, w, h = rect(n)
    return f'{n["role"]} id={n.get("id")} «{name(n)[:40]}» @{x:.0f},{y:.0f} {w:.0f}×{h:.0f}'


def check(tree):
    """Difetti di un dump, come righe di testo."""
    nodes, tmin = tree["nodes"], tree.get("min_target", 24)
    out = []
    active = [n for n in nodes if n.get("interactive") and n["visible"] and not n["disabled"] and rect(n)[2] > 0 and rect(n)[3] > 0]
    small = [n for n in active if min(rect(n)[2:]) < tmin - 0.05]
    for n in nodes:
        if n.get("interactive"):
            if not name(n):
                out.append(f"senza nome: {describe(n)}")
            if not n["disabled"] and not n["focusable"]:
                out.append(f"non raggiungibile da tastiera: {describe(n)}")
        elif n["role"] in NAMED and not name(n):
            out.append(f"{n['role']} senza testo: {describe(n)}")
        if n["role"] == "heading" and n.get("level") is None:
            out.append(f"titolo senza livello: {describe(n)}")
    r = tmin / 2
    for n in small:
        q = rect(n)
        cx, cy = q[0] + q[2] / 2, q[1] + q[3] / 2
        for m in active:
            if m is n:
                continue
            p = rect(m)
            if contains(p, q) or contains(q, p):
                continue
            hit = circle_hits_rect(cx, cy, r, p)
            if not hit and m in small:
                hit = math.hypot(cx - (p[0] + p[2] / 2), cy - (p[1] + p[3] / 2)) < tmin
            if hit:
                out.append(f"bersaglio sotto {tmin:.0f} px e troppo vicino a {describe(m)}: {describe(n)}")
                break
    return out


def pages():
    lines = subprocess.run([sys.executable, str(KOSMOS / "scripts/regressione.py"), "pagine"], check=True, capture_output=True, text=True).stdout.split()
    return [(int(p.split("-", 1)[0]), p) for p in lines]


def build(tmp):
    with open("/tmp/kosmos-scatta-build.lock", "w") as lock:
        import fcntl

        fcntl.flock(lock, fcntl.LOCK_EX)
        crate = KOSMOS / "crates/kosmos"
        (crate / "examples/vetrina/main.rs").touch()
        r = subprocess.run(["cargo", "build", "-q", "--features", "examples", "--example", "vetrina"], cwd=crate, capture_output=True, text=True)
        if r.returncode != 0:
            sys.exit(f"build fallita:\n{r.stderr[-3000:]}")
        meta = json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1", "--no-deps"], cwd=crate, check=True, capture_output=True, text=True).stdout)
        dst = tmp / "vetrina"
        shutil.copy2(Path(meta["target_directory"]) / "debug/examples/vetrina", dst)
        return dst


def free_display():
    with open("/tmp/kosmos-regressione-display.lock", "w") as lock:
        import fcntl

        fcntl.flock(lock, fcntl.LOCK_EX)
        d = 91
        while Path(f"/tmp/.X11-unix/X{d}").exists() or Path(f"/tmp/.X{d}-lock").exists():
            d += 1
        x = subprocess.Popen(["Xvfb", f":{d}", "-nocursor", "-screen", "0", f"{ARGS.larghezza}x900x24"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for _ in range(50):
            if Path(f"/tmp/.X11-unix/X{d}").exists():
                break
            time.sleep(0.1)
        return d, x


def worker(job):
    """Un gruppo di pagine di un tema su un Xvfb proprio: [(tema, pagina, json|None)]."""
    tema, items, binary, outdir = job
    disp, x = free_display()
    res = []
    try:
        for idx, page in items:
            path = outdir / f"{tema}-{page}.json"
            env = dict(os.environ, DISPLAY=f":{disp}", VK_ICD_FILENAMES="/usr/share/vulkan/icd.d/lvp_icd.json", KOSMOS_WINDOW=f"{ARGS.larghezza}x900",
                       KOSMOS_REDUCED_MOTION="1", KOSMOS_PAGE=str(idx), KOSMOS_DUMP_TREE=str(path))
            if tema == "mono":
                env["KOSMOS_THEME"] = "mono"
            app = subprocess.Popen([str(binary)], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            try:
                for _ in range(600):
                    if path.exists() and path.stat().st_size > 0 or app.poll() is not None:
                        break
                    time.sleep(0.1)
                time.sleep(0.1)
            finally:
                app.kill()
                app.wait()
            res.append((tema, page, json.loads(path.read_text()) if path.exists() and path.stat().st_size > 0 else None))
    finally:
        x.kill()
        x.wait()
    return res


def app_main(app, schermate, larghezza):
    """Schermate demo di un'app: ogni dump passa per `scatta.sh --app … --albero`. Esce come il controllo della vetrina."""
    repo, pkg = app.rsplit(":", 1)
    tmp = Path(tempfile.mkdtemp(prefix="kosmos-albero-app-"))
    failed = defects = nodes = 0
    try:
        for v in [q for q in schermate.split(",") if q]:
            nome, _, rest = v.partition(":")
            if rest:
                env = rest.split(";")
            elif pkg == "athena-desktop":
                env = ["ATHENA_DEV_DEMO=1", f"ATHENA_DEV_SCREEN={nome}"]
            else:
                sys.exit(f"schermata {nome}: per {pkg} indica le variabili (nome:VAR=v;VAR2=w)")
            path = tmp / f"{nome}.json"
            r = subprocess.run([str(KOSMOS / "scripts/scatta.sh"), "--app", f"{repo}:{pkg}", "--larghezza", str(larghezza), "--albero", str(path),
                            "KOSMOS_REDUCED_MOTION=1", *env, "-o", str(tmp / f"{nome}.png")], capture_output=True, text=True)
            if not path.exists() or path.stat().st_size == 0:
                print(f"{nome}: ALBERO NON SCRITTO (l'app chiama kosmos::inspect::dump_on_env?)")
                print("\n".join((r.stderr or "").strip().splitlines()[-5:]))
                failed += 1
                continue
            tree = json.loads(path.read_text())
            nodes += len(tree["nodes"])
            for d in check(tree):
                print(f"{nome}: {d}")
                defects += 1
        print(f"{pkg}: {nodes} nodi, {defects} difetti, {failed} falliti")
        sys.exit(3 if failed else 1 if defects else 0)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def main():
    global ARGS
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--tema", default="athena,mono")
    ap.add_argument("--pagine", default="")
    ap.add_argument("--larghezza", type=int, default=1280)
    ap.add_argument("--paralleli", type=int, default=4)
    ap.add_argument("--tieni", help="cartella dove lasciare i dump")
    ap.add_argument("--json", nargs="+", help="controlla solo questi dump")
    ap.add_argument("--app", help="<repo>:<pacchetto> di un'app: ne controlla le schermate di --schermate")
    ap.add_argument("--schermate", default="", help="con --app: nome[:VAR=v;VAR2=w],…")
    ARGS = ap.parse_args()

    if ARGS.app:
        if not ARGS.schermate:
            sys.exit("con --app serve --schermate")
        app_main(os.path.expanduser(ARGS.app), ARGS.schermate, ARGS.larghezza)

    if ARGS.json:
        bad = 0
        for f in ARGS.json:
            for d in check(json.loads(Path(f).read_text())):
                print(f"{f}: {d}")
                bad += 1
        sys.exit(1 if bad else 0)

    want = [q for q in ARGS.pagine.split(",") if q]
    sel = [(i, p) for i, p in pages() if not want or any(q == p.split("-", 1)[1] or q == p or (q.isdigit() and int(q) == i) for q in want)]
    if not sel:
        sys.exit(f"nessuna pagina corrisponde a --pagine {ARGS.pagine}")
    t0 = time.time()
    tmp = Path(tempfile.mkdtemp(prefix="kosmos-albero-"))
    outdir = Path(ARGS.tieni) if ARGS.tieni else tmp
    outdir.mkdir(parents=True, exist_ok=True)
    try:
        binary = build(tmp)
        temi = [t for t in ARGS.tema.split(",") if t]
        jobs = []
        per = max(1, ARGS.paralleli // len(temi))
        for t in temi:
            for k in range(per):
                if sel[k::per]:
                    jobs.append((t, sel[k::per], binary, outdir))
        with ThreadPoolExecutor(len(jobs)) as ex:
            results = [r for rs in ex.map(worker, jobs) for r in rs]
        failed, defects = 0, 0
        for tema, page, tree in sorted(results, key=lambda r: (r[0], r[1])):
            if tree is None:
                print(f"{tema}/{page}: DUMP NON SCRITTO")
                failed += 1
                continue
            for d in check(tree):
                print(f"{tema}/{page}: {d}")
                defects += 1
        nodes = sum(len(t["nodes"]) for *_, t in results if t)
        print(f"{len(results)} dump, {nodes} nodi, {defects} difetti, {failed} falliti, {time.time() - t0:.0f} s")
        sys.exit(3 if failed else 1 if defects else 0)
    finally:
        if not ARGS.tieni or outdir != tmp:
            shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    main()
