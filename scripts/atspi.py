#!/usr/bin/env python3
"""Albero AccessKit vero letto da un client AT-SPI (P-21): la vetrina su Xvfb con un bus a11y proprio.

    scripts/atspi.py [--pagina campi] [--bin <vetrina>]

Sotto `dbus-run-session` avvia `at-spi-bus-launcher`, accende `org.a11y.Status.IsEnabled` (senza, l'adapter di
accesskit_unix non si registra) e apre la pagina con la rail. Il client parla D-Bus puro (Gio): il binding `Atspi` di
libatspi è troppo vecchio per la cache di accesskit_atspi_common («AddAccessible with unknown signature»), ma serve
solo per i nomi dei ruoli. Esce 1 se un nodo interattivo (bottone, tab, campo, cursore, interruttore) non ha nome o se
mancano i ruoli attesi della pagina campione; 3 se l'app non si registra. Limiti: l'adapter espone i ruoli che GPUI
passa ad AccessKit (nomi e ruoli dei controlli), non i campi `Probe` dell'ispettore; il lettore di schermo vero resta
non provato.
"""
import argparse
import os
import subprocess
import sys
import tempfile
import time
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
INNER = "KOSMOS_ATSPI_INNER"
NAMED = {"push-button", "page-tab", "toggle-button", "entry", "slider", "check-box", "radio-button", "combo-box", "menu-item", "link", "text", "heading", "list-item"}
EXPECT = {"push-button", "page-tab", "toggle-button", "entry", "slider"}  # pagina `campi`


def inner(ap):
    import gi

    gi.require_version("Atspi", "2.0")
    from gi.repository import Atspi, Gio, GLib

    launcher = subprocess.Popen(["/usr/libexec/at-spi-bus-launcher", "--launch-immediately"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(1)
    sb = Gio.bus_get_sync(Gio.BusType.SESSION, None)
    sb.call_sync("org.a11y.Bus", "/org/a11y/bus", "org.freedesktop.DBus.Properties", "Set", GLib.Variant("(ssv)", ("org.a11y.Status", "IsEnabled", GLib.Variant("b", True))), None, 0, 3000, None)
    addr = sb.call_sync("org.a11y.Bus", "/org/a11y/bus", "org.a11y.Bus", "GetAddress", None, None, 0, -1, None).unpack()[0]
    bus = Gio.DBusConnection.new_for_address_sync(addr, Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION, None, None)
    acc = "org.a11y.atspi.Accessible"

    def call(d, p, m):
        return bus.call_sync(d, p, acc, m, None, None, 0, 3000, None).unpack()[0]

    def name(d, p):
        return bus.call_sync(d, p, "org.freedesktop.DBus.Properties", "Get", GLib.Variant("(ss)", (acc, "Name")), None, 0, 3000, None).unpack()[0]

    disp = 120
    while Path(f"/tmp/.X11-unix/X{disp}").exists() or Path(f"/tmp/.X{disp}-lock").exists():
        disp += 1
    xvfb = subprocess.Popen(["Xvfb", f":{disp}", "-nocursor", "-screen", "0", "1280x900x24"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    app = None
    try:
        for _ in range(50):
            if Path(f"/tmp/.X11-unix/X{disp}").exists():
                break
            time.sleep(0.1)
        env = dict(os.environ, DISPLAY=f":{disp}", VK_ICD_FILENAMES="/usr/share/vulkan/icd.d/lvp_icd.json", KOSMOS_WINDOW="1280x900", KOSMOS_PAGE=ap.pagina)
        app = subprocess.Popen([ap.bin], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        root = None
        for _ in range(60):
            for d, p in call("org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root", "GetChildren"):
                try:
                    if name(d, p) == "vetrina":
                        root = (d, p)
                except GLib.Error:
                    pass
            if root:
                break
            time.sleep(0.5)
        if not root:
            print("l'app non si è registrata sul bus a11y entro 30 s")
            return 3
        time.sleep(3)  # il primo albero arriva dopo l'attivazione
        nodes = []

        def walk(d, p, depth):
            role = Atspi.Role(call(d, p, "GetRole")).value_nick
            nodes.append((depth, role, name(d, p)))
            if depth < 40:
                for cd, cp in call(d, p, "GetChildren"):
                    walk(cd, cp, depth + 1)

        walk(*root, 0)
    finally:
        for pr in (app, xvfb, launcher):
            if pr:
                pr.kill()
    roles = Counter(r for _, r, _ in nodes)
    print(f"{len(nodes)} nodi AT-SPI, pagina «{ap.pagina}»: {dict(roles.most_common())}")
    errors = [f"{r} senza nome" for _, r, n in nodes if r in NAMED and not n]
    errors += [f"ruolo atteso assente: {r}" for r in sorted(EXPECT - set(roles))]
    for e in errors:
        print("DIFETTO:", e)
    print(f"{len(errors)} difetti")
    return 1 if errors else 0


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--pagina", default="campi")
    ap.add_argument("--bin", help="binario della vetrina già compilato")
    ap = ap.parse_args()
    if os.environ.get(INNER):
        sys.exit(inner(ap))
    if not ap.bin:
        from albero import build

        tmp = Path(tempfile.mkdtemp(prefix="kosmos-atspi-"))
        ap.bin = str(build(tmp))
    os.environ[INNER] = "1"
    os.execvp("dbus-run-session", ["dbus-run-session", "--", sys.executable, __file__, "--pagina", ap.pagina, "--bin", ap.bin])


if __name__ == "__main__":
    main()
