#!/usr/bin/env python3
"""Tavola di fedeltà (handoff ui-v2 di Athena, M-03): mockup HTML | cattura GPUI | mappa delle differenze.

  scripts/fedelta.py <mockup.html[#schermata]> <cattura.png> -o <tavola.png> [--chiaro] [--soglia 0.2]
  scripts/fedelta.py <prima.png> <dopo.png> -o <tavola.png>      due catture: prima | dopo | differenze (S-02)

Per docs/anteprima.html la schermata si sceglie con l'ancora (#oggi, #studio, #ripasso, #strumenti, #materie,
#profilo) e il tema con --chiaro (altrimenti scuro; imposta data-theme come il pulsante «Tema»). I mockup di
docs/mockup/<app>/ leggono tema e animazioni dall'ancora: senza ancora si passa #fermo o #fermo-chiaro.
Il mockup è reso con Chromium headless alla dimensione della cattura, con la sola finestra `.win` a tutto schermo
(senza la barra di presentazione né la scala 1360×860), come l'app GPUI. Serve la rete (font e icone dal CDN).
La mappa mostra in rosso i pixel con distanza colore > soglia (YIQ normalizzata come pixelmatch, 0..1) su una
cattura sbiadita. Stampa la percentuale di pixel diversi ed esce 0: è un indizio, non un verdetto.
"""
import argparse, os, pathlib, shutil, subprocess, sys, tempfile
from PIL import Image, ImageChops, ImageDraw, ImageFont

CHROMIUM = next((p for p in ("/usr/bin/chromium-browser", "/snap/bin/chromium") if os.path.exists(p)), None)
FULL = ("<style>[hidden]{display:none!important}.topbar{display:none!important}.page{padding:0!important;max-width:none!important;margin:0!important}"
        "html,body{margin:0!important;overflow:hidden!important}"
        ".stage,.stage[data-mode=desktop]{position:static!important;height:auto!important}"
        ".stage[data-mode=desktop] .win{position:fixed!important;inset:0!important;width:100vw!important;"
        "height:100vh!important;transform:none!important;border-radius:0!important;box-shadow:none!important}</style>")


def render(mockup, w, h, chiaro, out):
    path, _, ancora = mockup.partition("#")
    html = open(path, encoding="utf-8").read()
    tema = "light" if chiaro else "dark"
    # la copia sta in una cartella temporanea: <base> riporta i file relativi (css, js) alla cartella del mockup
    base = pathlib.Path(path).resolve().parent.as_uri() + "/"
    html = f"<base href='{base}'><script>document.documentElement.dataset.theme='{tema}'</script>{FULL}" + html
    # Chromium è uno snap: /tmp è privato, legge e scrive solo sotto $HOME (cartella non nascosta).
    tmp = tempfile.mkdtemp(prefix="fedelta-", dir=os.path.expanduser("~"))
    try:
        f = os.path.join(tmp, "m.html")
        open(f, "w", encoding="utf-8").write(html)
        cmd = [CHROMIUM, "--headless", "--disable-gpu", "--no-sandbox", "--hide-scrollbars",
               f"--window-size={w},{h}", "--virtual-time-budget=5000", f"--screenshot={os.path.join(tmp, 'r.png')}",
               f"file://{f}#{ancora or ('oggi' if os.path.basename(path) == 'anteprima.html' else 'fermo-chiaro' if chiaro else 'fermo')}"]
        subprocess.run(cmd, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=60)
        shutil.copy(os.path.join(tmp, "r.png"), out)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def diff_map(a, b, soglia):
    """Ritorna (immagine, percentuale). Distanza YIQ come pixelmatch: delta max = 35215, confronto su delta/35215."""
    a = a.convert("RGB"); b = b.convert("RGB")
    d = ImageChops.difference(a, b)
    # Approssimazione veloce con Pillow: delta YIQ ~ 0.5053*dY² + 0.299*dI² + 0.1957*dQ² sui canali con segno;
    # la calcoliamo pixel per pixel solo sui pixel che differiscono.
    px_a, px_b, px_d = a.load(), b.load(), d.load()
    w, h = a.size
    bbox = d.getbbox()
    out = Image.blend(b, Image.new("RGB", b.size, (128, 128, 128)), 0.6)
    po = out.load(); n = 0
    if bbox:
        for y in range(bbox[1], bbox[3]):
            for x in range(bbox[0], bbox[2]):
                if px_d[x, y] == (0, 0, 0):
                    continue
                r1, g1, b1 = px_a[x, y]; r2, g2, b2 = px_b[x, y]
                dr, dg, db = r1 - r2, g1 - g2, b1 - b2
                y_ = dr * 0.29889531 + dg * 0.58662247 + db * 0.11448223
                i_ = dr * 0.59597799 - dg * 0.27417610 - db * 0.32180189
                q_ = dr * 0.21147017 - dg * 0.52261711 + db * 0.31114694
                delta = 0.5053 * y_ * y_ + 0.299 * i_ * i_ + 0.1957 * q_ * q_
                if delta / 35215 > soglia * soglia:
                    po[x, y] = (255, 40, 40); n += 1
    return out, 100.0 * n / (w * h)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("mockup"); ap.add_argument("cattura")
    ap.add_argument("-o", "--out", required=True)
    ap.add_argument("--chiaro", action="store_true"); ap.add_argument("--soglia", type=float, default=0.2)
    a = ap.parse_args()
    cap = Image.open(a.cattura).convert("RGB"); w, h = cap.size
    png = a.mockup.endswith(".png")
    if png:
        mock = Image.open(a.mockup).convert("RGB")
    else:
        if not CHROMIUM:
            sys.exit("Chromium non trovato (/usr/bin/chromium-browser, /snap/bin/chromium)")
        ref = os.path.splitext(os.path.abspath(a.out))[0] + ".mockup.png"
        render(a.mockup, w, h, a.chiaro, ref)
        mock = Image.open(ref).convert("RGB")
        os.remove(ref)
    if mock.size != cap.size:
        sys.exit(f"dimensioni diverse: mockup {mock.size}, cattura {cap.size}")
    mappa, pct = diff_map(mock, cap, a.soglia)
    try:
        font = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 22)
    except OSError:
        font = ImageFont.load_default()
    band, gap = 40, 12
    tav = Image.new("RGB", (3 * w + 2 * gap, h + band), (24, 24, 28))
    dr = ImageDraw.Draw(tav)
    for i, (img, et) in enumerate(((mock, "prima" if png else "mockup"), (cap, "dopo" if png else "cattura GPUI"), (mappa, f"differenze {pct:.2f}% (> {a.soglia})"))):
        tav.paste(img, (i * (w + gap), band)); dr.text((i * (w + gap) + 10, 8), et, fill=(240, 240, 240), font=font)
    os.makedirs(os.path.dirname(os.path.abspath(a.out)), exist_ok=True)
    tav.save(a.out)
    print(f"{a.out}: {pct:.2f}% pixel diversi (soglia {a.soglia})")


if __name__ == "__main__":
    main()
