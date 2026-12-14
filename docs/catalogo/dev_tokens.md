# Kosmos · dev_tokens

Generato da `scripts/catalogo.py`: non modificarlo a mano. 3 simboli; indice in [INDICE.md](INDICE.md).

### `apply`

`kosmos::dev_tokens::apply` · `crates/kosmos/src/dev_tokens.rs`

Sovrascrive i campi presenti in `src` (TOML nel formato di [`dump`]) e lascia gli altri.

```rust
pub fn apply(theme: &mut Theme, src: &str) -> Result<(), String> {
```

### `dump`

`kosmos::dev_tokens::dump` · `crates/kosmos/src/dev_tokens.rs`

Il tema come TOML, con i valori veri (punto di partenza del file da modificare).

```rust
pub fn dump(theme: &Theme) -> String {
```

### `watch_from_env`

`kosmos::dev_tokens::watch_from_env` · `crates/kosmos/src/dev_tokens.rs`

Da chiamare dopo `install`. `KOSMOS_TOKENS_DUMP` scrive il preset e chiude; `KOSMOS_TOKENS` crea il file se manca, lo applica e poi ne controlla la data ogni 500 ms. Senza variabili non fa nulla.

```rust
pub fn watch_from_env(cx: &mut App) {
```
