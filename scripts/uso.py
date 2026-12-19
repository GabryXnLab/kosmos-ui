#!/usr/bin/env python3
"""Misura l'uso di Kosmos dai transcript di Claude Code (metodo di docs/analisi-2026-11-24/riuso-token.md §2).

Uso:
  scripts/uso.py --app athena|riftgate|kosmos --da AAAA-MM-GG [--a AAAA-MM-GG] [--etichetta TESTO] [--stampa]

Finestra: dalle 00:00 di --da alle 24:00 di --a (default = --da), ora locale. Transcript (sessioni, worktree e subagenti):
  athena   ~/.claude/projects/-home-ubuntu-repos--new-project-*   (il vecchio nome del repo)
  riftgate ~/.claude/projects/-home-ubuntu-repos-Riftgate*
  kosmos   ~/.claude/projects/-home-ubuntu-repos-kosmos*

Colonne (ogni tool_use Bash conta una volta per id; un comando si divide su | ; && || e a capo, e si guarda la prima
parola di ogni segmento):
  rg    comandi con un segmento rg/grep e «kosmos» ovunque nel comando, senza CATALOGO; cat: gli stessi con CATALOGO
  sed   comandi che citano «kosmos» e iniziano (tolto un `cd X &&`) con sed o head, senza CATALOGO: la lettura a fette
        di un sorgente (cat escluso: 56 comandi il 2026-11-23 in Athena, con cat si arriva a 153 invece dei 100 di §2)
  sorg  (nella cella rg) quelli con l'uscita dichiarata KOSMOS_SORGENTE=1 (hook delle app, A-11): sorgente letto apposta
  api   comandi con `scripts/api.sh` di Kosmos (non `scripts/agent/api.sh` di Athena)
  cargo comandi con `cargo`; falliti = il risultato è un errore (is_error) o contiene «error[E» / «could not compile»
  E0599/E0425  blocchi `error[E0599]`/`error[E0425]` negli output; tra parentesi i comandi cargo che ne contengono
  chiamate / senza_attese  tutti i tool_use per id, e quelli che non sono di sola attesa (sleep, until/while pgrep,
        script attendi, Monitor, TaskOutput): il numero di chiamate che conta per il «dopo ~15 chiamate» dei brief
  $rel  costo relativo: prezzi per M di token (opus 5/25, sonnet 3/15, haiku 1/5, fable 10/50; scrittura cache ×1,25,
        lettura ×0,1), message.id contato una volta col massimo dei valori ripetuti
Scrive una riga nella tabella `### Uso` di docs/MISURE.md (la crea se manca) salvo --stampa.
"""
import argparse
import datetime
import glob
import json
import re
import sys
from pathlib import Path

KOSMOS = Path(__file__).resolve().parent.parent
PROJ = Path.home() / ".claude" / "projects"
CARTELLE = {
    "athena": "-home-ubuntu-repos--new-project-*",
    "riftgate": "-home-ubuntu-repos-Riftgate*",
    "kosmos": "-home-ubuntu-repos-kosmos*",
}
PREZZI = {"opus": (5, 25), "sonnet": (3, 15), "haiku": (1, 5), "fable": (10, 50)}
SPLIT = re.compile(r"\|\||&&|[|;\n]")
CD = re.compile(r"^\s*cd\s+\S+\s*(&&|;)\s*")
API_KOSMOS = re.compile(r"(?<!agent/)scripts/api\.sh")
BLOCCO = re.compile(r"error\[(E0599|E0425)\]")
ATTESA = re.compile(r"^(sleep|until|while|attendi\S*)$")
FILTRI = ("tail", "head", "cat", "echo", "grep", "wc")
SOLO_ATTESA = ("Monitor", "TaskOutput")


