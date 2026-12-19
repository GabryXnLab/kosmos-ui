#!/usr/bin/env bash
# Vigilanza mensile delle fonti GPUI (docs/ricognizioni/fonti.toml): scrive docs/ricognizioni/DELTA.md, zero token.
#   scripts/ricognizione/vigila.sh [--fonte NOME] [--rev R] [--out FILE]
# Cron: 0 5 1 * * PATH=$HOME/.local/bin:/usr/local/bin:/usr/bin:/bin $HOME/repos/kosmos/scripts/ricognizione/vigila.sh
set -euo pipefail
export PATH="$HOME/.local/bin:/usr/local/bin:/usr/bin:/bin:$PATH"
exec python3 "$(cd "$(dirname "$0")" && pwd)/vigila.py" "$@"
