"""Dati e layout deterministici del grafo globale (V-03, Tavola 2).

Nessun disegno a caso: i 329 nodi (304 oggetti + 18 concetti mancanti + 7 fantasmi) e i 612 archi sono generati con
seme fisso; le posizioni escono da una disposizione a forze (Fruchterman-Reingold) dentro il riquadro di ogni cartella,
con separazione delle collisioni; le cartelle sono impaginate a ripiani dentro l'involucro di ogni materia.
"""
import math
import random
from collections import defaultdict

SEED = 7341
W, H = 1052, 684  # mondo (1:1 con la tela a 1440 px)

HULLS = {  # materia -> (x, y, w, h)
    "fisica": (10, 10, 630, 325),
    "analisi": (10, 349, 630, 325),
    "geometria": (658, 10, 384, 664),
}
MATERIA_NAME = {"fisica": "Fisica 1", "analisi": "Analisi 1", "geometria": "Geometria"}

# (materia, cartella, n oggetti, chiusa come super-nodo, argomenti)
FOLDERS = [
    ("fisica", "Cinematica", 24, False, ["Moto parabolico", "Cinematica del punto", "Moto rettilineo uniforme", "Moto uniformemente accelerato", "Caduta dei gravi", "Moto circolare uniforme", "Velocità relativa", "Gittata e quota massima", "Accelerazione centripeta", "Legge oraria"]),
    ("fisica", "Dinamica", 31, False, ["Secondo principio", "Primo principio", "Terzo principio", "Forza peso", "Attrito statico", "Attrito dinamico", "Piano inclinato", "Tensione di una fune", "Forza elastica", "Impulso e quantità di moto", "Urti elastici", "Urti anelastici"]),
    ("fisica", "Lavoro ed energia", 17, False, ["Teorema dell'energia cinetica", "Lavoro di una forza", "Energia potenziale", "Conservazione dell'energia", "Potenza", "Forze conservative", "Forza gravitazionale"]),
    ("fisica", "Oscillazioni", 14, False, ["Moto armonico semplice", "Pendolo semplice", "Oscillatore smorzato", "Risonanza", "Energia dell'oscillatore", "Pulsazione e periodo"]),
    ("fisica", "Onde", 16, False, ["Equazione d'onda", "Onde armoniche", "Interferenza", "Onde stazionarie", "Velocità di fase", "Effetto Doppler", "Intensità sonora"]),
    ("fisica", "Termodinamica", 16, True, ["Primo principio della termodinamica", "Gas perfetti", "Cicli termici", "Entropia"]),
    ("analisi", "Limiti e continuità", 20, False, ["Definizione di limite", "Limiti notevoli", "Teorema del confronto", "Continuità", "Teorema di Weierstrass", "Teorema degli zeri", "Forme indeterminate", "Asintoti"]),
    ("analisi", "Derivate", 26, False, ["Derivata prima", "Regole di derivazione", "Derivata della funzione composta", "Teorema di Lagrange", "Teorema di Rolle", "Regola di de l'Hôpital", "Derivata seconda", "Retta tangente", "Differenziale", "Formula di Taylor"]),
    ("analisi", "Studio di funzione", 14, False, ["Studio di funzione", "Massimi e minimi", "Concavità e flessi", "Grafico probabile", "Funzioni monotone", "Punti stazionari"]),
    ("analisi", "Integrali", 18, False, ["Integrale definito", "Teorema fondamentale del calcolo", "Integrazione per parti", "Integrazione per sostituzione", "Primitive", "Integrali impropri", "Area fra curve"]),
    ("analisi", "Serie numeriche", 22, True, ["Serie geometrica", "Criterio del rapporto", "Serie armonica", "Convergenza assoluta"]),
    ("analisi", "Successioni", 12, False, ["Limite di una successione", "Successioni monotone", "Numero di Nepero", "Sottosuccessioni", "Teorema dei carabinieri"]),
    ("geometria", "Vettori", 16, False, ["Vettori in ℝ³", "Scomposizione vettoriale", "Prodotto scalare", "Prodotto vettoriale", "Norma e distanza", "Vettori nel piano", "Versori"]),
    ("geometria", "Matrici e sistemi", 20, False, ["Matrici e operazioni", "Determinante", "Rango", "Teorema di Rouché-Capelli", "Eliminazione di Gauss", "Matrice inversa", "Sistemi lineari"]),
    ("geometria", "Spazi vettoriali", 11, True, ["Base e dimensione", "Sottospazi", "Indipendenza lineare"]),
    ("geometria", "Geometria analitica", 15, False, ["Rette nello spazio", "Piani", "Distanza punto-piano", "Coniche", "Sfera", "Posizione reciproca"]),
    ("geometria", "Trasformazioni lineari", 12, False, ["Autovalori e autovettori", "Diagonalizzazione", "Matrice associata", "Nucleo e immagine", "Rotazioni"]),
]
ROWS = {  # impaginazione a ripiani (nomi delle cartelle)
    "fisica": [["Cinematica", "Dinamica", "Lavoro ed energia"], ["Oscillazioni", "Onde", "Termodinamica"]],
    "analisi": [["Limiti e continuità", "Derivate", "Studio di funzione"], ["Integrali", "Serie numeriche", "Successioni"]],
    "geometria": [["Vettori", "Geometria analitica"], ["Matrici e sistemi", "Trasformazioni lineari"], ["Spazi vettoriali"]],
}
QUOTA = {  # tipo per materia: somma 118 / 112 / 74 (304 oggetti)
    "fisica": dict(nota=34, schema=7, glossario=2, svolti=7, errori=3, mappa=4, tempo=1, formulario=4, esercizio=18, grafico=11, sim=14, eq=10, disegno=2, lavagna=1, vista=0),
    "analisi": dict(nota=36, schema=10, glossario=3, svolti=8, errori=4, mappa=4, tempo=1, formulario=3, esercizio=20, grafico=13, sim=0, eq=8, disegno=0, lavagna=1, vista=1),
    "geometria": dict(nota=21, schema=5, glossario=1, svolti=3, errori=1, mappa=3, tempo=0, formulario=2, esercizio=10, grafico=3, sim=0, eq=21, disegno=1, lavagna=2, vista=1),
}
EQ_NAMES = {
    "Cinematica": ["Equazione della traiettoria", "Leggi orarie x(t), y(t)", "Spazio nel moto uniformemente accelerato", "Velocità nel MUA", "Gittata", "Quota massima", "Tempo di volo", "Velocità angolare"],
    "Dinamica": ["F = m a", "Forza di attrito", "Reazione del piano", "Quantità di moto", "Teorema dell'impulso", "Forza elastica"],
    "Oscillazioni": ["Periodo del pendolo", "Equazione del moto armonico", "Pulsazione ω"],
    "Derivate": ["Derivata del prodotto", "Derivata del quoziente", "Derivata di eˣ", "Derivata di sen x", "Polinomio di Taylor"],
    "Integrali": ["Primitiva di xⁿ", "Formula di integrazione per parti", "Area sotto la curva"],
    "Vettori": ["Prodotto scalare in componenti", "Norma di un vettore", "Prodotto vettoriale in componenti"],
    "Geometria analitica": ["Equazione del piano", "Equazione della retta", "Equazione della sfera", "Distanza punto-piano"],
    "Matrici e sistemi": ["Det 2×2", "Formula di Cramer"],
    "Trasformazioni lineari": ["Equazione caratteristica", "Matrice di rotazione"],
}
CONCETTI = [  # (materia, cartella, nome) concetti della scaletta privi di oggetti nel vault
    ("fisica", "Cinematica", "Moto relativo"), ("fisica", "Dinamica", "Forze apparenti"), ("fisica", "Dinamica", "Attrito volvente"),
    ("fisica", "Lavoro ed energia", "Teorema di König"), ("fisica", "Oscillazioni", "Oscillazioni forzate"), ("fisica", "Onde", "Battimenti"),
    ("analisi", "Limiti e continuità", "Continuità uniforme"), ("analisi", "Derivate", "Teorema di Cauchy"), ("analisi", "Derivate", "Derivata di funzione inversa"),
    ("analisi", "Studio di funzione", "Funzioni convesse"), ("analisi", "Integrali", "Integrali di funzioni razionali"), ("analisi", "Successioni", "Criterio di Cauchy"),
    ("analisi", "Integrali", "Integrale di Riemann"), ("geometria", "Vettori", "Prodotto misto"), ("geometria", "Matrici e sistemi", "Forma normale di Gauss"),
    ("geometria", "Geometria analitica", "Fasci di rette"), ("geometria", "Trasformazioni lineari", "Teorema spettrale"), ("geometria", "Geometria analitica", "Proiezione ortogonale"),
]
FANTASMI = [("fisica", "Cinematica", "Resistenza dell'aria"), ("fisica", "Dinamica", "Moto di un razzo"), ("fisica", "Onde", "Onde sismiche"),
            ("analisi", "Derivate", "Derivata direzionale"), ("analisi", "Integrali", "Integrale di Lebesgue"),
            ("geometria", "Vettori", "Coordinate polari"), ("geometria", "Trasformazioni lineari", "Forma di Jordan")]

