# Indice del catalogo di Kosmos

Generato da `scripts/catalogo.py`: non modificarlo. Una riga per simbolo pubblico (968): nome, tipo (S struct, E enum, T trait, ty type, f fn, c const, a azione gpui, re ri-esportato da gpui-kit) e, per i tipi, l'inizio della doc. Firme e metodi nel file della famiglia o con `scripts/api.sh <Simbolo>`; icone in [icone.md](icone.md); nomi che non esistono (Trash2, Text::caption su gpui_kit…) in [non-esiste.md](non-esiste.md); guida e pattern in `docs/CATALOGO.md`.

## component_colors · [component_colors.md](component_colors.md)

```text
colors f
```

## components · [components.md](components.md)

```text
Accordion S Elenco di sezioni a…
AccordionItem S Voce di un `Accordion`
ActionTile S Tessera generatrice
ActionTileGrid S Griglia di `ActionTile`…
AllAssets re
apply_key f
apply_to_keyboard_target f
Assets re
Avatar S Cerchio con le iniziali…
balanced_lines f
Board S Bacheca
BoardCard S Carta di una colonna
BoardColumn S Colonna
BoardMove S Spostamento di una carta
BoardPos S Un posto della bacheca
Breadcrumb S Percorso «Materie ›…
BudgetBar S Spesa contro il suo tetto
Button S
ButtonSize E
ButtonVariant E
Callout S Avviso in linea (non un…
Card S Superficie `surface` con…
CardAura E Luce d'angolo di una card
CellGrid S Griglia a celle…
ChatMessage S Messaggio di una chat
ChatPanel S Pannello di conversazione
ChatRole E Chi parla in un…
check_state f
Checkbox S Casella con etichetta
CheckList S Lista con una casella…
CheckRow S Riga di una `CheckList`
CheckState E Stato della casella…
ChipGroup S Filtri a **selezione…
ChipOption S Una scelta di un…
clamp_percent f
clean_marks f
Collapsible S Regione che si apre e si…
Combobox S Scelta di una voce da un…
Composer S Barra di scrittura di…
ControlledSlider S Slider **senza entità**:…
count_at f
count_value f
CountUp S Numero che conta da…
Crumb S Voce di un `Breadcrumb`
CrumbSlot E Cosa si disegna di un…
DatePicker S Scelta di una data
DateTile S Tessera data tinta
DiffHunk S Blocco di un diff
DiffView S Diff unificato di sola…
Dock S Barra galleggiante (a…
DockItem S Elemento del `Dock`
Dot S Pallino di stato da solo…
Drop E Dove cade il trascinamento
drop_target f
DropZone S Zona dove si rilasciano…
eased f
eased_level f
EmptyState S Non c'è niente da…
enter_done f
enter_progress f
ErrorState S Qualcosa è andato storto
excerpt f
Expansion S Insieme degli id aperti…
Field S Involucro dell'`Input`…
FieldInfo S Che cosa sa un campo di…
FigureCard S Blocco grafico dentro un…
FigureControl S Un controllo sotto la…
fit_crumbs f
fit_tool_bar f
FitText S Riempie il riquadro del…
flatten f
Flattener S Appiattitore con i…
FlipCard S Carta a due facce,…
FocusGroup S Contenitore «un gruppo,…
force_for f
forced f
ForcedState E Stato imposto a un…
geoms f
GridCell S Cella
GridColumn S Colonna di una `CellGrid`
GridRow S Riga di una `CellGrid`
Group S Righe (`ListRow`) dentro…
GroupArrows E Le frecce che muovono il…
has_keyboard_target f
HOLE c
hover_level f
Icon S Icona Lucide
icon f
IconButton S Bottone rotondo con la…
IconName re
IconSource E Da dove viene un'icona
IconTile S Riquadro arrotondato con…
info_button f
info_card f
initials f
Ink E Tono del testo, mai un…
InlineMath ty Disegno di una formula…
InputState re
is_keyboard_target f
is_keyboard_target_area f
is_keyboard_target_math f
Kbd S Tasto o scorciatoia in…
Key S
KeyAction E Cosa succede premendo un…
KeyboardDock S Tastiera a schede in un…
KeyKind E Aspetto del tasto
KeyTab S Una scheda
LabeledField S Etichetta + controllo +…
LegendChip S Chip di legenda a…
lerp f
Levels S Lo stato da disegnare in…
Line E Una riga dell'elenco…
Link S `Link::new("guida",…
ListRow S Riga di un elenco
Markdown S `Markdown::new("nota",…
markdown_style f
MarkedText S Testo con le parti…
MessageAction S Un bottone-icona della…
MessageActions S Barra azioni sotto un…
Modifiers S
MoveDown a
MoveLeft a
MoveRight a
MoveUp a
NavItem S Voce della rail
next_hole f
normalize_tag f
NumberInput S Campo numerico con «−» e…
ObjectGroup S Gruppo con intestazione…
ObjectList S Elenco scorrevole di…
ObjectRow S Riga d'oggetto
OnClick ty Gestore di clic comune a…
OutputList S Elenco di uscite…
OutputRow S Riga di una `OutputList`
OverlayCard S Superficie di ciò che…
page_slots f
PageSlot E Cosa si disegna in una…
Pagination S Navigazione fra pagine…
Picture S Immagine da un percorso,…
Pill S Etichetta compatta…
press_level f
PREVIEW_W c
PreviewCard S Contenuto della scheda…
ProgressBar S Barra di avanzamento
ProgressRing S Anello con la…
QrCode S Codice QR già calcolato…
RadioGroup S Gruppo di opzioni…
Rail S Colonna laterale di…
range f
RangeBar S Barra a intervallo con…
RatingOption S Una scelta della riga
RatingRow S Riga di pulsanti pari…
RegionHighlight S Rettangolo evidenziato…
ReorderList S Lista riordinabile
ReorderRow S Riga di una `ReorderList`
Row S Riga visibile
row_id f
RowEdge E Barra colorata di 3 px…
RowMarker E Forma della pastiglia a…
RowOutline E Contorno della riga
RowState S Tutto ciò che decide…
RowStatus E Esito della riga
ScrollArea S
SearchableVec re
SectionHeader S Eyebrow maiuscolo,…
SectionLabel S Occhiello maiuscolo…
Segmented S Gruppo di scelte
Select re
select f
select_state f
SelectEvent re
Selection S Selezione per indice di…
SelectState re
set_forced f
set_keyboard_target f
set_keyboard_target_area f
set_keyboard_target_math f
SettingGroup S Card con titolo (e…
SettingLine S Riga di impostazione…
Skeleton S Segnaposto che pulsa (se…
SkeletonRows S `n` righe alte `row_h`…
Slider S Slider sopra…
SliderEvent re
SliderState re
Spinner S Indicatore di attesa…
split_tags f
spring f
stacks_below f
Stage S Tappa
StageComponent S Componente di tappa
Stages S Tappe su guida verticale…
Stagger S Ingresso a cascata
stagger_delay f
Stat S Numero grande con…
StatRow S Riga di `Stat`…
StatusDot S Pallino di stato con…
Stepper S Passi di una procedura…
Subhead S Sottotitolo di sezione…
Switch S Interruttore (alto…
SymbolKeyboard S Tastiera a schede
tag_menu f
TagEvent E Cosa è cambiato nei tag
TagField S Campo dei tag
TagMenuItem E Voce del menu di…
Template S Un template di testo
Text S Testo con una variante…
TextArea S Campo di testo…
TextareaState re
TextEdit S Testo e cursore dopo un…
TextPurpose E A cosa serve un campo di…
TextTone T Tono del testo dai…
TextVariant E Variante tipografica di…
ThemeToggle S Interruttore chiaro/scuro
TileSize E Taglia di un `IconTile`
Tone E Significato di un colore
tool_active_group f
tool_representative f
ToolBar S
ToolButton S Uno strumento
ToolFit S
ToolGroup S Una famiglia
ToolLabelMode E Quante etichette si…
ToolMeasure S Cosa serve a misurare un…
ToolMetrics S Misure dei gruppi,…
tooltip f
TourCard S La scheda di una guida a…
TreeEvent E Eventi emessi dall'albero
TreeItem S Voce dell'albero
TreeItemGeom S Voce vista dalla geometria
TreeSection S Intestazione di un…
TreeView S Albero a righe di…
Tween S Valore che raggiunge…
TypeStyled T Un ruolo della scala…
use_example_visible f
VariantSpec S Come una variante si…
veil_edges f
VeilLevel E Livello dello sfondo su…
visible_note f
Weight E Peso di `Text::inherit`
```

## data · [data.md](data.md)

```text
Cell E Contenuto di una cella
Column S Colonna di una `DataTable`
ColumnKind E
ColumnSize E Misura di una colonna
DataTable S Tabella virtualizzata
DataTableEvent E Evento di `DataTable`
format_number f
format_number_in f
RowActions ty Azioni visibili solo…
RowBackground S Lo spazio sotto le righe
RowOptions S Opzioni della tabella a…
Selection S Selezione per **chiave…
SelectionChanged S Cambia la selezione…
sort_order f
StringRows S Righe di testo
TableSource T I dati di una tabella
Variable S Una variabile dell'area…
VariableSelected S Variabile scelta
VariablesPanel S Elenco nome / valore /…
```

## dev_tokens · [dev_tokens.md](dev_tokens.md)

```text
apply f
dump f
watch_from_env f
```

## fonts · [fonts.md](fonts.md)

```text
register_fonts f
```

## guard · [guard.md](guard.md)

```text
count f
Guard S
Ratchet S
Rule S Regola
RULES c
spacing_counts f
style_literal f
theme_contrast f
TOUCH_COMPONENTS c
touch_lines f
```

## input_insert · [input_insert.md](input_insert.md)

```text
input_insert f
```

## inspect · [inspect.md](inspect.md)

```text
clear f
dump_on_env f
Extent E Da dove si legge quanto…
Inspect T Aggiunge a un elemento…
is_active f
Node S Un nodo registrato…
nodes f
Probe S Ciò che un componente…
Role E Ruolo di un nodo, sul…
scroll_area f
ScrollAxis E
ScrollInfo S L'area di scorrimento…
secret_area f
set_active f
styled f
text f
TextInfo S Un testo misurato…
texts f
TextStyleInfo S Lo stile con cui un…
to_json f
tracked f
```

## instruments · [instruments.md](instruments.md)

```text
Console S
ConsoleEvent E
DEFAULT_MAX_LINES c
format_param f
format_time f
fraction_time f
from_slider f
History S Righe inviate, più…
Line E
Param S
ParamEvent E
ParamInspector S
ParamRow S
ParamSpec S Un parametro di…
ParamValue E Valore di un parametro,…
parse_number f
Scale E Come il valore percorre…
snap f
speed_index f
speed_label f
SPEEDS c
time_fraction f
to_slider f
Transport S
ValueRow S
```

## labels · [labels.md](labels.md)

```text
BoardLabels S Bacheca a colonne
ChartLabels S Schede al passaggio e…
CommonLabels S Testi condivisi da più…
ConfirmLabels S Default di `Confirm` e…
DataViewLabels S
FieldLabels S `Field` e `FieldInfo`
fill f
InspectorLabels S `ParamInspector`,…
KeyboardLabels S `SymbolKeyboard`
Labels S Tutti i testi dei…
MasterDetailLabels S
NotificationLabels S `touch::Notification`
ObjectListLabels S `ObjectRow` e `ObjectList`
PaletteLabels S
PanelLabels S
QuickToggleLabels S `touch::QuickToggle`
set_labels f
ShellLabels S `AppShell`
TimelineLabels S
ToolGridLabels S `ToolGrid` (launcher)
TouchKeyboardLabels S `touch::keyboard`
TouchLabels S Contenitori da tocco…
TransportLabels S
VariablesLabels S
WorkbenchLabels S `Workbench`
```

## math_edit · [math_edit.md](math_edit.md)

```text
AutoCommand S Parola che, appena…
Cursor S Posizione
Doc S
FUNCTION_NAMES c
GlyphStyle E Ruolo tipografico di un…
Insert E
ItemBox S Un nodo di una riga
Layout S
layout f
MathField S
MathFieldEvent E Cosa il campo comunica a…
MathFieldState S
MathSyntax T La semantica, data…
Measure T
Motion E
Node E
PlainSyntax S
Rect S
Row S
RowBox S Una riga (radice o…
Shape S
ShapeKind E
to_latex f
Wrap E Cosa finisce nella prima…
```

## modules · [modules.md](modules.md)

```text
apply_filters f
AppShell S Guscio dell'app
Back a
bind_navigation_keys f
bind_navigation_keys_in f
bind_side_dock_key f
Breakpoint E Classe di larghezza…
breakpoint f
CalCategory S Una categoria filtrabile…
CalDate S Data del calendario…
Calendar S Entità calendario
CalendarEvent E Notifiche all'app…
CalEvent S Un evento dell'app
CalLabels S Testi visibili
CalLegendItem S Una voce della legenda…
CalMoment S Istante
CalRange S Intervallo `[start, end)`
CalView E
CANVAS_MIN c
CanvasWorkspace S
CardGrid S Griglia di card uniformi
Center S Contenuto centrato con…
center_coach f
chip_counts f
clamp_dock_width f
Cluster S Riga di elementi che…
Coach S Dove va la scheda
Col S Una cella di `Grid`
COLLAPSED_W c
content_width f
Cover S Copertina
Dashboard S Pagina di sintesi
dashboard_plan f
dashboard_plan_with f
DashPlan S Come la dashboard si…
DashSection S Sezione di una dashboard
DataView S Barra filtri (ricerca,…
DayLane S Corsia
DEFAULT_DEPTH c
docked_width f
DRAWER_BELOW c
drawer_width f
EventKind E Come si disegna un evento
Extent E Misura fissa
field_span f
filter_items f
filter_tools f
FilterChip S Chip di filtro a scelta…
fit_sides f
format_clock f
Forward a
Frame S Cornice
Gesture E Gesto forte
Grid S Griglia a 12 colonne di…
grid_columns f
Guide S Contenuto della guida
GuideExample S Esempio guidato
GuideMode E Dove sta la guida «Come…
GuideSection S Sezione libera della guida
HistoryEntry S
Inset S Blocco con padding…
inspector_shown f
InspectorPlacement E Dove stanno i campi…
Items E Allineamento sull'asse…
Justify E Distribuzione sull'asse…
Layer S Strato
LEFT_W c
ListCell E Cella di colonna
ListItem S Voce dell'elenco
ListStatus S Stato dell'elenco dato…
MasterDetail S Elenco a sinistra e…
MasterDetailEvent E Eventi dell'elenco
MasterDetailMove S
MasterDetailSelection S Selezione
MasterDetailToggle S
MasterRowState S Stato di riga dell'app
MetricRow S Riga di tile (di norma…
MiniMonth S Utilizzabile da solo o…
MiniMonthEvent E
month_grid f
NavHistory S Pila di rotte con…
next_item f
now_line_index f
NumberSpec S Parametri di un campo…
on_navigate f
on_toggle_side_dock f
Page S Pagina
PageHeader S Intestazione di pagina…
PageState E Cosa mostra il corpo…
PANE_CENTER_MIN c
pane_width f
PaneEdge E Lato del pannello
Panel S Slot generico della…
PANEL_DEFAULT c
PANEL_MAX c
PANEL_MIN c
panel_mode f
PanelMode E Come si mostrano i…
PanelPlacement E Come si mostra il…
Pin E Dove si appoggia
place_coach f
Readout S Lettura sopra il risultato
Reel S Nastro che scorre
remap_category f
ResultTab S
ResultView E
RIGHT_W c
Risk S
RiskLevel E
Row S Riga di figli…
safe_insets f
SafeArea S Contenitore che rientra…
SchemaEvent E
SchemaLabels S
SchemaSection S
scrim_rects f
Scroll S Colonna che scorre
Section S Sezione di navigazione…
set_safe_insets f
SettingChanged S Evento del modulo
SettingControl E Controllo di una riga di…
SettingRow S
SettingScope E
SettingsForm S Sezioni con titolo e…
SettingSpec S Voce di catalogo
SettingsSchema S Da schema
SettingsSection S
SettingValue E
shell_layout f
ShellLayout E Come il guscio dispone…
SIDE_DOCK_MAX c
SIDE_DOCK_MIN c
SIDE_DOCK_W c
Sidebar S Aside a larghezza fissa…
sidebar_stacked f
SideDock S Dock destro
SidePane S Un pannello laterale…
SideSize S Un laterale…
Spacer S Prende lo spazio libero…
Span S Colonne occupate (su 12)…
Stack S Colonna di blocchi a…
Step S Un passaggio di calcolo
Switcher S Riga che diventa colonna…
switcher_stacked f
TaskState E Stato dell'azione lunga…
text_matches f
ThreePane S Tre pannelli affiancati
Timeline S La timeline
TimelineDay S Un giorno
TimelineItem S Una voce
ToggleSideDock a
ToolCategory S Categoria di strumenti
ToolEntry S Uno strumento del launcher
ToolGrid S Launcher
Tour S
tour_anchor f
tour_anchor_bounds f
tour_anchor_probe f
TourEvent E Cosa è successo al tour
TourLabels S Testi dei pulsanti e del…
TourStep S Un passo
ValueOrigin E
visible_days f
Workbench S
workbench_plan f
workbench_plan_for f
WorkbenchEvent E
WorkbenchPlan S
```

## overlays · [overlays.md](overlays.md)

```text
bind_keys f
close_dialog f
close_fullscreen f
close_sheet f
Command S Voce della palette
CommandPalette S La palette (Ctrl K)
Confirm S Conferma con titolo,…
confirm f
Dialog S Contenuto di un dialog…
DialogAction S Bottone del piede del…
DialogCard S Il corpo di un dialog…
filter f
Fullscreen S Contenuto di uno strato…
fuzzy_score f
match_marks f
on_open_palette f
on_palette_query f
open_confirm f
open_dialog f
open_fullscreen f
open_palette f
open_sheet f
OpenPalette a
OverlayRoot S Vista radice del contenuto
request_close_fullscreen f
root f
Sheet S Contenuto di uno sheet…
Side re
substring_score f
Toast S Notifica in pila in…
toast f
```

## panels · [panels.md](panels.md)

```text
Align re
clamp_pixels f
clamp_position f
clamp_split f
COMPACT_BELOW c
context_menu f
detach_to_window f
DetachedRoot S Radice della finestra di…
FloatingPanel S Pannello flottante
HoverCard S Scheda che compare dopo…
menu_button f
menu_button_open f
menu_dropdown f
menu_from_entries f
menu_item f
menu_item_danger f
menu_separator f
MenuBuilder ty Costruttore delle voci…
MenuEntry E
MenuItemSpec S Una voce di menu…
MenuLabel E Contenuto del bottone…
MenuTrigger S Innesco di un menu
ordered_entries f
Placement re
Popover S Contenuto ancorato a un…
PopoverClose S Chiude il popover da…
PopupMenu re
PopupMenuItem re
SectionItem S Una voce di `SectionNav`
SectionNav S Navigazione di sezioni…
SectionSelected S Evento
Split S Due pannelli separati da…
Tabs S Schede con…
```

## plot · [plot.md](plot.md)

```text
angle f
angle_of f
ANIM_FRAMES c
Arc S Un arco da disegnare, in…
Area S
AreaChart ty Grafico ad aree con…
arrow f
Band S Una serie con incertezza
band_path f
band_runs f
BandChart S Vista con stato
BandRun S Un tratto continuo in…
BarChart S Barre
Bars S Una serie di barre
best_split f
border_width f
Built S Una serie pronta da…
CalendarHeatmap S Vista con stato
Camera S
CENTRE_HOLE c
centre_hole f
centroid f
Chart S Vista con stato
civil_from_days f
clear_of_line f
collapse f
contains f
crossings f
Curve S Arco già in pixel
dash_polyline f
days_from_civil f
decimate_minmax f
DEFAULT_RADIUS c
DENSE_NODES c
Derived S Il grafo da mostrare
Donut ty Ciambella
DonutData S
dot f
DOT_PX c
Drawn S
EdgeSpec S Un arco per la geometria
END_GAP c
endpoint f
extent f
fill_path f
fill_polygon f
fit_radius f
fit_ranges f
Flow S Impulsi in viaggio su un…
ForceLayout S Stato della disposizione
Form T Cosa distingue un…
format_tick f
format_tick_in f
fraction f
fraction_span f
Frame S Posizioni in pixel per…
frame f
frame_with f
GAP_MIN c
Gauge ty Quadrante a 270° con il…
GAUGE_START c
GAUGE_SWEEP c
GaugeData S
Geo S Ciò che le geometrie…
GOLDEN_ANGLE c
GraphEdge S Arco orientato dal nodo…
GraphMap S Vista con stato
GraphMapEvent E Un clic su un nodo…
GraphNode S Nodo
Grid S Griglia a colonne =…
group_center f
grow f
H c
hatch_lines f
heat_cells f
Heatmap S Mappa di calore
HeatRow S Riga della mappa
height_for f
HIST_GAP c
histogram_layout f
id_hash f
Interval S Un intervallo della retta
is_valid f
Kind T Varianti del grafico
label f
label_lines f
LABEL_PX c
label_room f
label_side f
label_step f
layered f
Layout S Rango, posto nel livello…
layout f
Layout S Passo fra due categorie…
layout f
legend f
LegendItem S Una voce di legenda
level_of f
Line S
LINE_H c
line_path f
LineChart ty Grafico a linee
LineMark S Un punto sulla retta
LineRun S Un tratto pieno fra due…
Link S
LinkDiagram S
LinkEnd S Un estremo
LinkLook S Aspetto di un…
LinkRate S Byte al secondo misurati…
localize f
Lod S
Map S Corrispondenza mondo ↔…
MARGIN c
margin_for f
MAX_BAR c
MAX_CELL c
MAX_DOTS c
MAX_LABEL_LINES c
MAX_LABELS c
MAX_PARTICLES c
metric_text f
Metrics S Misure della griglia in…
MetricTile S
MIN_CENTRE_HOLE c
MIN_RADIUS_SHARE c
MIN_RING c
MIN_WIDTH c
Mode E Come si affiancano le…
monotone_controls f
Nearest S Il punto più vicino al…
nearest f
nearest_point f
NetBadge S Distintivo di un nodo
NetEdge S Arco fra due nodi per id
NetEvent E Cosa il componente dice…
NetGraph S Vista con stato
NetLegend S Legenda
NetMode E Disposizione del grafo
NetNode S
NetState S
NetWheel E Cosa fa la rotella sul…
nice_domain f
nice_max f
nice_ticks f
NODE_H c
NODE_W_CAP c
NODE_W_MAX c
NODE_W_MIN c
NodeSpec S Un nodo per la geometria
number_line_layout f
NumberLine S Retta reale con le…
NumberLineLayout S Disposizione calcolata
PAD c
pan_range f
Params S Costanti delle forze e…
pick f
PipelineEnd E Come finisce il percorso
PipelineFlow S Diagramma di una catena…
PipelineStage S Una fase
Plan S Piano di un fotogramma
Plot S Grafico 2D interattivo…
PlotState S
polygon f
preferred_node_w f
Pt ty
Pt ty
quantile_levels f
QUARTER c
Radar S Una serie del radar
RadarChart S Vista con stato
Radial S Esito del modo radiale
radial f
RadialBar ty Barre radiali
RadialData S
Range ty Intervallo `(min, max)`…
rect f
Rect S Rettangolo di un nodo,…
Rect S Rettangolo in pixel…
rect f
reduce f
Ring S Un anello del `RadialBar`
ring f
RING_GAP c
RING_MARGIN c
RING_PX c
ring_radii f
ring_radii_hole f
ring_radii_inset f
Role E Ruolo di un nodo nel…
Round S Vista con stato
ROW c
runs f
Scale S Mappa lineare fra un…
Scene S
sector_points f
seed_pos f
Seg S
Series S Una serie
SeriesStyle E
SHAPES c
Side E Su che lato del vertice…
Slice S Una fetta del `Donut`
slice_spans f
smooth f
snap_x f
Span ty Tratto di una barra…
Span ty
span_bar f
span_contains f
SparkBars S Barre affiancate, una…
Sparkline S
SparkStrip S Striscia di celle, una…
spread f
Spread E Come si scrive la banda…
spread f
stack f
state_spans f
StateKind E Stato di un segmento
StateRow S Riga della timeline
StateTimeline S Timeline di stati
stride f
stroke f
stroke_styled f
STYLES c
super_id f
SUPER_PREFIX c
Target S Un arco da testare
tick_side f
ticks_every f
TickSide E Allineamento…
TIER_GAP c
Tiers S
tiers f
timeline f
Tip ty Intestazione e righe…
to_svg f
Topo S Dati fissi del grafo…
value_at f
value_extent f
vertex f
W c
weekday f
Ymd ty Una data civile `(anno,…
ZOOM_MAX c
ZOOM_MIN c
zoom_range f
```

## presets · [presets.md](presets.md)

```text
athena f
iris f
respiro f
riftgate_mono f
```

## secret · [secret.md](secret.md)

```text
wipe_input f
WipeOnFree S Allocatore che azzera…
```

## system · [system.md](system.md)

```text
follow_window_appearance f
install_system f
SystemOptions S Quanto seguire il sistema
SystemPrefs S Preferenze lette dal…
```

## theme · [theme.md](theme.md)

```text
install f
install_tokens f
Kosmos S Stato globale
replace_theme f
set_accent f
set_accessibility f
set_dark f
set_render_profile f
set_theme_fade f
Theme S L'identità visiva di…
ThemeRecipe S Un tema senza decine di…
ThemeScope S I componenti Kosmos…
window_size f
```

## tokens · [tokens.md](tokens.md)

```text
AppMetrics S Misure di…
BorderTone E Bordo del bottone…
ConsequencesStyle E Stile dell'elenco delle…
contrast f
Controls S Dettagli dei controlli…
DangerStyle E Bottone `Danger`
DotHalo E Alone del pallino di stato
Easing E Curve di movimento
Elevation E Quanto galleggia una…
ErrorStyle E Stato d'errore
Fonts S Famiglie e pesi
Glass E Forma e densità del vetro
hex f
hexa f
HomeDockMetrics S Misure del dock della…
HoverStyle E Risposta all'hover di un…
hue_stops f
Level E Livello di superficie…
ListRowStyle E Righe di `ListRow`
MetricStyle E Tile di misura
MIN_TARGET c
mix f
Motion S Durate del movimento
Oklch S Colore in OKLCH
PageHeaderStyle E Intestazione di `Page`
Palette S Colori semantici di un…
ProgressFill E Riempimento della barra…
qr_colors f
RadiusStep E Raggio scelto fra quelli…
RenderProfile E Quanto può costare il…
SegmentedStyle E Scelte di `Segmented`
Shape S Forma e misure
SortCycle E Giro dell'ordinamento…
Space S Passi della scala
Spacing E Un passo della scala per…
STAGGER_MAX c
StateScale S Quanto un colore si…
ToastStyle E Toast
TypeRole E Ruoli semantici del…
TypeScale S La scala di un preset
TypeStyle S Un gradino della scala
WidthClass E
```

## touch · [touch.md](touch.md)

```text
ActivityPill S Pastiglia di un'attività…
AppGrid S Griglia di `AppIcon` a…
AppIcon S Icona di app
AxisDrag S Posizione di un…
Backdrop S Sfondo sotto il contenuto
BottomSheet S Foglio dal basso con…
Cap E Cosa c'è su un tasto
ColorSwatch S Cerchio pieno del colore…
drag_frame f
drag_state f
DragLayer S Strato invisibile che…
DragStart S Il gesto che sta per…
DragState S Stato di un contenitore…
ENGLISH c
FLING c
GlassSurface S Vetro su un `Backdrop`
HomeDock S Dock flottante in vetro…
ImageViewer S Un'immagine a tutta la…
ImageViewerEvent E Ciò che il visore chiede…
ITALIAN c
KeyboardEvent E Ciò che l'app riceve
KeyboardState S
KeyLayout S Una disposizione
KeySpec S
Layer E
LockClock S Cifre a larghezza fissa…
LONG_PRESS c
Notification S Scheda di notifica per…
NotificationAction S Azione secondaria (o…
NotificationCard S Scheda di notifica in…
Outcome S Effetto di un tasto
PadKey S Grande quanto il…
PadTone E La famiglia del tasto
PageView S Pagine affiancate a…
pick_stop f
PinDots S I pallini del PIN
PinPad S Tre colonne di tasti…
PullToRefresh S Area che scorre e si…
QuickToggle S Riquadro di controllo…
REPEAT_EVERY c
RoundButton S Cerchio di vetro con il…
ROW_UNITS c
rubber_band f
rubber_band_inverse f
SearchPill S Campo di ricerca a…
SelectTile S Campioni di colore,…
Shift E
split_row f
Spring S Molla analitica a…
SwipeAction S Azione scoperta…
SwipeRow S Riga con azioni ai lati
ToggleState E Stato di un `QuickToggle`
TouchKeyboard S Tastiera a schermo da…
TouchSlider S Cursore grande da dito…
VelocityTracker S Velocità del dito dai…
Wallpaper S Sfondo di schermata
```
