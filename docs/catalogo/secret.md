# Kosmos · secret

Generato da `scripts/catalogo.py`: non modificarlo a mano. 2 simboli; indice in [INDICE.md](INDICE.md).

### `wipe_input`

`kosmos::wipe_input` · `crates/kosmos/src/secret.rs`

Svuota un campo segreto appena il valore è stato usato: prima lo sovrascrive, perché il testo tolto può restare nello spazio libero del buffer, poi lo svuota con la sua storia di annullamento. Con [`WipeOnFree`] le copie liberate si azzerano; senza, restano nella memoria libera del processo. Le righe già disegnate si liberano nei fotogrammi dopo. Non emette `InputEvent::Change`.

```rust
pub fn wipe_input(state: &Entity<InputState>, window: &mut Window, cx: &mut App) {
```

### `WipeOnFree`

`kosmos::WipeOnFree` · `crates/kosmos/src/secret.rs`

Allocatore che azzera ogni blocco prima di restituirlo a `A`. Facoltativo, lo sceglie l'eseguibile che tratta segreti:  ```ignore #[global_allocator] static ALLOC: kosmos::WipeOnFree = kosmos::WipeOnFree::SYSTEM; ```  Vale per tutto il processo. Il costo è una scrittura per blocco liberato, più una copia dove un `Vec` che cresce si sarebbe esteso sul posto. Non copre la memoria che non passa dall'allocatore di Rust (librerie C, Wayland, GPU), lo swap, né un segreto ancora in uso.

```rust
pub struct WipeOnFree<A = System>(pub A);
```
