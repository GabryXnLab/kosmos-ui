# Kosmos · system

Generato da `scripts/catalogo.py`: non modificarlo a mano. 4 simboli; indice in [INDICE.md](INDICE.md).

### `follow_window_appearance`

`kosmos::follow_window_appearance` · `crates/kosmos/src/system.rs`

Da chiamare una volta per finestra, dopo `open_window`: ne segue i cambi di chiaro/scuro del sistema. GPUI ha un solo osservatore per finestra e nessun gancio alla sua creazione, quindi questa riga non si può mettere in `install_system`. Allinea subito l'aspetto, utile se la finestra nasce con un aspetto diverso da quello globale.

```rust
pub fn follow_window_appearance(window: &mut Window, cx: &mut App) {
```

### `install_system`

`kosmos::install_system` · `crates/kosmos/src/system.rs`

Una sola chiamata d'installazione: tema, aspetto iniziale del sistema (i cambi a caldo: [`follow_window_appearance`]), movimento ridotto, alto contrasto, scala del testo e accento. Ciò che `options` forza non viene più riletto dal sistema.

```rust
pub fn install_system(base: Theme, options: SystemOptions, cx: &mut App) {
```

### `SystemOptions`

`kosmos::SystemOptions` · `crates/kosmos/src/system.rs`

Quanto seguire il sistema. `None` = segue; `Some(v)` = l'app forza il valore e il sistema non conta.

```rust
pub struct SystemOptions {
    pub dark: Option<bool>,
    pub reduce_motion: Option<bool>,
    pub high_contrast: Option<bool>,
    pub text_scale: Option<f32>,
    pub follow_accent: bool,
}  // campi non pub omessi
```

### `SystemPrefs`

`kosmos::SystemPrefs` · `crates/kosmos/src/system.rs`

Preferenze lette dal sistema in un istante.

```rust
pub struct SystemPrefs {
    pub reduce_motion: bool,
    pub high_contrast: bool,
    pub text_scale: f32,
    pub accent: Option<Hsla>,
}  // campi non pub omessi
```
