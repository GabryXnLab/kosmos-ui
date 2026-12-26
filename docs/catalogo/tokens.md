# Kosmos · tokens

Generato da `scripts/catalogo.py`: non modificarlo a mano. 42 simboli; indice in [INDICE.md](INDICE.md).

### `AppMetrics`

`kosmos::touch::AppMetrics` · `crates/kosmos/src/tokens/app_grid.rs`

Misure di [`crate::touch::AppIcon`] e della sua griglia per una classe di larghezza.

```rust
pub struct AppMetrics {
    pub icon: Pixels,
    pub dock_icon: Pixels,
    pub dock_cell: Pixels,
    pub label: TypeStyle,
    pub label_gap: Pixels,
    pub cell_pad: Pixels,
    pub cell_radius: Pixels,
    pub columns: usize,
    pub row_gap: Pixels,
    pub col_gap: Pixels,
    pub pad_x: Pixels,
    pub pad_y: Pixels,
    pub badge: Pixels,
    pub badge_pad: Pixels,
    pub badge_out: Pixels,
    pub badge_text: TypeStyle,
}  // campi non pub omessi
    pub fn of(class: WidthClass) -> Self {
    // Altezza di una cella con etichetta: uguale per tutte, l'etichetta sta su una riga.
    pub fn cell_height(&self) -> Pixels {
```

### `BorderTone`

`kosmos::BorderTone` · `crates/kosmos/src/tokens/palette.rs`

Bordo del bottone secondario.

```rust
pub enum BorderTone {
    Line,
    Strong,
}
    pub fn color(self, p: &Palette) -> Hsla {
```

### `ConsequencesStyle`

`kosmos::ConsequencesStyle` · `crates/kosmos/src/tokens/controls.rs`

Stile dell'elenco delle conseguenze di una conferma.

```rust
pub enum ConsequencesStyle {
    /// Riquadro tinto con un'icona d'avviso per voce.
    Boxed,
    /// Intestazione («Cosa succede:») e voci con il puntino «·», senza riquadro.
    Bulleted,
}
```

### `contrast`

`kosmos::tokens::contrast` · `crates/kosmos/src/tokens/mod.rs`

Rapporto di contrasto WCAG fra due colori opachi.

```rust
pub fn contrast(a: Hsla, b: Hsla) -> f32 {
```

### `Controls`

`kosmos::Controls` · `crates/kosmos/src/tokens/controls.rs`

Dettagli dei controlli che cambiano da app a app: varianti di stile e le poche misure che non derivano da `Space`, `Shape` o `TypeScale`. Lo stile per app sta qui, nel preset, non in opzioni delle chiamate; spaziature, raggi e testi li danno la scala del tema e i ruoli tipografici (P-15).

```rust
pub struct Controls {
    pub strong_weight: FontWeight,
    pub note_ink: Ink,
    pub edge: BorderTone,
    pub outline: Option<BorderTone>,
    pub inset_bg: Level,
    pub hover: HoverStyle,
    pub switch_h: Pixels,
    pub progress_h: Pixels,
    pub progress_fill: ProgressFill,
    pub field_radius: RadiusStep,
    pub kbd_bg: Level,
    pub focus_ring_w: Pixels,
    pub min_target: Pixels,
    pub danger: DangerStyle,
    pub button_pad_x: f32,
    pub icon_button_radius: RadiusStep,
    pub pill_radius: RadiusStep,
    pub segmented: SegmentedStyle,
    pub state_tile_radius: RadiusStep,
    pub error: ErrorStyle,
    pub error_icon: IconName,
    pub dot_halo: DotHalo,
    pub menu_ink: Ink,
    pub toast: ToastStyle,
    pub metric: MetricStyle,
    pub page_header: PageHeaderStyle,
    pub table_outer_pad_x: Pixels,
    pub table_sort: SortCycle,
    pub confirm_consequences: ConsequencesStyle,
    pub list_row: ListRowStyle,
    pub card_pad: Pixels,
}  // campi non pub omessi
```

