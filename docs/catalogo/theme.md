# Kosmos · theme

Generato da `scripts/catalogo.py`: non modificarlo a mano. 7 simboli; indice in [INDICE.md](INDICE.md).

### `install`

`kosmos::install` · `crates/kosmos/src/theme.rs`

Da chiamare una volta dopo `gpui_kit::init`: fissa tema e aspetto e allinea gpui-component.

```rust
pub fn install(theme: Theme, dark: bool, cx: &mut App) {
```

### `install_tokens`

`kosmos::install_tokens` · `crates/kosmos/src/theme.rs`

Come [`install`] ma senza toccare il tema di gpui-component: per le app che lo impostano da sé (Riftgate, `theme::apply`). `set_dark` allora cambia solo il global e ridisegna.

```rust
pub fn install_tokens(theme: Theme, dark: bool, cx: &mut App) {
```

### `Kosmos`

`kosmos::Kosmos` · `crates/kosmos/src/theme.rs`

Stato globale: un solo tema per processo, aspetto commutabile a caldo.

```rust
pub struct Kosmos {
    pub theme: Theme,
    pub dark: bool,
    pub high_contrast: bool,
    pub text_scale: f32,
}  // campi non pub omessi
    pub fn get(cx: &App) -> &Kosmos {
    pub fn palette(&self) -> &Palette {
```

### `set_accessibility`

`kosmos::set_accessibility` · `crates/kosmos/src/theme.rs`

Alto contrasto e scala del testo (1 = invariata) a caldo: rideriva il tema dal `base` dell'app e ridisegna tutto.

```rust
pub fn set_accessibility(high_contrast: bool, text_scale: f32, cx: &mut App) {
```

### `set_dark`

`kosmos::set_dark` · `crates/kosmos/src/theme.rs`

Cambia aspetto a caldo e ridisegna la finestra.

```rust
pub fn set_dark(dark: bool, window: &mut Window, cx: &mut App) {
```

### `Theme`

`kosmos::Theme` · `crates/kosmos/src/theme.rs`

L'identità visiva di un'app: stessi componenti, token suoi.

```rust
pub struct Theme {
    pub name: &'static str,
    pub light: Palette,
    pub dark: Palette,
    pub shape: Shape,
    pub space: Space,
    pub motion: Motion,
    pub fonts: Fonts,
    pub type_scale: TypeScale,
    pub controls: Controls,
}  // campi non pub omessi
    // Il tema di Athena: `kosmos::presets::athena()`.
    pub fn athena() -> Self {
    pub fn palette(&self, dark: bool) -> &Palette {
```

### `window_size`

`kosmos::window_size` · `crates/kosmos/src/theme.rs`

Dimensione della finestra principale: `KOSMOS_WINDOW=<L>x<A>` (cattura di `scripts/scatta.sh`, prova delle larghezze) o `default`.

```rust
pub fn window_size(default: Size<Pixels>) -> Size<Pixels> {
```