def e_attesa(nome: str, inp: dict) -> bool:
    """Chiamata di sola attesa (di cargo o di un processo): Monitor/TaskOutput, o un Bash i cui segmenti sono
    tutti `sleep`, `until`/`while` (poll di pgrep) o lo script `attendi`."""
    if nome in SOLO_ATTESA:
        return True
    if nome != "Bash":
        return False
    cmd = re.sub(CD, "", inp.get("command", ""))
    segs = [s for s in SPLIT.split(cmd) if s.strip()]
    if not segs:
        return False
    # `attendi.sh …; tail -5 log`: il filtro dell'esito non toglie alla chiamata il suo essere un'attesa
    con_attesa = any(prima_parola(s).startswith("attendi") for s in segs)
    return all(ATTESA.match(prima_parola(s)) or re.match(r"\s*(do|done|fi)\b", s) or "pgrep" in s
               or (con_attesa and prima_parola(s) in FILTRI) for s in segs)


def prima_parola(seg: str) -> str:
    seg = re.sub(r"^(\w+=\S+\s+)*", "", seg.strip())
    w = seg.split(None, 1)
    return w[0].rsplit("/", 1)[-1] if w else ""


def testo(contenuto) -> str:
    if isinstance(contenuto, list):
        return "\n".join(b.get("text", "") for b in contenuto if isinstance(b, dict))
    return contenuto if isinstance(contenuto, str) else ""


def prezzo(modello: str):
    for k, v in PREZZI.items():
        if k in modello:
            return v
    return (3, 15)


def misura(app: str, da: datetime.date, a: datetime.date) -> dict:
    lo = datetime.datetime.combine(da, datetime.time()).astimezone()
    hi = datetime.datetime.combine(a + datetime.timedelta(days=1), datetime.time()).astimezone()
    r = dict(rg=0, cat=0, sorg=0, sed=0, api=0, cargo=0, falliti=0, e0599=0, e0425=0, cmd_kosmos=0, chiamate=0, senza_attese=0, cost=0.0, sessioni=set())
    visti, usi = set(), {}
    msg = {}
    for cart in glob.glob(str(PROJ / CARTELLE[app])):
        for f in glob.glob(cart + "/**/*.jsonl", recursive=True):
            for riga in open(f, errors="replace"):
                try:
                    o = json.loads(riga)
                except ValueError:
                    continue
                ts = o.get("timestamp")
                if not ts or o.get("type") not in ("assistant", "user"):
                    continue
                t = datetime.datetime.fromisoformat(ts.replace("Z", "+00:00"))
                if not lo <= t < hi:
                    continue
                m = o.get("message") or {}
                blocchi = m.get("content")
                if not isinstance(blocchi, list):
                    continue
                if o["type"] == "assistant":
                    r["sessioni"].add(o.get("sessionId"))
                    u = m.get("usage")
                    if u and m.get("id"):
                        cur = msg.get(m["id"], (m.get("model", ""), 0, 0, 0))
                        v = (m.get("model", ""), u.get("output_tokens", 0), u.get("cache_creation_input_tokens", 0),
                             u.get("cache_read_input_tokens", 0) + u.get("input_tokens", 0))
                        msg[m["id"]] = (v[0],) + tuple(max(x, y) for x, y in zip(v[1:], cur[1:]))
                    for b in blocchi:
                        if not (isinstance(b, dict) and b.get("type") == "tool_use") or b["id"] in visti:
                            continue
                        visti.add(b["id"])
                        r["chiamate"] += 1
                        r["senza_attese"] += not e_attesa(b.get("name"), b.get("input") or {})
                        if b.get("name") != "Bash":
                            continue
                        cmd = b["input"].get("command", "")
                        segs = [(prima_parola(s), s) for s in SPLIT.split(cmd)]
                        kosmos, cat = "kosmos" in cmd.lower(), "CATALOGO" in cmd
                        cerca = any(w in ("rg", "grep") for w, _ in segs)
                        r["rg"] += kosmos and not cat and cerca
                        r["cat"] += kosmos and cat and cerca
                        r["sed"] += kosmos and not cat and prima_parola(re.sub(CD, "", cmd).split("\n")[0]) in ("sed", "head")
                        r["sorg"] += "KOSMOS_SORGENTE=1" in cmd and cerca
                        r["api"] += any(API_KOSMOS.search(s) and w != "echo" for w, s in segs)
                        if "cargo" in cmd:
                            usi[b["id"]] = True
                else:
                    for b in blocchi:
                        if isinstance(b, dict) and b.get("type") == "tool_result" and b.get("tool_use_id") in usi \
                                and usi[b["tool_use_id"]] is True:
                            usi[b["tool_use_id"]] = (bool(b.get("is_error")), testo(b.get("content")))
    for v in usi.values():
        if v is True:
            continue
        r["cargo"] += 1
        err, out = v
        r["falliti"] += err or "error[E" in out or "could not compile" in out
        blocchi = [b for b in re.split(r"\n(?=error)", out) if BLOCCO.match(b)]
        r["e0599"] += sum("E0599" in b[:12] for b in blocchi)
        r["e0425"] += sum("E0425" in b[:12] for b in blocchi)
        r["cmd_kosmos"] += bool(blocchi)
    for modello, out, cw, cr in msg.values():
        pi, po = prezzo(modello)
        r["cost"] += (out * po + cw * pi * 1.25 + cr * pi * 0.1) / 1e6
    r["sessioni"] = len({s for s in r["sessioni"] if s})
    return r


