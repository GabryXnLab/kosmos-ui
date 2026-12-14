Misura chiusa. Sola lettura, nessuna build. Gli script e le tabelle grezze sono in `/tmp/claude-1001/-home-ubuntu-repos-kosmos/90a634f5-2e4b-47fc-9bc9-5536f1cec06e/scratchpad/riuso/`: `athena_table.txt`, `rift_table.txt`, `k_day.txt`, `a_ui_day.txt`, `rows.json`, `usage.json`.

Definizioni usate:
- **Righe UI**: righe di codice, senza `#[cfg(test)]` e senza file test, dei file che contengono `div()`, `h_flex()`, `v_flex()`, `IntoElement` o `AnyElement`.
- **Righe di stile a mano**: righe con `.px(`, `.p_N`, `.gap*`, `.rounded*`, `.bg(`, `.border*`, `.text_color(`, `.shadow*`, `.text_size(`, `.text_xs`, `.opacity(`, `.font_*` e simili.
- **Indice**: righe di stile ogni 100 righe UI.
- **Usi di simboli Kosmos**: occorrenze degli identificatori importati da `kosmos`, tipi e struct. Contano anche le menzioni di tipo, non solo le chiamate.

**1. Athena, per cartella** (`apps/athena-desktop/src`; totale 499 file, 66.375 righe)

I «file con `impl Render`» sono solo 46 (11.128 righe). Le viste sono quasi sempre funzioni che restituiscono `impl IntoElement`, perciò l'indice usa le righe UI: 157 file, 23.778 righe.

| cartella | righe | UI (file) | stile a mano | per 100 | simboli Kosmos: moduli / componenti | `Kosmos::get` | file con kosmos / file | `gpui_kit::component` |
|---|---|---|---|---|---|---|---|---|
| screens/tools | 8041 | 3932 (23) | 186 | 4,7 | 150 / 258 | 50 | 27/55 | 4 |
| screens/study | 7718 | 3483 (19) | 133 | 3,8 | 4 / 187 | 96 | 26/48 | 3 |
| screens/vault | 3607 | 2211 (14) | 52 | 2,4 | 3 / 205 | 9 | 16/21 | 5 |
| screens/notebook | 2420 | 1972 (11) | 105 | 5,3 | 0 / 213 | 33 | 11/13 | 8 |
| graph | 5036 | 1922 (10) | 71 | 3,7 | 1 / 122 | 14 | 15/35 | 3 |
| screens/profile | 1548 | 1287 (10) | 45 | 3,5 | 7 / 110 | 10 | 9/10 | 1 |
| screens/settings | 1529 | 1139 (11) | 31 | 2,7 | 1 / 140 | 2 | 15/15 | 3 |
| spike | 1002 | 910 (3) | 38 | 4,2 | 0 / 2 | 34 | 3/4 | 2 |
| app | 2720 | 805 (5) | 18 | 2,2 | 22 / 30 | 12 | 14/20 | 0 |
| screens/plan | 1239 | 734 (6) | 20 | 2,7 | 69 / 67 | 1 | 8/9 | 3 |
| screens/exercise | 1076 | 714 (9) | 22 | 3,1 | 7 / 62 | 3 | 9/12 | 4 |
| screens/sources | 697 | 697 (3) | 22 | 3,2 | 1 / 91 | 0 | 3/3 | 2 |
| screens/today | 1406 | 551 (6) | 15 | 2,7 | 44 / 89 | 2 | 8/9 | 0 |
| screens/subjects | 810 | 543 (3) | 12 | 2,2 | 9 / 76 | 2 | 4/4 | 1 |
| screens/audio | 422 | 409 (3) | 19 | 4,6 | 1 / 40 | 1 | 3/3 | 0 |
| screens/search | 648 | 401 (3) | 18 | 4,5 | 1 / 22 | 4 | 3/4 | 2 |
| screens/subject | 710 | 400 (5) | 8 | 2,0 | 18 / 68 | 3 | 6/6 | 0 |
| screens/models | 313 | 313 (2) | 18 | 5,8 | 0 / 33 | 1 | 2/2 | 1 |
| screens/onboarding | 443 | 299 (1) | 16 | 5,4 | 1 / 42 | 1 | 1/2 | 1 |
| screens/source_view | 299 | 275 (2) | 18 | 6,5 | 2 / 37 | 4 | 2/2 | 2 |
| screens/review | 423 | 230 (2) | 9 | 3,9 | 6 / 56 | 2 | 2/4 | 0 |
| screens/flashcards | 377 | 204 (2) | 6 | 2,9 | 8 / 32 | 1 | 3/3 | 2 |
| screens/trash | 245 | 204 (2) | 9 | 4,4 | 2 / 18 | 2 | 2/2 | 0 |
| screens/outline | 134 | 115 (1) | 4 | 3,5 | 2 / 10 | 0 | 1/1 | 0 |
| backend | 17211 | 0 | 0 | – | 0 / 11 | 0 | 7/133 | 0 |
| strings, math_field, keyboard, radice | 6.5k | ~28 | 2 | – | math_field: 140 usi di `math_edit` | 3 | – | 0 |

