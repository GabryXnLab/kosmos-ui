#!/usr/bin/env bash
# Resa su GLES 3.0 senza storage buffer né compute (GPU tipo Adreno 306), simulata con llvmpipe e Vulkan nascosto:
# ogni pagina chiesta deve aprirsi sul backend GL ed essere uguale, entro la soglia, alla stessa cattura su lavapipe.
#   scripts/gles30.sh [--soglia N] [pagina …]     (nomi di KOSMOS_PAGE; predefinite sotto; soglia in % di pixel, 1)
# Esce 1 su pagina che non si apre, backend diverso da Gl, contesto con SSBO o compute, differenza oltre la soglia.
set -uo pipefail
cd "$(dirname "$0")/.."
soglia=1
[ "${1:-}" = --soglia ] && { soglia=$2; shift 2; }
pagine=("$@"); [ ${#pagine[@]} -gt 0 ] || pagine=(elementi grafici dati movimento)
out=${TMPDIR:-/tmp}/kosmos-gles30; mkdir -p "$out"
est="-GL_ARB_shader_storage_buffer_object -GL_ARB_compute_shader -GL_ARB_shader_image_load_store"
gles=(VK_ICD_FILENAMES=/dev/null VK_DRIVER_FILES=/dev/null LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe
      MESA_GLES_VERSION_OVERRIDE=3.0 MESA_GL_VERSION_OVERRIDE=3.1 "MESA_EXTENSION_OVERRIDE=$est")
rc=0
versione=$(env "${gles[@]}" python3 scripts/gles_versione.py) || { echo "✗ $versione"; exit 1; }
[[ $versione == "OpenGL ES 3.0"* ]] || { echo "✗ il contesto simulato è «$versione», non GLES 3.0"; exit 1; }
for p in "${pagine[@]}"; do
  a=$out/$p-vulkan.png; b=$out/$p-gles.png; log=$out/$p.log; rm -f "$a" "$b"
  comuni=(KOSMOS_PAGE="$p" KOSMOS_REDUCED_MOTION=1)
  scripts/scatta.sh galleria "${comuni[@]}" -o "$a" >"$log" 2>&1 || { echo "✗ $p: cattura di riferimento ($log)"; rc=1; continue; }
  scripts/scatta.sh galleria "${comuni[@]}" KOSMOS_LOG=1 "${gles[@]}" -o "$b" >"$log" 2>&1 || { echo "✗ $p: non si apre su GLES 3.0 ($log)"; rc=1; continue; }
  grep -q 'Selected GPU adapter: .*(Gl)' "$b.log" || { echo "✗ $p: backend GL non dimostrato ($b.log)"; rc=1; continue; }
  python3 - "$a" "$b" "$soglia" "$p" <<'PY' || rc=1
import sys
from PIL import Image, ImageChops
a, b = (Image.open(f).convert("RGB") for f in sys.argv[1:3])
if a.size != b.size: sys.exit(f"✗ {sys.argv[4]}: misure diverse {a.size} {b.size}")
d = ImageChops.difference(a, b).convert("L").point(lambda v: 255 if v > 12 else 0)
pc = 100 * d.histogram()[255] / (a.size[0] * a.size[1])
colori = len(b.getcolors(1 << 24))
if colori < 20: sys.exit(f"✗ {sys.argv[4]}: immagine vuota ({colori} colori)")
if pc > float(sys.argv[3]): sys.exit(f"✗ {sys.argv[4]}: {pc:.2f}% di pixel diversi")
print(f"✓ {sys.argv[4]}: {pc:.2f}% di pixel diversi")
PY
done
exit $rc
