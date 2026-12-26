# Kosmos · theme

Generato da `scripts/catalogo.py`: non modificarlo a mano. 13 simboli; indice in [INDICE.md](INDICE.md).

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
    pub profile: RenderProfile,
}  // campi non pub omessi
    pub fn get(cx: &App) -> &Kosmos {
    pub fn palette(&self) -> &Palette {
```

### `replace_theme`

`kosmos::replace_theme` · `crates/kosmos/src/theme.rs`

Sostituisce il tema dell'app a caldo e ridisegna tutte le finestre una volta: aspetto chiaro/scuro, segui-sistema, accento seguito, alto contrasto, scala del testo e profilo restano quelli in uso. I colori cambiano di colpo, salvo [`set_theme_fade`].

```rust
pub fn replace_theme(theme: Theme, cx: &mut App) {
```

### `set_accent`

`kosmos::set_accent` · `crates/kosmos/src/theme.rs`

Accento a caldo, scelto dall'utente nell'app o nel sistema; `None` torna a quello del tema. Qualunque tinta va bene: se ne sposta la luminosità finché si legge ([`Theme::with_accent`]), anche con l'alto contrasto e in qualunque ordine rispetto a tema, aspetto, contrasto e scala. Con [`crate::SystemOptions::follow_accent`] quello del sistema torna a ogni cambio delle sue preferenze.

```rust
pub fn set_accent(accent: Option<Hsla>, cx: &mut App) {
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

### `set_render_profile`

`kosmos::set_render_profile` · `crates/kosmos/src/theme.rs`

Profilo di resa a caldo (l'app lo sceglie all'avvio): aspetto, accento, contrasto e scala restano.

```rust
pub fn set_render_profile(profile: RenderProfile, cx: &mut App) {
```

### `set_theme_fade`

`kosmos::set_theme_fade` · `crates/kosmos/src/theme.rs`

Facoltativo, spento di default: i cambi del tema effettivo (tema, accento, contrasto) sfumano i colori in `Motion::slow` invece di scattare; mai in [`RenderProfile::Lite`] né con il movimento ridotto. Il passaggio chiaro/scuro ([`set_dark`]) non ricava un tema nuovo e resta secco. Due limiti: i passi vengono da un timer, non dal vsync, e a metà transizione il contrasto non è garantito.

```rust
pub fn set_theme_fade(on: bool, cx: &mut App) {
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

### `ThemeRecipe`

`kosmos::ThemeRecipe` · `crates/kosmos/src/theme/derive.rs`

Un tema senza decine di colori scritti a mano: neutri da tinta e croma, accento, e la forma di un tema esistente.

```rust
pub struct ThemeRecipe {
    pub name: &'static str,
    pub neutral_hue: f32,
    pub neutral_chroma: f32,
    pub accent: Hsla,
    pub form: Theme,
}  // campi non pub omessi
    // Il tema completo, chiaro e scuro, con testi e stati ≥ 4,5:1 sui livelli.
    pub fn theme(&self) -> Theme {
```

### `ThemeScope`

`kosmos::ThemeScope` · `crates/kosmos/src/theme/scope.rs`

I componenti Kosmos dentro il figlio si disegnano con il tema, l'accento o l'aspetto dati; contrasto, scala del testo e profilo restano quelli in uso.  Non raggiunge ciò che è fuori dalla disposizione del figlio: overlay differiti (popover, tooltip), viste in cache, i widget di gpui-component (hanno il loro tema) e i valori che l'app legge da `Kosmos::get` mentre compone, prima di passare il figlio. Un'app che osserva il global `Kosmos` sarebbe avvisata a ogni fotogramma.

```rust
pub struct ThemeScope {
}  // campi non pub omessi
    pub fn new(child: impl IntoElement) -> Self {
    pub fn theme(mut self, theme: Theme) -> Self {
    pub fn accent(mut self, accent: Hsla) -> Self {
    pub fn dark(mut self, dark: bool) -> Self {
```

### `window_size`

`kosmos::window_size` · `crates/kosmos/src/theme.rs`

Dimensione della finestra principale: `KOSMOS_WINDOW=<L>x<A>` (cattura di `scripts/scatta.sh`, prova delle larghezze) o `default`.

```rust
pub fn window_size(default: Size<Pixels>) -> Size<Pixels> {
```