- **Totali**: 897 righe di stile a mano su 23.778 righe UI, cioè 3,8 ogni 100. Il range per cartella va da 2,0 a 6,5.
- **Moduli di schermata usati**: sono pochi. Per usi: ToolGrid e Workbench in tools, Page, Dashboard, ThreePane (vault:27, study:45), AppShell (`app/shell.rs:417`, `app/tour.rs:7`), CanvasWorkspace (`graph/workspace/mod.rs:9`, `area3d/mod.rs:9`) e Timeline.
- **Moduli mai usati da Athena**: CardGrid, MasterDetail, SettingsForm, DataView e CommandPalette hanno 0 occorrenze. Settings usa invece `SettingLine`/`SettingGroup`.
- **Catene di layout**: 1.313 `div()/h_flex()/v_flex()` nei file con Kosmos. Le catene `.flex_col()`/`v_flex()` sono 284 e gli `.items_center()` 183, contro circa 35 usi di `Col`/`Stack`/`Cluster`/`Grid`.
- **`gpui_component::`**: 0 usi.
- **`gpui_kit::component::*`**: 47 usi in 43 file. Sono quasi tutti `InputState`/`TextareaState`, già incapsulati da Field. Le vere scorciatoie sono `TextView` (markdown, 7 file) e `PopupMenu` (`screens/vault/left.rs:8`).
- **`gpui_kit::*`/`prelude`**: 373 righe. È la base gpui (`div`, `px`), non uno scavalco.

**2. Disciplina dei token**

| | Athena | Riftgate |
|---|---|---|
| `px(<numero>)` | 183 (149 in screens e app, 13 in graph) + 68 `px(COSTANTE)` | 4.168 (3.768 in screens) |
| `rgb/rgba/hsla/hsl` | 0 nelle viste. 9 hit, tutti in `theme.rs` (colori di scena) | 0 nelle viste. 10 in `theme.rs` e `main` |
| `Duration::from_*` | 15, tutti timer e debounce, nessuna animazione (es. `screens/search/mod.rs:26`). 5 nei test | 62 (21 in `platform`) |
| spaziature `.p_N/.gap_N/.m_N` | 633 (590 in screens e app) | non contate |
| `.rounded*` | 11 (8 in graph) | non contato |
| `.text_xs/sm/lg` | 9, tutti in graph | non contato |
| stile a mano per 100 righe UI | 3,8 | 6,6 (4.652 / 70.877) |
| `px(` per 100 righe UI | 0,8 | 5,9 |

