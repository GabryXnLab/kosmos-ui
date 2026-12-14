# Kosmos · input_insert

Generato da `scripts/catalogo.py`: non modificarlo a mano. 1 simboli; indice in [INDICE.md](INDICE.md).

### `input_insert`

`kosmos::input_insert` · `crates/kosmos/src/input_insert.rs`

Inserisce `text` al posto della selezione (o al cursore se vuota: `insert` della libreria ignora la selezione) di un campo e porta il cursore a `cursor_offset` byte dall'inizio del testo inserito: `("sqrt()", 5)` lascia il cursore dentro le parentesi. Non cambia il focus: chi chiama decide se rendergli `focus()`.

```rust
pub fn input_insert<M: InputModeKind>(state: &mut InputBaseState<M>, text: impl Into<SharedString>, cursor_offset: usize, window: &mut Window, cx: &mut Context<InputBaseState<M>>) {
```
