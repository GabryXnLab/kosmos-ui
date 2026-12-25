#!/usr/bin/env -S python3 -I
"""Token di Kosmos per il web: dal TOML di `KOSMOS_TOKENS_DUMP` a `kosmos-tokens.css` e `kosmos-tokens.json`.

  scripts/tokens-web.py --out <cartella> [--preset athena|mono|iris]   # genera il dump con la vetrina, poi converte
  scripts/tokens-web.py --out <cartella> --toml <dump.toml>        # converte un dump già scritto

CSS: custom properties `--k-*`; colori in `:root` (chiaro), `:root[data-theme="dark"]` e
`@media (prefers-color-scheme: dark) { :root:not([data-theme="light"]) }`; forma e spazio in px, motion in ms,
tipografia (`--k-type-<ruolo>-*`) e font se il dump li contiene. JSON per i grafici: `series` e `states` per tema,
`colors`, `shape`, `space`, `motion`, `fonts`, `type`.
In testa a ogni file la rev git di Kosmos e lo SHA-256 del contenuto: per il CSS il testo dopo il commento di testa
(prima riga ` */`), per il JSON `JSON.stringify(doc.tokens, null, 2)` (lo stesso testo di `json.dumps(indent=2)`):
chi copia i file vede se sono stantii rigenerandoli o ricalcolando lo SHA. Prova: `python3 scripts/test_tokens_web.py`.
"""
import argparse
import hashlib
import json
import os
import signal
import subprocess
import sys
import tempfile
import time
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
STATES = ("ok", "warn", "err", "info")
CSS_NAME, JSON_NAME = "kosmos-tokens.css", "kosmos-tokens.json"


def file_names(preset: str) -> tuple[str, str]:
    """Il preset `iris` scrive `kosmos-iris.css/.json` (così li cerca Iris), gli altri i nomi comuni."""
    return (f"kosmos-{preset}.css", f"kosmos-{preset}.json") if preset == "iris" else (CSS_NAME, JSON_NAME)


def var(*parts: str) -> str:
    return "--k-" + "-".join(p.replace("_", "-") for p in parts)


def num(v):
    """14.0 → 14: così Python e `JSON.stringify` scrivono lo stesso numero (lo SHA del JSON coincide)."""
    return int(v) if isinstance(v, float) and v.is_integer() else v


def palette(tbl: dict) -> dict:
    return {k: v for k, v in tbl.items() if k != "series"}


def tokens_of(dump: dict) -> dict:
    """Il modello comune ai due file, dal TOML del dump. Le sezioni assenti (dump vecchi senza `type`) restano fuori."""
    t = {"colors": {}, "series": {}, "states": {}}
    for mode in ("light", "dark"):
        pal = dump[mode]
        t["colors"][mode] = palette(pal)
        t["series"][mode] = list(pal["series"])
        # `unknown`: il valore non misurato si disegna fg3 (regola di Kosmos), mai col colore di uno stato.
        t["states"][mode] = {k: pal[k] for k in STATES if k in pal} | {"unknown": pal["fg3"]}
    for sec in ("shape", "space", "motion"):
        t[sec] = {k: num(v) for k, v in dump.get(sec, {}).items()}
    if "fonts" in dump:
        t["fonts"] = dict(dump["fonts"])
    if "type" in dump:
        t["type"] = {role: {k: num(v) for k, v in s.items()} for role, s in dump["type"].items()}
    return t


def css_body(t: dict) -> str:
    def colors(mode: str, ind: str) -> list[str]:
        out = [f"{ind}{var(k)}: {v};" for k, v in t["colors"][mode].items()]
        out += [f"{ind}{var('series', str(i))}: {c};" for i, c in enumerate(t["series"][mode], 1)]
        out += [f"{ind}{var('state', k)}: {v};" for k, v in t["states"][mode].items()]
        return out

    root = ["  color-scheme: light;", *colors("light", "  ")]
    for k, v in t["shape"].items():
        root.append(f"  {var(k)}: {int(v) if isinstance(v, bool) else f'{v}px'};")
    root += [f"  {var('space', k)}: {v}px;" for k, v in t["space"].items()]
    root += [f"  {var('motion', k)}: {v}ms;" for k, v in t["motion"].items()]
    fallback = {"ui": "sans-serif", "mono": "monospace"}
    for k, v in t.get("fonts", {}).items():
        root.append(f"  {var('font', k)}: {json.dumps(v)}, {fallback.get(k, 'sans-serif')};")
    for role, s in t.get("type", {}).items():
        unit = {"size": "px", "line_height": "px", "weight": "", "tracking": "em"}
        root += [f"  {var('type', role, k)}: {v}{unit.get(k, '')};" for k, v in s.items()]
    dark = ["  color-scheme: dark;", *colors("dark", "  ")]
    dark_media = ["    color-scheme: dark;", *colors("dark", "    ")]
    return "\n".join([
        ":root {", *root, "}", "",
        ':root[data-theme="dark"] {', *dark, "}", "",
        "@media (prefers-color-scheme: dark) {", '  :root:not([data-theme="light"]) {', *dark_media, "  }", "}", "",
    ])