Guardie in Athena (`apps/athena-desktop/tests/`):
- `theme_guard.rs` vieta `rgb(`, `rgba(`, `hsla(`, `hsl(`, `white()`, `black()` e simili in tutto `src/` tranne `theme.rs`. Controlla anche che `theme.rs` esponga solo 10 funzioni di colore di scena.
- `style_guard.rs`, solo su `app/` e `screens/`, vieta `.rounded(`, `.rounded_`, `Hsla`, `hsla(`, `rgb` e `opacity(`.
- Le spaziature (`px`, `gap`, `p_*`, `m_*`) e `.bg/.border/.text_size` sono libere.
- Graph non è coperto da `style_guard`: lì stanno 8 `.rounded*` e 9 `.text_*`, per esempio `graph/view.rs:347-371`.

Guardia in Riftgate (`desktop-native/tests/style_guard.rs`): su `app/` e `screens/` vieta i colori, `rounded(px(`, le ombre fisse e `Animation::new(`. Dichiara esplicitamente le misure in `px(...)` «libere». In `ds/` vieta solo i colori.

Il guard di Kosmos (`tests/style_guard.rs`) è più severo, ma riguarda solo i componenti di Kosmos, non le app.

**3. Generico ma locale in Athena**

I file in radice sono già sottili e non duplicano Kosmos:
- `toast.rs` (24 righe) avvolge `Toast::new().tone()`, più il tipo evento `ShowToast`.
- `trash_confirm.rs` (61) apre `kosmos::overlays::open_confirm`.
- `shapes.rs` (9) è `disc` per il paint.
- `picker.rs` (159) è il selettore di file XDG, non è UI.
- `math_field` (832) è un adattatore del motore su `kosmos::math_edit`.
- `graph/` (5.036) è dominio: `GraphDoc` e gli strumenti.

Duplicazioni vere, tutte piccole:
1. **Helper di testo `fg3`** da 3 righe, con lo stesso corpo di `TextTone::text_dim/text_faint/text_note` che Kosmos offre già (196 usi altrove). Sono 10 helper in 9 file: `settings/look.rs:9,14`, `study/concept_block.rs:35,39`, `review/side.rs:13`, `profile/look.rs:13`, `notebook/block.rs:119`, `tools/program.rs:30`, `tools/agent_ws.rs:19`, `onboarding/mod.rs:231`. In più 35 `.text_color(Kosmos::get(cx).palette()…)` inline.
2. **`legend()`** quasi identica in `subject/map.rs:16` (10 righe) e `study/lesson_plan_view.rs:26` (9): `StatusDot` e `Text::caption` in un flex-wrap.
3. **Layout locali**: `profile/look.rs:18` (`stack()`) e `study/sim_panel/view.rs:151` (`row()`). Equivalgono a `Col` e `Cluster`.
4. **`chip` locale** in `study/sim_panel/view.rs:166`: Pill con tono acceso/spento. Il `chip` di `graph/view.rs:347` (25 righe) e `notable_chip` (`:373`, 18) sono una variante di `LegendChip` con swatch tratteggiato.
5. **Altro generico**:
   - `settings/diagnostics.rs:27`: riga a 6 colonne fisse (6 righe), che `DataTable` coprirebbe.
   - `notebook/reorder.rs:28`: colonna prima/dopo (15).
   - `vault/board.rs`: bacheca kanban con drag (86), che Kosmos non ha.
   - `study/canvas/mod.rs` (475) e `tools/canvas3d.rs` (456): viewport con pan, zoom e orbita legati alla scena. Non misurata la parte generica.
   - `vault/layout.rs` (51): stato dei cassetti.

Stima di righe «generiche ma locali»: circa 250 righe nei punti 1-4 più `diagnostics`, `reorder`, `legend`. Con `board.rs`, `layout.rs` e `chip` di graph si arriva a circa 450. Non misurata la parte generica dei due canvas (931 righe), perciò il totale resta una stima.

**4. Inventario al contrario di Kosmos**

Ho considerato i top-level `pub struct/enum/trait/fn` (713 nomi). Per le cifre uso i 329 tipi: i `pub fn` interni di plot rendono la quota dei simboli inutilizzati ingannevole.