### `DangerStyle`

`kosmos::DangerStyle` · `crates/kosmos/src/tokens/controls.rs`

Bottone `Danger`.

```rust
pub enum DangerStyle {
    /// Pieno `err`.
    Filled,
    /// Testo `err`, bordo e hover tenui.
    Outline,
}
```

### `DotHalo`

`kosmos::DotHalo` · `crates/kosmos/src/tokens/controls.rs`

Alone del pallino di stato.

```rust
pub enum DotHalo {
    /// Anello tenue del colore (salvo `Unknown`), che entra nell'ingombro.
    Ring,
    /// Ombra esterna solo per `Ok`, che non cambia l'ingombro.
    OkShadow,
}
```

### `Easing`

`kosmos::Easing` · `crates/kosmos/src/tokens/motion.rs`

Curve di movimento.

```rust
pub enum Easing {
    /// Parte svelta e si posa (cubica).
    EaseOut,
    /// Simmetrica: per ciò che si sposta restando visibile.
    EaseInOut,
    /// Leggero rimbalzo d'arrivo: per ciò che compare (palette, toast, finestre, carte).
    Spring,
}
    pub fn apply(self, t: f32) -> f32 {
```

### `Elevation`

`kosmos::Elevation` · `crates/kosmos/src/tokens/palette.rs`

Quanto galleggia una superficie.

```rust
pub enum Elevation {
    Flat,
    /// Card su un fondo: ombra morbida solo se il tema la vuole ([`Shape::card_shadow`]).
    Card,
    /// Ombra colorata sull'accento: CTA primaria, hero card, bolla dell'utente (nessuna se il tema non ha `glow`).
    AccentGlow,
    /// Menu, tooltip, toast, elementi trascinati, finestre flottanti.
    Float,
    /// Dialog, palette dei comandi.
    Modal,
}
```

### `ErrorStyle`

`kosmos::ErrorStyle` · `crates/kosmos/src/tokens/controls.rs`

Stato d'errore.

```rust
pub enum ErrorStyle {
    /// Riquadro dell'icona tinto `err`, dettaglio libero.
    Tinted,
    /// Riquadro dell'icona neutro, dettaglio in un riquadro `surface` in mono.
    Boxed,
}
```

### `Fonts`

`kosmos::Fonts` · `crates/kosmos/src/tokens/motion.rs`

Famiglie e pesi: le app registrano i file dei font, il tema dice quali usare.

```rust
pub struct Fonts {
    pub ui: &'static str,
    pub mono: &'static str,
}  // campi non pub omessi
```

### `Glass`

`kosmos::Glass` · `crates/kosmos/src/tokens/glass.rs`

Forma e densità del vetro.

```rust
pub enum Glass {
    /// Schede e riquadri della home.
    #[default]
    Card,
    /// Pannelli con molto testo: più coprente, raggio più grande.
    Strong,
    /// Dock flottante.
    Dock,
    /// Pillola (ricerca, attività in corso): estremità tonde.
    Pill,
}
```

### `hex`

`kosmos::tokens::hex` · `crates/kosmos/src/tokens/mod.rs`

`0xRRGGBB` → colore.

```rust
pub fn hex(v: u32) -> Hsla {
```

### `hexa`

`kosmos::tokens::hexa` · `crates/kosmos/src/tokens/mod.rs`

`0xRRGGBBAA` → colore con trasparenza.

```rust
pub fn hexa(v: u32) -> Hsla {
```

### `HomeDockMetrics`

`kosmos::HomeDockMetrics` · `crates/kosmos/src/tokens/dock.rs`

Misure del dock della home in una classe di larghezza.

```rust
pub struct HomeDockMetrics {
    pub icon: Pixels,
    pub pad_y: Pixels,
    pub pad_x: Pixels,
    pub gap: Pixels,
    pub separator: Size<Pixels>,
}  // campi non pub omessi
    pub fn of(class: WidthClass) -> Self {
```

