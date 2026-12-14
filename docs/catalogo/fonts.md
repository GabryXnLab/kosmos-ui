# Kosmos · fonts

Generato da `scripts/catalogo.py`: non modificarlo a mano. 1 simboli; indice in [INDICE.md](INDICE.md).

### `register_fonts`

`kosmos::register_fonts` · `crates/kosmos/src/fonts.rs`

Registra Geist, Geist Mono e il corsivo STIX Two presso GPUI; da chiamare una volta all'avvio, prima di [`crate::install`]. Un errore non blocca l'app (si ripiega sul font di sistema): lo scrive su stderr.

```rust
pub fn register_fonts(cx: &mut App) {
```