REL_TARGET = dict(incorpora=84, richiede=142, applica=119, cita=107, esempio=64, deriva=38, caso=30, vedi=22, contraddice=6)
COMPUTED = dict(applica=80, deriva=16)  # archi calcolati dal CAS (tratteggiati), 96 in tutto

TYPE_TOPIC = {
    "schema": "Schema · {t}", "glossario": "Glossario · {f}", "svolti": "Esercizi svolti · {t}", "errori": "Errori miei · {t}",
    "mappa": "Mappa · {t}", "tempo": "Linea del tempo · {f}", "formulario": "Formulario {f}", "grafico": "Grafico · {t}",
    "sim": "Simulazione · {t}", "disegno": "Disegno · {t}", "lavagna": "Lavagna · {f}", "vista": "Vista · {f}",
}


PRESEED = {("Cinematica", 1): "grafico", ("Cinematica", 2): "eq", ("Cinematica", 3): "formulario", ("Cinematica", 4): "eq",
           ("Cinematica", 5): "esercizio", ("Cinematica", 6): "errori", ("Cinematica", 7): "sim", ("Oscillazioni", 1): "sim"}


def build():
    rnd = random.Random(SEED)
    folders = {}
    for i, (m, name, n, closed, topics) in enumerate(FOLDERS):
        folders[name] = dict(i=i, m=m, name=name, n=n, closed=closed, topics=topics)

    # ---- nodi: tipi per materia assegnati alle cartelle (nota in prima posizione, il resto mescolato)
    nodes, byf = [], defaultdict(list)
    for m in HULLS:
        fl = [f for f in folders.values() if f["m"] == m]
        pool = []
        for k, c in QUOTA[m].items():
            pool += [k] * c
        assert len(pool) == sum(f["n"] for f in fl), (m, len(pool))
        notes = [k for k in pool if k == "nota"]
        rest = [k for k in pool if k != "nota"]
        rnd.shuffle(rest)
        # equazioni: preferisci cartelle che hanno nomi di equazione
        slots = []
        for f in fl:
            slots += [(f["name"], j) for j in range(f["n"])]
        assign = {}
        first = {f["name"]: (f["name"], 0) for f in fl}
        for fn, s in first.items():
            assign[s] = "nota"
            notes.pop()
        for slot, k in PRESEED.items():
            if m == "fisica":
                assign[slot] = k
                rest.remove(k)
        left = notes + rest
        rnd.shuffle(left)
        # distribuzione proporzionale: riempi le cartelle in ordine di indice, ma tipi rari sparsi (shuffle già fatto)
        free = [s for s in slots if s not in assign]
        # le simulazioni vanno in Cinematica/Dinamica/Oscillazioni/Onde: ordina i tipi per vincolo
        left.sort(key=lambda k: 0 if k == "sim" else 1)
        simf = {"Cinematica": 4, "Dinamica": 5, "Oscillazioni": 3, "Onde": 2}
        for s in list(free):
            pass
        for k in [k for k in left if k == "sim"]:
            cand = [s for s in free if s[0] in simf]
            s = rnd.choice(cand)
            assign[s] = k
            free.remove(s)
            left.remove(k)
        rnd.shuffle(left)
        for s, k in zip(free, left):
            assign[s] = k
        for f in fl:
            for j in range(f["n"]):
                nodes.append(dict(kind=assign[(f["name"], j)], m=m, f=f["name"], j=j))

    # ---- nomi
    used, counter = set(), defaultdict(int)
    for nd in nodes:
        f = folders[nd["f"]]
        topics = f["topics"]
        k = nd["kind"]
        if k == "nota":
            i = counter[("nota", nd["f"])]
            counter[("nota", nd["f"])] += 1
            t = topics[i] if i < len(topics) else f"{topics[i % len(topics)]} · approfondimento {i // len(topics)}"
        elif k == "eq":
            eqs = EQ_NAMES.get(nd["f"], [])
            i = counter[("eq", nd["f"])]
            counter[("eq", nd["f"])] += 1
            t = eqs[i] if i < len(eqs) else f"Equazione · {topics[i % len(topics)]}"
        elif k == "esercizio":
            counter["es", nd["f"]] += 1
            t = f"Esercizio {f['i'] + 1}.{counter['es', nd['f']]} · {topics[(counter['es', nd['f']] - 1) % len(topics)]}"
        else:
            tp = topics[rnd.randrange(len(topics))]
            t = TYPE_TOPIC[k].format(t=tp, f=nd["f"])
        base, c = t, 1
        while t in used:
            c += 1
            t = f"{base} {c}"
        used.add(t)
        nd["name"] = t
    # nodi fissi di Moto parabolico & co. (il fuoco della Tavola 3)
    named = {}
    for nd in nodes:
        named.setdefault((nd["f"], nd["kind"]), []).append(nd)
    def force(f, kind, name, idx=0):
        for nd in named[(f, kind)][idx:idx + 1]:
            if nd["name"] != name and name in used:
                for o in nodes:
                    if o["name"] == name:
                        o["name"] += " (copia)"
            nd["name"] = name
            used.add(name)
    force("Cinematica", "grafico", "Traiettoria del proiettile")
    force("Cinematica", "formulario", "Formulario Cinematica") if ("Cinematica", "formulario") in named else None
    force("Oscillazioni", "sim", "Simulazione · Pendolo semplice") if ("Oscillazioni", "sim") in named else None
    for nd in nodes:
        if nd["name"] == "Simulazione · Pendolo semplice":
            nd["name"] = "Pendolo semplice"
    nid = {}
    for i, nd in enumerate(nodes):
        nd["id"] = f"n{i}"
        nd["real"] = True
        nid[nd["name"]] = nd["id"]
    # concetti e fantasmi
    for m, f, name in CONCETTI:
        nodes.append(dict(kind="concetto", m=m, f=f, j=-1, name=name, id=f"n{len(nodes)}", real=False))
    for m, f, name in FANTASMI:
        nodes.append(dict(kind="fantasma", m=m, f=f, j=-1, name=name, id=f"n{len(nodes)}", real=False))
    for nd in nodes:
        byf[nd["f"]].append(nd)
    by_id = {nd["id"]: nd for nd in nodes}

    # ---- archi
    deg = defaultdict(int)
    hubw = {nd["id"]: min(rnd.paretovariate(1.9), 9) for nd in nodes}
    # nodi pilastro attesi (hub): peso alto
    for nd in nodes:
        if nd["real"] and nd["kind"] == "nota" and nd["j"] == 0:
            hubw[nd["id"]] *= 3.2
        if nd["kind"] == "formulario":
            hubw[nd["id"]] *= 2.2
    real = [nd for nd in nodes if nd["real"]]
    ofk = lambda *ks: [nd for nd in real if nd["kind"] in ks]
    edges, seen = [], set()

    capmap = {}

    def wchoice(pool, anchor=None, same_f=.7, same_m=.2):
        ws = []
        for nd in pool:
            w = hubw[nd["id"]] if deg[nd["id"]] < capmap.get(nd["id"], 21) else 0.0
            if anchor is not None:
                if nd["f"] == anchor["f"]:
                    w *= same_f * 30
                elif nd["m"] == anchor["m"]:
                    w *= same_m * 1.2
                else:
                    w *= .06
            ws.append(w)
        return rnd.choices(pool, weights=ws)[0]

    def add(a, b, rel, origin, noswap=False):
        if a["id"] == b["id"]:
            return False
        key = (frozenset((a["id"], b["id"])), rel)
        if key in seen:
            return False
        # niente cicli di relazione "richiede": a richiede b solo se b ha indice minore
        if rel == "richiede" and not noswap and int(a["id"][1:]) <= int(b["id"][1:]) and b["real"]:
            a, b = b, a
        seen.add(key)
        edges.append(dict(a=a["id"], b=b["id"], rel=rel, o=origin))
        deg[a["id"]] += 1
        deg[b["id"]] += 1
        return True

    def gen(rel, n, srcs, tgts, origin="w", tries=40000, computed=0):
        placed = comp = 0
        t = 0
        while placed < n and t < tries:
            t += 1
            a = wchoice(srcs)
            b = wchoice(tgts, a)
            o = origin
            if computed and comp < computed and rnd.random() < .6:
                o = "c"
            if add(a, b, rel, o):
                placed += 1
                comp += o == "c"
        assert placed == n, (rel, placed, n)

    # archi fissi del fuoco della Tavola 3 (Moto parabolico e il suo vicinato)
    byname = {nd["name"]: nd for nd in nodes}
    mp = byname["Moto parabolico"]
    capmap[mp["id"]] = 12
    for nm, rel, o in [("Traiettoria del proiettile", "incorpora", "s"), ("Equazione della traiettoria", "incorpora", "s"),
                       ("Cinematica del punto", "incorpora", "s"), ("Scomposizione vettoriale", "richiede", "w"), ("Derivata prima", "richiede", "w"),
                       ("Formulario Cinematica", "cita", "w"), ("Leggi orarie x(t), y(t)", "richiede", "w"), ("Seconda legge" if False else "Secondo principio", "richiede", "w")]:
        if nm in byname:
            add(mp, byname[nm], rel, o, True)
    eqt = byname["Equazione della traiettoria"]
    add(eqt, byname["Leggi orarie x(t), y(t)"], "deriva", "c")

    ncur = len(edges)
    notes = ofk("nota")
    gen("incorpora", REL_TARGET["incorpora"] - sum(e["rel"] == "incorpora" for e in edges), ofk("nota", "schema", "mappa", "vista", "lavagna", "svolti"),
        ofk("eq", "grafico", "sim", "formulario", "nota", "disegno"), origin="s")
    # richiede: note → note, più i concetti mancanti (due richieste a testa, quasi tutti)
    for c in [nd for nd in nodes if nd["kind"] == "concetto"]:
        src = wchoice([n for n in notes if n["f"] == c["f"]] or notes)
        add(src, c, "richiede", "w")
    gen("richiede", REL_TARGET["richiede"] - sum(e["rel"] == "richiede" for e in edges), ofk("nota", "esercizio", "sim", "svolti"), notes)
    gen("applica", REL_TARGET["applica"] - sum(e["rel"] == "applica" for e in edges), ofk("esercizio", "svolti", "sim", "nota", "formulario"),
        ofk("eq", "formulario"), computed=COMPUTED["applica"])
    # il resto degli applica calcolati: completa in coda
    short = COMPUTED["applica"] - sum(e["rel"] == "applica" and e["o"] == "c" for e in edges)
    for e in edges:
        if short <= 0:
            break
        if e["rel"] == "applica" and e["o"] == "w":
            e["o"] = "c"
            short -= 1
    # cita: ogni fantasma citato da 1-2 note
    for g in [nd for nd in nodes if nd["kind"] == "fantasma"]:
        for _ in range(2):
            add(wchoice([n for n in notes if n["f"] == g["f"]] or notes), g, "cita", "w")
    gen("cita", REL_TARGET["cita"] - sum(e["rel"] == "cita" for e in edges), ofk("nota", "glossario", "schema", "svolti"), ofk("nota", "glossario"))
    gen("esempio", REL_TARGET["esempio"], ofk("svolti", "sim", "esercizio", "grafico"), notes)
    gen("deriva", REL_TARGET["deriva"] - sum(e["rel"] == "deriva" for e in edges), ofk("eq"), ofk("eq", "nota"), computed=COMPUTED["deriva"] - 1)
    short = COMPUTED["deriva"] - sum(e["rel"] == "deriva" and e["o"] == "c" for e in edges)
    for e in edges:
        if short <= 0:
            break
        if e["rel"] == "deriva" and e["o"] == "w":
            e["o"] = "c"
            short -= 1
    gen("caso", REL_TARGET["caso"], ofk("nota", "eq"), ofk("nota", "eq"))
    gen("vedi", REL_TARGET["vedi"], real, real)
    gen("contraddice", REL_TARGET["contraddice"], ofk("errori"), notes)
    # ogni oggetto ha almeno un collegamento: gli isolati ne ricevono uno naturale, poi si tolgono altrettanti archi
    # dello stesso tipo fra nodi già ben collegati, per restare sui totali del piano
    NAT = dict(eq=("incorpora", "in"), grafico=("incorpora", "in"), sim=("incorpora", "in"), formulario=("incorpora", "in"),
               disegno=("incorpora", "in"), esercizio=("applica", "out"), svolti=("esempio", "out"), schema=("cita", "out"),
               mappa=("cita", "out"), vista=("cita", "out"), lavagna=("cita", "out"), tempo=("cita", "out"), glossario=("cita", "in"),
               errori=("cita", "out"), nota=("richiede", "out"), concetto=("richiede", "in"), fantasma=("cita", "in"))
    fixed = set()
    for nd in nodes:
        if deg[nd["id"]]:
            continue
        rel, side = NAT[nd["kind"]]
        same = [n for n in real if n["f"] == nd["f"] and n["id"] != nd["id"]]
        if rel == "applica":
            pool = [n for n in same if n["kind"] in ("eq", "formulario")] or same
        else:
            pool = [n for n in same if n["kind"] == "nota"] or same
        other = wchoice(pool, nd)
        a, b = (other, nd) if side == "in" else (nd, other)
        if add(a, b, rel, "s" if rel == "incorpora" else "w"):
            fixed.add(len(edges) - 1)
            surplus = [i for i, e in enumerate(edges) if i >= ncur and e["rel"] == rel and i not in fixed and deg[e["a"]] >= 3 and deg[e["b"]] >= 3
                       and e["o"] == edges[-1]["o"]]
            i = rnd.choice(surplus)
            e = edges[i]
            deg[e["a"]] -= 1
            deg[e["b"]] -= 1
            seen.discard((frozenset((e["a"], e["b"])), rel))
            fixed = {j if j < i else j - 1 for j in fixed}
            del edges[i]
    return dict(nodes=nodes, edges=edges, folders=folders, deg=deg, by_id=by_id, rnd=rnd)