### `HoverStyle`

`kosmos::HoverStyle` · `crates/kosmos/src/tokens/controls.rs`

Risposta all'hover di un controllo neutro (bottone Ghost, scelta non attiva di `Segmented`).

```rust
pub enum HoverStyle {
    /// Il testo passa da `fg2` a `fg`.
    Lift,
    /// Il fondo va verso `hover`, il testo resta.
    Fill,
}
```

### `hue_stops`

`kosmos::hue_stops` · `crates/kosmos/src/tokens/pick.rs`

La ruota delle tinte del mockup approvato, da rosso a rosso: le fermate per [`TouchSlider::gradient`](crate::TouchSlider::gradient).

```rust
pub fn hue_stops() -> [Hsla; 9] {
```

### `Level`

`kosmos::Level` · `crates/kosmos/src/tokens/palette.rs`

Livello di superficie della palette, scelto da un token invece di un colore libero.

```rust
pub enum Level {
    Bg,
    Surface,
    Raised,
}
    pub fn color(self, p: &Palette) -> Hsla {
```

### `ListRowStyle`

`kosmos::ListRowStyle` · `crates/kosmos/src/tokens/controls.rs`

Righe di `ListRow`.

```rust
pub enum ListRowStyle {
    /// Riga a riquadro arrotondato, alta `row_h`, testi troncati in `small`.
    Card,
    /// Riga di registro: filetto sotto, raggio 0, alta `row_h − s1`, testi ereditati e non troncati.
    Ledger,
}
```

### `MetricStyle`

`kosmos::MetricStyle` · `crates/kosmos/src/tokens/controls.rs`

Tile di misura.

```rust
pub enum MetricStyle {
    /// Valore `display` in mono, larghezza minima e a capo.
    Tile,
    /// Valore `heading` nel font del tema, la tile occupa la larghezza disponibile senza a capo, numero intero semplice.
    Compact,
}
```

### `MIN_TARGET`

`kosmos::touch::MIN_TARGET` · `crates/kosmos/src/tokens/shape.rs`

Lato minimo di un bersaglio per il dito, in pixel logici.

```rust
pub const MIN_TARGET: Pixels = px(48.);
```

### `mix`

`kosmos::mix` · `crates/kosmos/src/tokens/mod.rs`

Interpolazione `a`→`b` con `t` in 0-1 (fuori intervallo viene limitato), in RGBA premoltiplicato: un colore trasparente non trascina la tinta e svanisce senza passare da toni intermedi.

```rust
pub fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
```

### `Motion`

`kosmos::Motion` · `crates/kosmos/src/tokens/motion.rs`

Durate del movimento: poche e uguali in tutta l'app. Con il movimento ridotto del sistema le animazioni di GPUI sono già istantanee; quelle disegnate a mano chiedono `!cx.reduce_motion()` prima di un fotogramma.

```rust
pub struct Motion {
    pub fast: Duration,
    pub base: Duration,
    pub slow: Duration,
    pub toast: Duration,
    pub hover_open: Duration,
    pub hover_close: Duration,
    pub spin: Duration,
    pub shimmer: Duration,
    pub appear: Easing,
    pub stagger: Duration,
    pub enter_dy: Pixels,
    pub spring_bounce: f32,
}  // campi non pub omessi
    pub fn animation(&self, d: Duration, e: Easing) -> Animation {
    // Ingresso standard di un elemento che compare.
    pub fn appear(&self) -> Animation {
```

### `Oklch`

`kosmos::Oklch` · `crates/kosmos/src/tokens/oklch.rs`

Colore in OKLCH: luminosità percepita 0-1, croma (0 = grigio, sRGB arriva a ~0,32) e tinta in gradi.

```rust
pub struct Oklch {
    pub l: f32,
    pub c: f32,
    pub h: f32,
}  // campi non pub omessi
    // La tinta di un colore (l'alfa si ignora).
    pub fn of(color: Hsla) -> Self {
    // Il colore sRGB opaco: fuori gamut si riduce la croma, tenendo luminosità e tinta.
    pub fn color(self) -> Hsla {
```