def sha(text: str) -> str:
    return hashlib.sha256(text.encode()).hexdigest()


def render(dump: dict, rev: str) -> tuple[str, str]:
    t = tokens_of(dump)
    preset = dump.get("_preset", "")
    body = css_body(t)
    css = (f"/* Token di Kosmos per il web: generato da scripts/tokens-web.py, non modificare a mano.\n"
           f" * kosmos-rev: {rev}\n * preset: {preset}\n * sha256: {sha(body)}\n */\n{body}")
    tok = json.dumps(t, indent=2, ensure_ascii=False)
    meta = {"generator": "kosmos scripts/tokens-web.py", "kosmos_rev": rev, "preset": preset, "sha256": sha(tok)}
    doc = json.dumps({"meta": meta, "tokens": t}, indent=2, ensure_ascii=False) + "\n"
    return css, doc


def preset_name(toml_text: str) -> str:
    """Nome del tema dalla prima riga del dump: `# Token di «Athena» …`."""
    first = toml_text.split("\n", 1)[0]
    return first.split("«", 1)[1].split("»", 1)[0] if "«" in first and "»" in first else ""


def kosmos_rev() -> str:
    try:
        rev = subprocess.run(["git", "-C", str(ROOT), "rev-parse", "HEAD"], capture_output=True, text=True, check=True).stdout.strip()
        dirty = subprocess.run(["git", "-C", str(ROOT), "status", "--porcelain", "--", "crates"], capture_output=True, text=True).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        return "unknown"
    return rev + ("-dirty" if dirty else "")


def generate_dump(preset: str, out: Path) -> None:
    """`KOSMOS_TOKENS_DUMP` con la vetrina (CLAUDE.md §Comandi): touch prima, altrimenti con la target condivisa parte
    il binario di un altro ramo. Senza display gira sotto xvfb-run con lavapipe (come scatta.sh). Sotto Xvfb la vetrina
    scrive il file ma non sempre chiude (cx.quit misurato appeso a CPU piena, 2026-11-24): a file scritto e fermo da
    0,5 s si chiude il suo gruppo di processi."""
    (ROOT / "crates/kosmos/examples/vetrina/main.rs").touch()
    shim = Path.home() / "repos/athena/scripts/agent/bin/cargo"
    cargo = str(shim) if os.access(shim, os.X_OK) else "cargo"
    cmd = [cargo, "run", "-j", "4", "--quiet", "--features", "examples", "--example", "vetrina"]
    env = os.environ | {"KOSMOS_TOKENS_DUMP": str(out), "KOSMOS_THEME": preset}
    if not os.environ.get("DISPLAY") and not os.environ.get("WAYLAND_DISPLAY"):
        cmd = ["xvfb-run", "-a", *cmd]
        lvp = Path("/usr/share/vulkan/icd.d/lvp_icd.json")
        if lvp.exists():
            env["VK_ICD_FILENAMES"] = str(lvp)
    proc = subprocess.Popen(cmd, cwd=ROOT, env=env, start_new_session=True)
    last, deadline = None, time.monotonic() + 1800
    try:
        while proc.poll() is None and time.monotonic() < deadline:
            time.sleep(0.5)
            size = out.stat().st_size if out.exists() else None
            if size and size == last:
                break
            last = size
    finally:
        if proc.poll() is None:
            os.killpg(proc.pid, signal.SIGTERM)
            proc.wait(timeout=30)
    if not out.exists():
        sys.exit(f"tokens-web: la vetrina non ha scritto {out} (uscita {proc.returncode})")


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--out", required=True, type=Path, help="cartella dove scrivere kosmos-tokens.css e .json")
    ap.add_argument("--toml", type=Path, help="dump già scritto da KOSMOS_TOKENS_DUMP (senza: lo genera)")
    ap.add_argument("--preset", default="athena", help="valore di KOSMOS_THEME per la vetrina: athena (default), mono o iris")
    a = ap.parse_args()
    if a.toml:
        text = a.toml.read_text()
    else:
        with tempfile.TemporaryDirectory() as d:
            f = Path(d) / "tokens.toml"
            generate_dump(a.preset, f)
            text = f.read_text()
    dump = tomllib.loads(text)
    dump["_preset"] = preset_name(text)
    css, doc = render(dump, kosmos_rev())
    a.out.mkdir(parents=True, exist_ok=True)
    css_name, json_name = file_names(a.preset)
    (a.out / css_name).write_text(css)
    (a.out / json_name).write_text(doc)
    print(f"tokens-web: {a.out / css_name}, {a.out / json_name} (preset {dump['_preset'] or '?'})")


if __name__ == "__main__":
    main()