| famiglia | tipi | usati Athena | usati Riftgate | nessuna app | di cui morti del tutto |
|---|---|---|---|---|---|
| components | 120 | 78 | 25 | 36 | 0 |
| modules | 85 | 46 | 1 | 38 | 1 (`CardFit`, `modules/calendar/geom.rs:87`) |
| plot (senza net) | 46 | 13 | 1 | 33 | 3 (`DonutData`, `RadialData`, `GaugeData`, in `plot/chart/rounds.rs`) |
| math_edit | 20 | 10 | 0 | 10 | 0 |
| panels | 19 | 8 | 2 | 11 | 1 (`Armed`, `panels/hover_machine.rs:19`) |
| instruments | 13 | 9 | 0 | 4 | 0 |
| data | 13 | 6 | 7 | 5 | 0 |
| overlays | 10 | 7 | 4 | 2 | 0 |
| totale | 329 | 179 | 41 | 139 (42%, 989 righe di 2.570) | 5 (36 righe) |

- 30 tipi sono usati da entrambe le app.
- Dei 139 non usati dalle app, 134 sono richiamati da altri file di Kosmos: sono mattoni interni e non inventario morto. 108 compaiono in esempi o test e 78 in `CATALOGO.md`.
- Gli unici 5 senza alcun riferimento (36 righe) sono quelli della tabella.

Famiglie senza uso diretto da parte di alcuna app:
- **Moduli**: DataView, MasterDetail, CardGrid, SettingsForm (con SettingRow e SettingValue), Switcher, Sidebar, Center, MetricRow, Coach, PanelPlacement.
- **Panels**: HoverCard, FloatingPanel, Tabs, Split, MenuTrigger.
- **Overlays**: CommandPalette (usata solo via `on_open_palette`) e OverlayRoot (via `root()`).
- **Componenti**: Avatar, Slider, CountUp, PreviewCard, SymbolKeyboard, OverlayCard, Stagger, Tween.
- **Altro**: History e ValueRow (instruments); Variable e VariablesPanel (data).
- **Plot**: 33 tipi di 46, tra cui Radar, RadarChart, BandChart, NumberLine, SparkBars e SparkStrip.

I 20 tipi più usati da Athena, con gli usi in Athena e, tra parentesi, in Riftgate:

| tipo | Athena | Riftgate |
|---|---|---|
| Tone | 376 | 2060 |
| Button | 302 | 1166 |
| Kosmos | 291 | – |
| Pill | 182 | 56 |
| Card | 178 | – |
| Text | 95 | – |
| ButtonSize | 87 | – |
| SectionHeader | 81 | – |
| Subhead | 66 | – |
| ToolCategory | 64 (inflazionato da una collisione di nome con `athena_service::ToolCategory`) | – |
| Node | 56 | – |
| Field | 55 | 242 |
| EmptyState | 54 | 101 |
| Callout | 44 | – |
| Segmented | 39 | 60 |
| ShapeKind | 38 | – |
| SettingLine | 36 | – |
| IconButton | 34 | 98 |
| PageState | 26 | – |
| ListRow | 24 | 130 |

`Node` e `ShapeKind` vengono da `math_edit` (`math_field/syntax.rs`).

I più usati da Riftgate, oltre a Tone, Button e Field:
- IconSource (1071)
- LabeledField (252)
- StatusDot (251)
- Dot (109)
- Toast (108)
- SectionLabel (101)
- SkeletonRows (98)

**5. Tendenza nel tempo**

Kosmos, `crates/kosmos/src` escluse le righe di test (Rust sotto `crates/kosmos/src`, aggiunte lorde):

| settimana (lun) | commit | feat / fix | righe aggiunte | file .rs nuovi | tag |
|---|---|---|---|---|---|
| 09/11 | 235 | 129 / 90 | 35.481 | 194 | 48 |
| 16/11 | 24 | 18 / 3 | 7.039 | 47 | 9 |
| 23/11 (parziale) | 7 | 4 / 2 | 3.809 | 23 | 3 |

