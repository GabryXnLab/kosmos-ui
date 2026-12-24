#!/usr/bin/env python3
"""Stato di Kosmos nelle app di docs/PIANO.md §Adozione continua.

Uso: scripts/app.py

Per ogni app una riga: versione dichiarata nel Cargo.toml (tag o rev), rev nel Cargo.lock e commit di ritardo rispetto
all'ultimo tag v2.* di questo repo. Legge i checkout in ~/repos così come sono (il ramo è stampato); sola lettura.
Esce 1 se un'app non è sull'ultimo tag (dichiarazione e lock), o non è verificabile (assente, illeggibile), senza una
deroga valida.

Deroga: una riga in docs/PIANO.md, sotto il titolo §Adozione:

  - deroga: <App> | <scadenza> | <motivo>

<App> è il nome stampato dallo script. <scadenza> è una data AAAA-MM-GG (vale fino a quel giorno compreso) oppure un
tag v2.* (vale finché l'ultimo tag è precedente: quando quel tag esiste è scaduta). Il motivo è obbligatorio. Una riga
`- deroga:` che non rispetta il formato fa uscire 1.
"""
import datetime
import re
import subprocess
import sys
import tomllib
from pathlib import Path

KOSMOS = Path(__file__).resolve().parent.parent
REPOS = Path.home() / "repos"
# nome -> (repo, manifest relativo al repo); il Cargo.lock è accanto al manifest
APPS = {
    "Athena": ("athena", "Cargo.toml"),
    "Riftgate": ("Riftgate", "desktop-native/Cargo.toml"),
    "Iris": ("iris", "desktop/Cargo.toml"),
}


def git(repo: Path, *args: str) -> str:
    return subprocess.run(["git", "-C", str(repo), *args], capture_output=True, text=True, check=True).stdout.strip()


def tag_ordinati() -> list[str]:
    """Tag v2.* dal più vecchio al più nuovo; le pre-release precedono la versione finale."""
    suffissi = [a for s in ("-alpha", "-beta", "-rc") for a in ("-c", f"versionsort.suffix={s}")]
    return git(KOSMOS, *suffissi, "tag", "-l", "v2.*", "--sort=v:refname").split()


def dichiarazione(toml: dict) -> dict | None:
    """La voce `kosmos` con `git`, in qualunque tabella di dipendenze."""
    for chiave, valore in toml.items():
        if isinstance(valore, dict):
            if chiave == "kosmos" and "git" in valore:
                return valore
            trovata = dichiarazione(valore)
            if trovata:
                return trovata
    return None


def deroghe(piano: str, ultimo: str, tags: list[str], oggi: datetime.date) -> tuple[dict, list[str]]:
    """{app: (valida, scadenza, motivo)} e le righe di deroga malformate. Una valida prevale su una scaduta."""
    esito, errori, dentro = {}, [], False
    for riga in piano.splitlines():
        if riga.startswith("#"):
            dentro = "Adozione" in riga
        if not dentro or not riga.startswith("- deroga:"):
            continue
        campi = [c.strip() for c in riga.removeprefix("- deroga:").split("|", 2)]
        if len(campi) != 3 or campi[0] not in APPS or not campi[2]:
            errori.append(riga)
            continue
        app, scadenza, motivo = campi
        if re.fullmatch(r"v2\.[0-9A-Za-z.-]+", scadenza):
            # un tag non ancora creato è nel futuro
            valida = scadenza not in tags or tags.index(scadenza) > tags.index(ultimo)
        else:
            try:
                valida = oggi <= datetime.date.fromisoformat(scadenza)
            except ValueError:
                errori.append(riga)
                continue
        if app not in esito or valida:
            esito[app] = (valida, scadenza, motivo)
    return esito, errori


def stato(repo: Path, manifest: str, ultimo: str, commit_tag: str) -> tuple[bool, str]:
    percorso = repo / manifest
    if not percorso.is_file():
        return False, f"assente ({manifest} non c'è)"
    try:
        ramo = git(repo, "branch", "--show-current") or "HEAD staccata"
        dep = dichiarazione(tomllib.loads(percorso.read_text()))
        if dep is None:
            return False, f"ramo {ramo} · nessuna dipendenza git `kosmos` in {manifest}"
        versione = next((f"{k} {dep[k]}" for k in ("tag", "rev", "branch") if k in dep), "senza tag né rev")
        lock = tomllib.loads(percorso.with_name("Cargo.lock").read_text())
    except (OSError, tomllib.TOMLDecodeError, subprocess.CalledProcessError) as e:
        return False, f"illeggibile ({e})"
    shas = sorted({p.get("source", "").rpartition("#")[2] for p in lock.get("package", []) if p["name"] == "kosmos"} - {""})
    if len(shas) != 1:
        return False, f"ramo {ramo} · dichiara {versione} · lock: {len(shas)} rev di kosmos"
    sha = shas[0]
    try:
        ritardo = git(KOSMOS, "rev-list", "--count", f"{sha}..{commit_tag}")
    except subprocess.CalledProcessError:
        ritardo = "?"  # commit che questo repo non ha
    dichiarata_ok = dep.get("tag") == ultimo or ("rev" in dep and commit_tag.startswith(dep["rev"]))
    return dichiarata_ok and sha == commit_tag, f"ramo {ramo} · dichiara {versione} · lock {sha[:8]} · ritardo {ritardo}"


def main() -> int:
    tags = tag_ordinati()
    if not tags:
        print("✗ nessun tag v2.* in questo repo")
        return 1
    ultimo = tags[-1]
    commit_tag = git(KOSMOS, "rev-parse", f"{ultimo}^{{commit}}")
    piano = (KOSMOS / "docs/PIANO.md").read_text()
    in_deroga, errori = deroghe(piano, ultimo, tags, datetime.date.today())
    print(f"ultimo tag: {ultimo} ({commit_tag[:8]})")
    rosso = bool(errori)
    for app, (cartella, manifest) in APPS.items():
        a_posto, testo = stato(REPOS / cartella, manifest, ultimo, commit_tag)
        segno, coda = "✓", ""
        if not a_posto:
            valida, scadenza, motivo = in_deroga.get(app, (False, None, None))
            segno = "~" if valida else "✗"
            if scadenza:
                coda = f" · deroga {'fino a' if valida else 'SCADUTA'} {scadenza}: {motivo}"
            rosso = rosso or not valida
        print(f"{segno} {app:<9} {testo}{coda}")
    for riga in errori:
        print(f"✗ deroga malformata: {riga}")
    return int(rosso)


if __name__ == "__main__":
    sys.exit(main())