# ---------------------------------------------------------------- layout
def radius_of(kind, d):
    if d >= 10:
        return min(14, 11 + (d - 10) * .25)
    if d >= 3:
        return 6 + (min(d, 9) - 3) * (2 / 6)
    return 3.6 + (d - 1) * .8 if d >= 1 else 3.6


def pack(data):
    """Impaginazione a ripiani delle cartelle dentro gli involucri: restituisce box per cartella."""
    folders = data["folders"]
    boxes = {}
    for m, rows in ROWS.items():
        hx, hy, hw, hh = HULLS[m]
        ax, ay, aw, ah = hx + 10, hy + 44, hw - 20, hh - 54
        wt = lambda f: 10 if folders[f]["closed"] else folders[f]["n"]
        tot = sum(sum(wt(f) for f in r) for r in rows)
        gap = 8
        y = ay
        for r in rows:
            rw = sum(wt(f) for f in r)
            rh = (ah - gap * (len(rows) - 1)) * rw / tot
            x = ax
            for f in r:
                w = (aw - gap * (len(r) - 1)) * wt(f) / rw
                boxes[f] = (x, y, w, rh)
                x += w + gap
            y += rh + gap
    return boxes


def layout(data):
    nodes, edges, deg, folders = data["nodes"], data["edges"], data["deg"], data["folders"]
    boxes = pack(data)
    by_id = data["by_id"]
    for nd in nodes:
        nd["r"] = radius_of(nd["kind"], deg[nd["id"]])
        if nd["kind"] in ("concetto", "fantasma"):
            nd["r"] = max(nd["r"], 5.5)
    cent = {f: (b[0] + b[2] / 2, b[1] + b[3] / 2) for f, b in boxes.items()}
    inner = defaultdict(list)
    for e in edges:
        a, b = by_id[e["a"]], by_id[e["b"]]
        if a["f"] == b["f"]:
            inner[a["f"]].append((a["id"], b["id"]))
    for fname, f in folders.items():
        bx, by, bw, bh = boxes[fname]
        members = [nd for nd in nodes if nd["f"] == fname]
        if f["closed"]:
            for nd in members:
                nd["x"], nd["y"] = cent[fname]
            continue
        rnd = random.Random(SEED + f["i"] * 101)
        pad = 7
        x0, y0, x1, y1 = bx + pad, by + 22, bx + bw - pad, by + bh - pad
        P = {nd["id"]: [rnd.uniform(x0, x1), rnd.uniform(y0, y1)] for nd in members}
        # attrazione verso il lato che guarda le cartelle collegate
        pull = defaultdict(lambda: [0.0, 0.0, 0])
        for e in edges:
            a, b = by_id[e["a"]], by_id[e["b"]]
            for s, t in ((a, b), (b, a)):
                if s["f"] == fname and t["f"] != fname:
                    cx, cy = cent[t["f"]]
                    p = pull[s["id"]]
                    p[0] += cx
                    p[1] += cy
                    p[2] += 1
        area = (x1 - x0) * (y1 - y0)
        k = math.sqrt(area / len(members)) * 1.12
        ids = list(P)
        for it in range(320):
            temp = 1.0 - it / 320
            disp = {i: [0.0, 0.0] for i in ids}
            for ai in range(len(ids)):
                for bi in range(ai + 1, len(ids)):
                    ia, ib = ids[ai], ids[bi]
                    dx, dy = P[ia][0] - P[ib][0], P[ia][1] - P[ib][1]
                    d = math.hypot(dx, dy) + .01
                    fr = k * k / d
                    disp[ia][0] += dx / d * fr
                    disp[ia][1] += dy / d * fr
                    disp[ib][0] -= dx / d * fr
                    disp[ib][1] -= dy / d * fr
            for a, b in inner[fname]:
                dx, dy = P[a][0] - P[b][0], P[a][1] - P[b][1]
                d = math.hypot(dx, dy) + .01
                fa = d * d / k
                disp[a][0] -= dx / d * fa
                disp[a][1] -= dy / d * fa
                disp[b][0] += dx / d * fa
                disp[b][1] += dy / d * fa
            for i in ids:
                if i in pull:
                    px, py, c = pull[i]
                    tx, ty = px / c, py / c
                    dx, dy = tx - P[i][0], ty - P[i][1]
                    d = math.hypot(dx, dy) + 1
                    disp[i][0] += dx / d * k * .35
                    disp[i][1] += dy / d * k * .35
                # gravità debole verso il centro del riquadro
                disp[i][0] += ((x0 + x1) / 2 - P[i][0]) * .006
                disp[i][1] += ((y0 + y1) / 2 - P[i][1]) * .006
                dl = math.hypot(*disp[i]) + .01
                step = min(dl, 14 * temp + 1.5)
                P[i][0] += disp[i][0] / dl * step
                P[i][1] += disp[i][1] / dl * step
                r = by_id[i]["r"] + 4
                P[i][0] = min(max(P[i][0], x0 + r), x1 - r)
                P[i][1] = min(max(P[i][1], y0 + r), y1 - r)
        # separazione delle collisioni (raggio + anello di padronanza + respiro)
        for _ in range(140):
            moved = 0
            for ai in range(len(ids)):
                for bi in range(ai + 1, len(ids)):
                    ia, ib = ids[ai], ids[bi]
                    dx, dy = P[ib][0] - P[ia][0], P[ib][1] - P[ia][1]
                    d = math.hypot(dx, dy) + .001
                    need = by_id[ia]["r"] + by_id[ib]["r"] + 8.5
                    if d < need:
                        push = (need - d) / 2 + .01
                        P[ia][0] -= dx / d * push
                        P[ia][1] -= dy / d * push
                        P[ib][0] += dx / d * push
                        P[ib][1] += dy / d * push
                        moved += 1
            for i in ids:
                r = by_id[i]["r"] + 4
                P[i][0] = min(max(P[i][0], x0 + r), x1 - r)
                P[i][1] = min(max(P[i][1], y0 + r), y1 - r)
            if not moved:
                break
        for nd in members:
            nd["x"], nd["y"] = P[nd["id"]]
    return boxes, cent