### `PageHeaderStyle`

`kosmos::PageHeaderStyle` · `crates/kosmos/src/tokens/controls.rs`

Intestazione di `Page`.

```rust
pub enum PageHeaderStyle {
    /// Azioni in riga allineate in basso, margini `page_pad`, sottotitolo `lead`.
    Inline,
    /// Azioni che vanno a capo (centrate in verticale), titolo largo almeno `card_min_w`, margini (`page_pad`, `s5`, `s4`),
    /// sottotitolo `small`.
    Wrapping,
}
```

### `Palette`

`kosmos::Palette` · `crates/kosmos/src/tokens/palette.rs`

Colori semantici di un aspetto (chiaro o scuro). Le superfici sono livelli: ogni livello sta sopra il precedente e la profondità viene da qui e dalle ombre, mai da sfocature (GPUI su Linux non sfoca lo sfondo).

```rust
pub struct Palette {
    pub dark: bool,
    pub desk: Hsla,
    pub bg: Hsla,
    pub surface: Hsla,
    pub raised: Hsla,
    pub float: Hsla,
    pub hover: Hsla,
    pub press: Hsla,
    pub line: Hsla,
    pub line_strong: Hsla,
    pub fg: Hsla,
    pub fg2: Hsla,
    pub fg3: Hsla,
    pub primary: Hsla,
    pub on_primary: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
    pub highlight: Hsla,
    pub ok: Hsla,
    pub warn: Hsla,
    pub err: Hsla,
    pub info: Hsla,
    pub scrim: Hsla,
    pub series: [Hsla; 8],
    pub gradient_top: Hsla,
    pub gradient_bottom: Hsla,
    pub top_highlight: Hsla,
    pub glow: f32,
    pub aura: f32,
    pub state: StateScale,
    pub profile: RenderProfile,
}  // campi non pub omessi
    // Fondo tenue di un colore pieno (chip, badge, area sotto una serie).
    pub fn soft(&self, c: Hsla) -> Hsla {
    // Hover di `c` su `on`: colore opaco (il renderer non ha l'opacità di gruppo).
    pub fn hover_of(&self, c: Hsla, on: Hsla) -> Hsla {
    pub fn press_of(&self, c: Hsla, on: Hsla) -> Hsla {
    // Velo che il nucleo stende su un controllo premuto (P-20): `fg` traslucido, `level` 0-1 della pressione animata.
    pub fn press_veil(&self, level: f32) -> Hsla {
    // Fondo tenue opaco di `c` sul livello `on`.
    pub fn soft_of(&self, c: Hsla, on: Hsla) -> Hsla {
    // Riempimento di un segnaposto di caricamento su `on`: `fg3` diluito, almeno 1,4:1 su ogni livello (test in `presets`).
    pub fn skeleton_of(&self, on: Hsla) -> Hsla {
    // `c` disabilitato: più vicino al livello `on` su cui poggia.
    pub fn disabled_of(&self, c: Hsla, on: Hsla) -> Hsla {
    // Testo disabilitato su `on` (fondo già spento, opaco): `fg` attenuato verso `on`, ma sempre leggibile (3:1). Se
    pub fn disabled_text(&self, fg: Hsla, on: Hsla) -> Hsla {
    pub fn series(&self, i: usize) -> Hsla {
    // `true` se la card ha un gradiente di superficie visibile (altrimenti è la sola tinta `surface`).
    pub fn has_surface_gradient(&self) -> bool {
    // Alone pieno di 3 px attorno a un pallino di stato (`DotHalo::OkShadow`): il colore del tono al 18%, senza sfocatura.
    pub fn halo(&self, c: Hsla) -> Vec<BoxShadow> {
    // Ombre misurate per livello: nessuna vista ne inventa una. Il `blur` di GPUI è la deviazione
    pub fn shadow(&self, e: Elevation, cards: bool) -> Vec<BoxShadow> {
    // Ombra di una `Card` che si alza (hover), da `Card` a `Float` con `t` in 0..1; un tema con card
    pub fn shadow_lift(&self, e: Elevation, cards: bool, t: f32) -> Vec<BoxShadow> {
    // Ombra di una superficie ancorata a un lato (cassetto): stesso inchiostro del livello `Modal`, ma
    pub fn shadow_side(&self, left: bool) -> Vec<BoxShadow> {
```