INTESTA = """### Uso

Misurato da `scripts/uso.py` dai transcript (metodo: `docs/analisi-2026-11-24/riuso-token.md` §2). Una riga per app e
finestra. **rg / sed** comandi `rg|grep` e `sed|head` che citano Kosmos (+ quelli sul catalogo); **api.sh** usi di
`scripts/api.sh` di Kosmos; **cargo** comandi (falliti); **E0599/E0425** blocchi di errore (tra parentesi i comandi che ne contengono);
**$ rel.** costo relativo (opus 5/25, sonnet 3/15, haiku 1/5, fable 10/50; il dato è relativo, non una fattura).

| data | app | finestra | sessioni | rg (+cat.) | sed | api.sh | cargo (falliti) | E0599/E0425 (comandi) | $ rel. | nota |
|---|---|---|---|---|---|---|---|---|---|---|
"""


def riga(oggi, app, da, a, r, nota):
    fin = str(da) if da == a else f"{da} … {a}"
    return (f"| {oggi} | {app} | {fin} | {r['sessioni']} | {r['rg']} (+{r['cat']}; sorg {r['sorg']}) | {r['sed']} | {r['api']} | "
            f"{r['cargo']} ({r['falliti']}) | {r['e0599']}/{r['e0425']} ({r['cmd_kosmos']}) | {r['cost']:.0f} | {nota} |")


def scrivi(rg: str):
    f = KOSMOS / "docs" / "MISURE.md"
    t = f.read_text()
    if "\n### Uso\n" not in t:
        # prima di `## KPI`, così la sezione resta fuori dalla tabella dei KPI
        pos = t.find("\n## KPI\n")
        blocco = "\n" + INTESTA + rg + "\n"
        t = t[:pos] + blocco + t[pos:] if pos >= 0 else t.rstrip("\n") + "\n" + blocco
    else:
        head, tail = t.split("\n### Uso\n", 1)
        lines = tail.split("\n")
        last = next(i for i, l in enumerate(lines) if l.startswith("|---"))
        while last + 1 < len(lines) and lines[last + 1].startswith("| "):
            last += 1
        lines.insert(last + 1, rg)
        t = head + "\n### Uso\n" + "\n".join(lines)
    f.write_text(t)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--app", required=True, choices=CARTELLE)
    ap.add_argument("--da", required=True)
    ap.add_argument("--a")
    ap.add_argument("--etichetta", default="")
    ap.add_argument("--stampa", action="store_true")
    o = ap.parse_args()
    da = datetime.date.fromisoformat(o.da)
    a = datetime.date.fromisoformat(o.a) if o.a else da
    r = misura(o.app, da, a)
    rg = riga(datetime.date.today().isoformat(), o.app, da, a, r, o.etichetta)
    print(rg)
    if not o.stampa:
        scrivi(rg)


if __name__ == "__main__":
    main()