Il totale è 60 tag (da v0.3.0 a v1.10.2) e 500 commit. 7 giorni su 15 non hanno attività, e dal 17 al 19/11 non c'è alcun commit su Kosmos.

Per fase, con Athena misurata su `apps/athena-desktop/src` senza `backend/` e `strings/` (in colonna c'è l'attribuzione per date, non per ID di voce):

| fase | Athena UI aggiunte / tolte / file nuovi | Kosmos aggiunte / file nuovi / tag | Kosmos per 100 righe Athena |
|---|---|---|---|
| A 09-11/11, adozione K1-K5 | 5.713 / 5.481 / 18 | 15.500 / 102 / 27 | 271 |
| B 12-16/11, ui-v2, studio-2, strumenti-2 | 12.613 / 3.472 / 67 | 19.981 / 92 / 21 | 158 |
| C 17-19/11 | 85 / 2 / 1 | 0 / 0 / 0 | – |
| D 20-21/11, grafici G e T | 8.404 / 1.074 / 53 | 5.950 / 38 / 9 | 71 |
| E 22-23/11, vault V | 4.079 / 276 / 22 | 4.898 / 32 / 3 | 120 |

- **Cosa è nato in Kosmos nelle fasi D ed E**:
  - 20-21/11: ToolBar, ObjectList, SymbolKeyboard, KeyboardDock, CanvasWorkspace, `math_edit` e MathField (1.255 + 653 + 238 righe).
  - 22-23/11: TreeView, NetGraph con LOD e modi, PreviewCard, TagField e ThreePane ridimensionabile.
  - Sono circa 10-12 componenti nuovi in 4 giorni, richiesti dalle voci G, T e V di Athena, come dicono i titoli dei commit («Athena V-30», «G-08»).
- **Aggiunte di Kosmos per riga di Athena**: dal 271 al 71 e poi al 120 ogni 100 righe. Il trend non è monotono: nella fase E sale di nuovo.
- **Fix contro feat in Kosmos**: sul totale sono 49 `fix` contro 34 `feat` nelle voci K, e 90 contro 129 nella prima settimana. Dopo il 14/11 il rapporto scende a 3 `fix` contro 18 `feat` e poi 2 contro 4.
- **Misura non fatta**: i file nuovi grezzi non separano i componenti dai sottofile (`ToolBar` è una cartella). Il conteggio dei componenti nuovi per voce quindi non è preciso.

**6. Riftgate**

- **Stato reale**: la voce K7.1c tranche H, del 10/11 (`c7f2b6d3b`), ha già portato Riftgate sui componenti di Kosmos. Il commento in `Cargo.toml:42` («per ora solo i token») è obsoleto.
- **Quanto prende**:
  - 2.235 usi di tipi Kosmos in 183 file; 41 tipi distinti, di cui 25 componenti, tra cui Button, Tone, Field, LabeledField, StatusDot, ListRow, SectionLabel, SkeletonRows, Segmented, Switch, ErrorState, Group, PageHeader, TextArea, `overlays::Toast` (38 usi) e `overlays::root` (`main.rs:96`).
  - 0 moduli di schermata, salvo `PageHeader`.
  - Non usa `Kosmos::get` (0): ha una palette propria in `theme.rs` (576 righe) costruita da `riftgate_mono` con `from_preset` (`theme.rs:58-60`) e `install_tokens` (`:243`).
- **Versione**: sta sul tag v0.20.0 contro v1.10.2 di Athena.
- **`ds/`**: 3.039 righe in 18 file.
  - `net/` pesa circa 2.570 righe: `graph_view.rs` 759, `traffic.rs` 411, `node`, `edge`, `camera`, `chart`, `timeline`, `badge`. Poi `netkit` 110, `review` 157, `dialog` 121.
  - Sono duplicati per nome di cose che Kosmos ha: `sparkline`, `stat`, `usage_ring`/`mini_ring`, `area_chart`/`line_chart`, `network_graph`/`GraphView` contro `NetGraph`, `timeline`, `camera`. Nessun test di equivalenza fatto.
  - Kosmos ha 3.203 righe in `plot/chart/net`.