### `ProgressFill`

`kosmos::ProgressFill` · `crates/kosmos/src/tokens/controls.rs`

Riempimento della barra di avanzamento senza tono né colore esplicito.

```rust
pub enum ProgressFill {
    Accent,
    /// `fg`, neutro.
    Fg,
}
```

### `qr_colors`

`kosmos::tokens::qr_colors` · `crates/kosmos/src/tokens/mod.rs`

Moduli scuri e fondo chiaro di un codice QR: si legge solo così, in qualunque tema (una palette invertirebbe la polarità).

```rust
pub fn qr_colors() -> (Hsla, Hsla) {
```

### `RadiusStep`

`kosmos::RadiusStep` · `crates/kosmos/src/tokens/shape.rs`

Raggio scelto fra quelli della forma (o quello dei controlli, che nei temi a pillola è 999).

```rust
pub enum RadiusStep {
    Control,
    Xs,
    Sm,
    Md,
    Lg,
}
    pub fn px(self, s: &Shape) -> Pixels {
```

### `RenderProfile`

`kosmos::RenderProfile` · `crates/kosmos/src/tokens/profile.rs`

Quanto può costare il disegno.

```rust
pub enum RenderProfile {
    /// La resa del tema, invariata.
    #[default]
    Full,
    /// Per GPU e CPU piccole: niente ombre grandi, aloni, aura, sfocature o grana; a schermo fermo niente fotogrammi decorativi.
    Lite,
}
```

### `SegmentedStyle`

`kosmos::SegmentedStyle` · `crates/kosmos/src/tokens/controls.rs`

Scelte di `Segmented`.

```rust
pub enum SegmentedStyle {
    /// Scelta attiva sul pannello `surface` con ombra, alta `control_h_sm`.
    Raised,
    /// Scelta attiva piena `primary`, alta `control_h_xs`.
    Primary,
}
```

### `Shape`

`kosmos::Shape` · `crates/kosmos/src/tokens/shape.rs`

Forma e misure. Gli angoli sono concentrici: un elemento annidato usa il raggio del contenitore meno il margine che li separa ([`Shape::inner`]).

```rust
pub struct Shape {
    pub r_xs: Pixels,
    pub r_sm: Pixels,
    pub r_md: Pixels,
    pub r_lg: Pixels,
    pub r_xl: Pixels,
    pub r_win: Pixels,
    pub pill_controls: bool,
    pub card_shadow: bool,
    pub control_h: Pixels,
    pub control_h_sm: Pixels,
    pub control_h_lg: Pixels,
    pub control_h_xs: Pixels,
    pub row_h: Pixels,
    pub rail_w: Pixels,
    pub rail_w_compact: Pixels,
    pub dock_below: Pixels,
    pub compact_below: Pixels,
    pub content_max_w: Pixels,
    pub inspector_w: Pixels,
    pub card_min_w: Pixels,
    pub page_pad: Pixels,
    pub gutter: Pixels,
    pub bp_sm: Pixels,
    pub bp_md: Pixels,
    pub bp_lg: Pixels,
    pub bp_xl: Pixels,
    pub icon: Pixels,
    pub icon_xs: Pixels,
    pub icon_sm: Pixels,
    pub hairline: Pixels,
    pub stroke: Pixels,
    pub bar: Pixels,
    pub tile_radius: [Pixels; 4],
}  // campi non pub omessi
    // Raggio dei controlli (bottoni, campi, chip).
    pub fn control_radius(&self) -> Pixels {
    // Larghezza effettiva della rail: `rail_w_compact` col modo a sole icone, `rail_w` altrimenti.
    pub fn rail_width(&self, compact: bool) -> Pixels {
    // Raggio concentrico di un figlio distante `gap` dal bordo di un contenitore di raggio `outer`.
    pub fn inner(outer: Pixels, gap: Pixels) -> Pixels {
```

