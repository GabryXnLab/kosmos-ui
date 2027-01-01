# Kosmos · guard

Generato da `scripts/catalogo.py`: non modificarlo a mano. 10 simboli; indice in [INDICE.md](INDICE.md).

### `count`

`kosmos::guard::count` · `crates/kosmos/src/guard/rules.rs`

Occorrenze della regola `id` in un sorgente (le stesse che il cricchetto conta per file).

```rust
pub fn count(id: &str, text: &str) -> u32 {
```

### `Guard`

`kosmos::guard::Guard` · `crates/kosmos/src/guard/mod.rs`

```rust
pub struct Guard {
}  // campi non pub omessi
    // `root`: la radice del pacchetto dell'app (`env!("CARGO_MANIFEST_DIR")`).
    pub fn new(root: impl Into<PathBuf>) -> Self {
    // Cartelle di viste (relative alla radice), `.rs` di test esclusi.
    pub fn views<I, S>(mut self, dirs: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
    // File del cricchetto (relativo alla radice); se manca è vuoto.
    pub fn ratchet(mut self, path: impl Into<String>) -> Self {
    // Forza la modalità di aggiornamento invece di leggere `KOSMOS_GUARD_AGGIORNA`.
    pub fn update(mut self, on: bool) -> Self {
    // Per il test dell'app: va in panico con l'elenco delle violazioni.
    pub fn check(&self) {
    // Le violazioni, una per riga; in modalità di aggiornamento scrive il cricchetto con i conteggi scesi.
    pub fn run(&self) -> Result<(), Vec<String>> {
```

### `Ratchet`

`kosmos::guard::Ratchet` · `crates/kosmos/src/guard/ratchet.rs`

```rust
pub struct Ratchet {
    pub files: BTreeMap<String, BTreeMap<String, u32>>,
    pub exceptions: BTreeMap<String, (Vec<String>, String)>,
}  // campi non pub omessi
    pub fn parse(text: &str) -> Result<Self, String> {
    pub fn render(&self) -> String {
```

### `Rule`

`kosmos::guard::Rule` · `crates/kosmos/src/guard/rules.rs`

Regola.

```rust
pub struct Rule {
    pub id: &'static str,
    pub count: fn(&[&str]) -> u32,
    pub message: &'static str,
}  // campi non pub omessi
```

### `RULES`

`kosmos::guard::RULES` · `crates/kosmos/src/guard/rules.rs`

```rust
pub const RULES: [Rule; 7] = [
    Rule {
        id: "colore",
        count: |l| tokens(l, &COLOR),
        message: "colore scritto a mano: usa un token (`Kosmos::get(cx).palette`, es. `p.fg2`, `p.accent`) o un componente; `scripts/api.sh Palette`",
    },
    Rule {
        id: "raggio",
        count: |l| tokens(l, &[".rounded"]),
        message: "raggio scritto a mano: usa `Shape` (`Kosmos::get(cx).shape`, `Shape::inner` per l'annidato) o un componente con superficie (`Card`); `scripts/api.sh Shape`",
    },
    Rule {
        id: "durata",
        count: |l| tokens(l, &[DURATION_LITERAL, "Animation::new("]),
        message: "durata o animazione scritta a mano: usa `Motion` (`Kosmos::get(cx).motion.animation(..)`, `.appear()`) o `Enter`; `scripts/api.sh Motion`",
    },
    Rule {
        id: "spaziatura",
        count: |l| {
            let (free, measures, _) = super::spacing::counts_in(l);
            free + measures
        },
        message: "spaziatura numerica: usa la scala `Space` (`.gap(sp.s2)`) o le primitive `Stack`, `Row`, `Cluster`, `Inset` con `Spacing::S2`; `scripts/api.sh Space`, `scripts/api.sh Stack`",
    },
    Rule {
        id: "catena",
        count: |l| tokens(l, &CHAINS),
        message: "catena di layout `div()`/`h_flex()`/`v_flex()`: usa `Stack`, `Row`, `Cluster`, `Inset`, `Frame`, `Scroll`, `Layer` (`use kosmos::prelude::*`); `scripts/api.sh Stack`",
    },
    Rule {
```

### `spacing_counts`

`kosmos::guard::spacing_counts` · `crates/kosmos/src/guard/spacing.rs`

(spaziature libere, altre misure `px(N)`, costanti `f32`/`Pixels` nominate) di un sorgente, modulo di test e commenti `//` esclusi (come `kpi.py`).

```rust
pub fn spacing_counts(text: &str) -> (u32, u32, u32) {
```

### `style_literal`

`kosmos::guard::style_literal` · `crates/kosmos/src/guard/rules.rs`

Il primo colore o la prima durata scritti a mano in una riga: la lista che `tests/it/style_guard.rs` di Kosmos applica ai propri sorgenti.

```rust
pub fn style_literal(line: &str) -> Option<&'static str> {
```

### `theme_contrast`

`kosmos::guard::theme_contrast` · `crates/kosmos/src/guard/contrast.rs`

Contrasto AA degli stati sul tema `theme`, nei due modi chiaro e scuro; una riga per difetto.  Soglie (le stesse di `presets/tests.rs`): `fg` e `fg2` 4,5 e `fg3` 3 su ogni livello; testo sul primario e sull'accento 4,5, e 4 in hover e pressione; `ok warn err info accent` 3 su ogni livello (AA per grafica e testo grande: Athena chiaro li ha fra 3,1 e 4,1, solo Mono regge 4,5 come testo); testo di un controllo disabilitato 3 sul suo fondo. Da chiamare in un test dell'app sul tema che installa.

```rust
pub fn theme_contrast(theme: &Theme) -> Result<(), Vec<String>> {
```

### `TOUCH_COMPONENTS`

`kosmos::guard::TOUCH_COMPONENTS` · `crates/kosmos/src/guard/touch.rs`

I componenti Kosmos con un `on_*` di tocco: il nodo dell'ispettore lo dichiarano loro (un test li tiene allineati).

```rust
pub const TOUCH_COMPONENTS: [&str; 23] = [
    "ActionTile", "ActivityPill", "AppIcon", "Breadcrumb", "Button", "Card", "Checkbox", "DialogAction", "DockItem", "IconButton", "LegendChip", "Link",
    "ListRow", "MenuItemSpec", "MessageAction", "NavItem", "Notification", "OutputRow", "PadKey", "Pill", "SwipeAction", "Switch", "ThemeToggle",
];
```

### `touch_lines`

`kosmos::guard::touch_lines` · `crates/kosmos/src/guard/touch.rs`

Le righe (da 1) con un tocco a mano non esente, una voce per chiamata; il modulo di test in coda non conta.

```rust
pub fn touch_lines(text: &str) -> Vec<usize> {
```