- **Costo della K7 restante**: non misurato. Il limite inferiore è il rimpiazzo di circa 2.700 righe di `ds/net` e `netkit` più l'adozione dei moduli di schermata, di cui nessuno è usato. Il salto di versione da v0.20.0 a v1.10.2 richiede anche di allineare `gpui-kit`. I 4.652 righe di stile a mano e le 4.168 `px(` sono il terreno da convertire. Iris non ha UI GPUI: nessun `gpui` né `kosmos` nel suo repo, le sue viste sono in `crates/iris-views` e `web/` (Svelte).

**7. Attrito**

Pochi segnali espliciti:
- `screens/vault/layout.rs:3`: «Kosmos `ThreePane` non ha cassetti»; l'app tiene uno stato locale con `COMPACT_MAX` 760 px.
- `toast.rs:12`: il toast di Kosmos non è `Clone`; wrapper `ShowToast(Cell<Option<Toast>>)`.
- `handoff/studio/MAPPA-PORTING.md:10`: «Manca in Kosmos: pannello comprimibile». Poi aggiunto (S-12, da verificare).
- `handoff/studio/MAPPA.md:134`: Kosmos non ha `Badge`, solo `Pill`, né toolbar. La toolbar è arrivata il 21/11 (`e7c3d00`).
- `handoff/studio-2/tavole/revisione.md:31`: «serve Kosmos» per la resa di Callout e della scala di confidenza (voci #5 e #11 saltate).
- Il 22-23/11 la tavola di «richieste aperte» non esiste: il grep su `PROSSIMO.md` di vault e grafici non restituisce voci aperte verso Kosmos. Il bisogno passa invece dai commit di Kosmos che citano la voce di Athena.
- Nessun «TODO kosmos» e nessun `gpui_component::` nel codice di Athena.

**Cosa mostrano i numeri**

- **Filosofia rispettata a livello di componenti**: in Athena 212 file su 499 importano Kosmos e 0 usano `gpui_component::`. Gli helper locali generici sono piccoli, circa 250-450 righe su 66k.
- **Moduli di schermata sottoutilizzati**: usati sono pochi (Page, Dashboard, ThreePane, ToolGrid, Workbench, AppShell). MasterDetail, CardGrid, SettingsForm e DataView hanno 0 usi in entrambe le app. La parte «modulo di schermata» della filosofia è meno provata di quella dei componenti.
- **Stile a mano residuo**: Athena 3,8 righe ogni 100 UI, Riftgate 6,6. Le spaziature restano libere per scelta di entrambe le guardie. Il «solo token» vale per colori, raggi, ombre e durate, non per le misure.
- **Bisogno di componenti nuovi: non cala in modo netto**. Il rapporto righe Kosmos / righe Athena scende da 271 a 71 e poi risale a 120 nell'ultima fase. Le voci grafici e vault hanno richiesto circa 10-12 componenti nuovi in 4 giorni.
- **Inventario**: il 42% dei tipi non è usato da nessuna app (989 righe su 2.570), ma quasi tutto è mattone interno o esempio. Il surplus reale è nei tipi di plot (33 di 46) e in 5-10 moduli e pannelli che nessuno usa.
- **Riftgate**: è ben più avanti di quanto dicano i suoi documenti (K7.1c fatta), ma `ds/net` duplica circa 2.600 righe di Kosmos e il tag è indietro di 40 release.

Limiti del metodo: l'analisi lavora su pattern di testo e non su AST. Le collisioni di nome (`ToolCategory`, `Row`, `Node`) gonfiano alcuni conteggi di simboli. I tipi creati con macro o re-export non sono visti. Ho escluso i file test per nome, non per `#[cfg(test)]` interni. L'attribuzione delle fasi è per data. «Mai usato» vale solo per Athena e Riftgate: Iris non ha UI GPUI e le app future non esistono ancora. Il costo K7 è una stima, non una misura. Non provato: nessuna build né collaudo.