### `SortCycle`

`kosmos::SortCycle` · `crates/kosmos/src/tokens/controls.rs`

Giro dell'ordinamento della tabella a righe.

```rust
pub enum SortCycle {
    /// Crescente, decrescente, di nuovo l'ordine dell'app.
    ThreeState,
    /// Crescente, decrescente, di nuovo crescente.
    TwoState,
}
```

### `Space`

`kosmos::Space` · `crates/kosmos/src/tokens/space.rs`

Passi della scala; la densità del preset decide i valori ([`Space::comfortable`], [`Space::compact`]).

```rust
pub struct Space {
    pub s0_5: Pixels,
    pub s1: Pixels,
    pub s1_5: Pixels,
    pub s2: Pixels,
    pub s2_5: Pixels,
    pub s3: Pixels,
    pub s3_5: Pixels,
    pub s4: Pixels,
    pub s5: Pixels,
    pub s6: Pixels,
    pub s8: Pixels,
    pub s10: Pixels,
    pub s12: Pixels,
}  // campi non pub omessi
    // Densità comoda (Athena): griglia fissa di 4 px, ogni passo vale il suo nome × 4 px (`s2` = 8 px, `s3` = 12 px),
    pub fn comfortable() -> Self {
    // Densità compatta (Riftgate Mono): fino a `s2_5` come la comoda, da `s3` in su il passo precedente della griglia.
    pub fn compact() -> Self {
    // I passi in ordine crescente di nome (per i test e per `dev_tokens`).
    pub fn steps(&self) -> [(&'static str, Pixels); 13] {
    // Il valore del passo `s` in questa scala.
    pub fn at(&self, s: Spacing) -> Pixels {
```

### `Spacing`

`kosmos::Spacing` · `crates/kosmos/src/tokens/space.rs`

Un passo della scala per nome, per le primitive di layout (`Row::new().gap(Spacing::S2)`): mai una misura libera. `S0` è l'assenza di distanza; gli altri valgono il campo omonimo di [`Space`] nella densità del tema.

```rust
pub enum Spacing {
    #[default]
    S0,
    S0_5,
    S1,
    S1_5,
    S2,
    S2_5,
    S3,
    S3_5,
    S4,
    S5,
    S6,
    S8,
    S10,
    S12,
}
```

### `STAGGER_MAX`

`kosmos::tokens::STAGGER_MAX` · `crates/kosmos/src/tokens/motion.rs`

Oltre questo indice la cascata non ritarda più: una griglia lunga non deve far attendere gli ultimi elementi.

```rust
pub const STAGGER_MAX: usize = 8;
```

### `StateScale`

`kosmos::StateScale` · `crates/kosmos/src/tokens/palette.rs`

Quanto un colore si sposta verso il livello su cui poggia, per stato: 0 = invariato, 1 = il livello. `soft` è la quota del colore pieno nel suo fondo tenue (chip, badge).

```rust
pub struct StateScale {
    pub hover: f32,
    pub press: f32,
    pub soft: f32,
    pub disabled: f32,
}  // campi non pub omessi
```

### `ToastStyle`

`kosmos::ToastStyle` · `crates/kosmos/src/tokens/controls.rs`

Toast.

```rust
pub enum ToastStyle {
    /// Glifo del tono a sinistra, margine `s3`, titolo e dettaglio a distanza `s1`.
    Glyph,
    /// Pallino centrato sulla prima riga del titolo, margine `s4`, dettaglio attaccato al titolo; la «x» compare al passaggio.
    Dot,
}
```

### `TypeRole`

`kosmos::TypeRole` · `crates/kosmos/src/tokens/type_scale.rs`

Ruoli semantici del testo, dal più piccolo al più grande.

```rust
pub enum TypeRole {
    /// Il più piccolo (mono 10 px, athena 10,5): testo di superfici molto dense. Fuori ordine rispetto a `Eyebrow` in mono.
    Nano,
    /// Fra `Nano` e `Caption` (mono 11 px, athena 11): metadati minimi di superfici dense.
    Micro,
    /// Occhielli maiuscoli, intestazioni di tabella, unità, `Kbd`.
    Eyebrow,
    /// Taglia fra `Eyebrow` e `Small` (mono 11,5 px, athena 12): didascalie e metadati fitti, dove `Small` è troppo grande.
    Caption,
    /// Metadati, note dei campi, dettagli di riga, assi.
    Small,
    /// Taglia fra `Small` e `Body` (mono 12,5 px, athena 13,5): corpo compatto di pannelli e liste dense.
    BodyCompact,
    /// Corpo standard, input, voci di navigazione.
    Body,
    /// Testo guida in evidenza: risposta di un assistente, retro di una scheda, sottotitolo di pagina.
    Lead,
    /// Titolo di card, intestazione di sezione, modali.
    Title,
    /// Domanda di una flashcard, titolo di un riquadro in evidenza.
    Heading,
    /// Titolo di pagina, valori primari delle tile di misura.
    Display,
    /// Saluto in «Oggi», conto alla rovescia, punteggio finale.
    Hero,
}
```

### `TypeScale`

`kosmos::TypeScale` · `crates/kosmos/src/tokens/type_scale.rs`

La scala di un preset. Le cifre tabulari (`tnum`) si chiedono con `Text::numeric` / `TypeStyled::tabular`.

```rust
pub struct TypeScale {
    pub nano: TypeStyle,
    pub micro: TypeStyle,
    pub eyebrow: TypeStyle,
    pub caption: TypeStyle,
    pub small: TypeStyle,
    pub body_compact: TypeStyle,
    pub body: TypeStyle,
    pub lead: TypeStyle,
    pub title: TypeStyle,
    pub heading: TypeStyle,
    pub display: TypeStyle,
    pub hero: TypeStyle,
}  // campi non pub omessi
    pub fn style(&self, r: TypeRole) -> TypeStyle {
    // Athena (Major Third 1,25): `11.5 / 12 / 13 / 13.5 / 14.5 / 16.5 / 19 / 24 / 30 / 38`.
    pub fn athena() -> Self {
    // Riftgate Mono, compressa e monospazio: `10.5 / 11.5 / 12 / 12.5 / 13 / 14.5 / 16 / 19 / 22 / 28`.
    pub fn mono() -> Self {
```

### `TypeStyle`

`kosmos::TypeStyle` · `crates/kosmos/src/tokens/type_scale.rs`

Un gradino della scala: dimensione, interlinea, peso e tracking.

```rust
pub struct TypeStyle {
    pub size: Pixels,
    pub line_height: Pixels,
    pub weight: FontWeight,
    pub tracking: f32,
}  // campi non pub omessi
    // Interlinea come rapporto sulla dimensione: resta corretta se un contenitore ingrandisce il testo dei figli.
    pub fn line_ratio(&self) -> f32 {
```

### `WidthClass`

`kosmos::WidthClass` · `crates/kosmos/src/tokens/width.rs`

```rust
pub enum WidthClass {
    /// Sotto 600 px.
    Narrow,
    /// Da 600 a 900 px compresi.
    Medium,
    /// Oltre 900 px.
    Wide,
}
    pub fn of(width: Pixels) -> Self {
    // La classe della finestra (non del contenitore: per quello si passa a [`WidthClass::of`] la misura sua).
    pub fn of_window(window: &Window) -> Self {
```
