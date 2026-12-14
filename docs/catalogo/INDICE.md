# Indice del catalogo di Kosmos

Generato da `scripts/catalogo.py` dai sorgenti: non modificarlo a mano. Una riga per simbolo pubblico (846): nome, tipo (S struct, E enum, T trait, ty type, f fn, c const, a azione gpui, re ri-esportato da gpui-kit) e, per i tipi, l'inizio della doc. Firme, doc intera e metodi nel file della famiglia o con `scripts/api.sh <Simbolo>`; icone in [icone.md](icone.md); nomi che non esistono (Trash2, Text::caption su gpui_kit…) in [non-esiste.md](non-esiste.md); guida d'uso e pattern in `docs/CATALOGO.md`.

## component_colors · [component_colors.md](component_colors.md)

```text
colors f
```

## components · [components.md](components.md)

```text
Accordion S Elenco di sezioni a fisarmonica
AccordionItem S Voce di un `Accordion`
ActionTile S Tessera generatrice
ActionTileGrid S Griglia di `ActionTile` (Quiz, Ripasso…)
AllAssets re
apply_key f
apply_to_keyboard_target f
Assets re
Avatar S Cerchio con le iniziali su un gradiente…
balanced_lines f
Board S Bacheca
BoardCard S Carta di una colonna
BoardColumn S Colonna
BoardMove S Spostamento di una carta
BoardPos S Un posto della bacheca
Breadcrumb S Percorso «Materie › Analisi 1 › Funzioni»
Button S
ButtonSize E
ButtonVariant E
Callout S Avviso in linea (non un toast)
Card S Superficie `surface` con raggio `r_xl`
CardAura E Luce d'angolo di una card
CellGrid S Griglia a celle modificabili
ChatMessage S Messaggio di una chat
ChatPanel S Pannello di conversazione
ChatRole E Chi parla in un `ChatMessage`
check_state f
Checkbox S Casella con etichetta
CheckList S Lista con una casella per riga e la riga…
CheckRow S Riga di una `CheckList`
CheckState E Stato della casella «tutti» di una lista…
ChipGroup S Filtri a **selezione multipla** che…
ChipOption S Una scelta di un `ChipGroup`
clamp_percent f
clean_marks f
Collapsible S Regione che si apre e si chiude in altezza
Combobox S Scelta di una voce da un elenco lungo,…
Composer S Barra di scrittura di una chat
ControlledSlider S Slider **senza entità**: il valore sta…
count_at f
count_value f
CountUp S Numero che conta da quello vecchio al…
Crumb S Voce di un `Breadcrumb`
CrumbSlot E Cosa si disegna di un percorso troppo…
DatePicker S Scelta di una data
DateTile S Tessera data tinta
DiffHunk S Blocco di un diff
DiffView S Diff unificato di sola vista
Dock S Barra galleggiante (a pillola se il tema…
DockItem S Elemento del `Dock`
Dot S Pallino di stato da solo (senza…
Drop E Dove cade il trascinamento
drop_target f
DropZone S Zona dove si rilasciano file dal sistema
eased f
eased_level f
EmptyState S Non c'è niente da mostrare **e lo…
enter_done f
enter_progress f
ErrorState S Qualcosa è andato storto
excerpt f
Expansion S Insieme degli id aperti (stato dell'app,…
Field S Involucro dell'`Input` di gpui-component…
FieldInfo S Che cosa sa un campo di sé stesso, per…
FigureCard S Blocco grafico dentro un messaggio o una…
FigureControl S Un controllo sotto la figura
fit_crumbs f
fit_tool_bar f
flatten f
Flattener S Appiattitore con i buffer di lavoro…
FlipCard S Carta a due facce, fronte e retro come…
FocusGroup S Contenitore «un gruppo, una fermata» per…
force_for f
forced f
ForcedState E Stato imposto a un controllo del nucleo
geoms f
GridCell S Cella
GridColumn S Colonna di una `CellGrid`
GridRow S Riga di una `CellGrid`
Group S Righe (`ListRow`) dentro un unico…
GroupArrows E Le frecce che muovono il focus nel gruppo
has_keyboard_target f
HOLE c
hover_level f
Icon S Icona Lucide
icon f
IconButton S Bottone rotondo con la sola icona (a…
IconName re
IconSource E Da dove viene un'icona
IconTile S Riquadro arrotondato con un'icona su…
info_button f
info_card f
initials f
Ink E Colore del testo scelto fra i tre toni,…
InlineMath ty Disegno di una formula in linea
InputState re
is_keyboard_target f
is_keyboard_target_area f
is_keyboard_target_math f
Kbd S Tasto o scorciatoia in mono
Key S
KeyAction E Cosa succede premendo un tasto
KeyboardDock S Tastiera a schede in un contenitore in…
KeyKind E Aspetto del tasto
KeyTab S Una scheda
LabeledField S Etichetta + controllo + errori + avvisi…
LegendChip S Chip di legenda a pillola (28 px)
lerp f
Levels S Lo stato da disegnare in questo fotogramma
Line E Una riga dell'elenco disegnato
Link S `Link::new("guida", "Apri la…
ListRow S Riga di un elenco
Markdown S `Markdown::new("nota", testo)`
markdown_style f
MarkedText S Testo con le parti trovate (intervalli…
MessageAction S Un bottone-icona della barra di un…
MessageActions S Barra azioni sotto un messaggio
Modifiers S
MoveDown a
MoveLeft a
MoveRight a
MoveUp a
NavItem S Voce della rail
next_hole f
normalize_tag f
NumberInput S Campo numerico con «−» e «+»
ObjectGroup S Gruppo con intestazione (es
ObjectList S Elenco scorrevole di righe e gruppi, con…
ObjectRow S Riga d'oggetto
OnClick ty Gestore di clic comune a bottoni, voci e…
OutputList S Elenco di uscite generate (quiz,…
OutputRow S Riga di una `OutputList`
OverlayCard S Superficie di ciò che galleggia sopra la…
page_slots f
PageSlot E Cosa si disegna in una posizione della…
Pagination S Navigazione fra pagine di dati
Picture S Immagine da un percorso, un indirizzo o…
Pill S Etichetta compatta (badge) con fondo…
press_level f
PREVIEW_W c
PreviewCard S Contenuto della scheda d'anteprima al…
ProgressBar S Barra di avanzamento
ProgressRing S Anello con la percentuale al centro,…
QrCode S Codice QR già calcolato…
RadioGroup S Gruppo di opzioni mutuamente esclusive
Rail S Colonna laterale di larghezza…
range f
RangeBar S Barra a intervallo con punto
RatingOption S Una scelta della riga
RatingRow S Riga di pulsanti pari larghezza a due…
RegionHighlight S Rettangolo evidenziato sopra un'immagine…
ReorderList S Lista riordinabile
ReorderRow S Riga di una `ReorderList`
Row S Riga visibile
row_id f
RowEdge E Barra colorata di 3 px sul bordo sinistro
RowMarker E Forma della pastiglia a sinistra
RowOutline E Contorno della riga
RowState S Tutto ciò che decide l'aspetto di una…
RowStatus E Esito della riga
ScrollArea S
SearchableVec re
SectionHeader S Eyebrow maiuscolo, titolo e un'azione a…
SectionLabel S Occhiello maiuscolo (semibold `fg3`) da…
Segmented S Gruppo di scelte
Select re
select f
select_state f
SelectEvent re
Selection S Selezione per indice di voce, con…
SelectState re
set_forced f
set_keyboard_target f
set_keyboard_target_area f
set_keyboard_target_math f
SettingGroup S Card con titolo (e sottotitolo) che…
SettingLine S Riga di impostazione senza stato proprio
Skeleton S Segnaposto che pulsa (se il tema lo vuole
SkeletonRows S `n` righe alte `row_h` con riquadro…
Slider S Slider sopra `SliderState` di…
SliderEvent re
SliderState re
Spinner S Indicatore di attesa senza fine
split_tags f
spring f
stacks_below f
Stagger S Ingresso a cascata
stagger_delay f
Stat S Numero grande con didascalia sotto
StatRow S Riga di `Stat` distanziate (22 px), che…
StatusDot S Pallino di stato con etichetta
Stepper S Passi di una procedura (wizard) in riga
Subhead S Sottotitolo di sezione dentro una card o…
Switch S Interruttore (alto `Controls::switch_h`,…
SymbolKeyboard S Tastiera a schede
tag_menu f
TagEvent E Cosa è cambiato nei tag
TagField S Campo dei tag
TagMenuItem E Voce del menu di completamento
Template S Un template di testo
Text S Testo con una variante tipografica del…
TextArea S Campo di testo multilinea con altezza,…
TextareaState re
TextEdit S Testo e cursore dopo un tasto
TextTone T Tono del testo dai token, senza colori…
TextVariant E Variante tipografica di `Text`
ThemeToggle S Interruttore chiaro/scuro
TileSize E Taglia di un `IconTile`
Tone E Significato di un colore
tool_active_group f
tool_representative f
ToolBar S
ToolButton S Uno strumento
ToolFit S
ToolGroup S Una famiglia
ToolLabelMode E Quante etichette si mostrano
ToolMeasure S Cosa serve a misurare un gruppo
ToolMetrics S Misure dei gruppi, ricavate dai token…
tooltip f
TourCard S La scheda di una guida a passi
TreeEvent E Eventi emessi dall'albero
TreeItem S Voce dell'albero
TreeItemGeom S Voce vista dalla geometria
TreeSection S Intestazione di un gruppo di radici
TreeView S Albero a righe di altezza fissa,…
Tween S Valore che raggiunge `target` in `dur`,…
TypeStyled T Un ruolo della scala applicato a un…
use_example_visible f
VariantSpec S Come una variante si traduce in ruolo,…
veil_edges f
VeilLevel E Livello dello sfondo su cui poggia l'area
visible_note f
```

## data · [data.md](data.md)

```text
Cell E Contenuto di una cella
Column S Colonna di una `DataTable`
ColumnKind E
DataTable S Tabella virtualizzata
DataTableEvent E Evento di `DataTable`
format_number f
format_number_in f
RowActions ty Azioni visibili solo sulla riga sotto il…
RowBackground S Lo spazio sotto le righe
RowOptions S Opzioni della tabella a righe interattive
Selection S Selezione per **chiave di riga** (non…
SelectionChanged S Cambia la selezione della tabella a…
sort_order f
StringRows S Righe di testo
TableSource T I dati di una tabella
Variable S Una variabile dell'area di lavoro (stile…
VariableSelected S Variabile scelta
VariablesPanel S Elenco nome / valore / tipo / dimensioni…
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
```

## input_insert · [input_insert.md](input_insert.md)

```text
input_insert f
```

## inspect · [inspect.md](inspect.md)

```text
clear f
dump_on_env f
Inspect T Aggiunge a un elemento il suo nodo…
is_active f
Node S Un nodo registrato nell'ultimo fotogramma
nodes f
Probe S Ciò che un componente dichiara di sé
Role E Ruolo di un nodo, sul modello di ARIA
set_active f
to_json f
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
History S Righe inviate, più recente in coda
Line E
Param S
ParamEvent E
ParamInspector S
ParamRow S
ParamSpec S Un parametro di qualunque tipo
ParamValue E Valore di un parametro, uguale per ogni…
parse_number f
Scale E Come il valore percorre lo slider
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
ChartLabels S Schede al passaggio e legende dei grafici
CommonLabels S Testi condivisi da più componenti
ConfirmLabels S Default di `Confirm` e `open_confirm` (i…
DataViewLabels S
FieldLabels S `Field` e `FieldInfo`
fill f
InspectorLabels S `ParamInspector`, `ValueRow`, `Param`
KeyboardLabels S `SymbolKeyboard`
Labels S Tutti i testi dei componenti e il…
MasterDetailLabels S
ObjectListLabels S `ObjectRow` e `ObjectList`
PaletteLabels S
PanelLabels S
set_labels f
ShellLabels S `AppShell`
TimelineLabels S
ToolGridLabels S `ToolGrid` (launcher)
TransportLabels S
VariablesLabels S
WorkbenchLabels S `Workbench`
```

## math_edit · [math_edit.md](math_edit.md)

```text
AutoCommand S Parola che, appena digitata per intero,…
Cursor S Posizione
Doc S
FUNCTION_NAMES c
GlyphStyle E Ruolo tipografico di un carattere
Insert E
ItemBox S Un nodo di una riga
Layout S
layout f
MathField S
MathFieldEvent E Cosa il campo comunica a chi lo possiede
MathFieldState S
MathSyntax T La semantica, data dall'app
Measure T
Motion E
Node E
PlainSyntax S
Rect S
Row S
RowBox S Una riga (radice o casella)
Shape S
ShapeKind E
to_latex f
Wrap E Cosa finisce nella prima casella
```

## modules · [modules.md](modules.md)

```text
apply_filters f
AppShell S Guscio dell'app
Back a
bind_navigation_keys f
bind_navigation_keys_in f
bind_side_dock_key f
Breakpoint E Classe di larghezza **del contenitore**…
breakpoint f
CalCategory S Una categoria filtrabile (materia, corso)
CalDate S Data del calendario gregoriano
Calendar S Entità calendario
CalendarEvent E Notifiche all'app (`cx.subscribe`)
CalEvent S Un evento dell'app
CalLabels S Testi visibili
CalLegendItem S Una voce della legenda dei tipi di evento
CalMoment S Istante
CalRange S Intervallo `[start, end)`
CalView E
CANVAS_MIN c
CanvasWorkspace S
CardGrid S Griglia di card uniformi
Center S Contenuto centrato con larghezza massima…
center_coach f
chip_counts f
clamp_dock_width f
Cluster S Riga di elementi che vanno a capo quando…
Coach S Dove va la scheda
Col S Una cella di `Grid`
COLLAPSED_W c
content_width f
Cover S Copertina
Dashboard S Pagina di sintesi
dashboard_plan f
dashboard_plan_with f
DashPlan S Come la dashboard si dispone a una…
DashSection S Sezione di una dashboard
DataView S Barra filtri (ricerca, chip, «N di M»)…
DEFAULT_DEPTH c
docked_width f
DRAWER_BELOW c
drawer_width f
EventKind E Come si disegna un evento
Extent E Misura fissa
field_span f
filter_items f
filter_tools f
FilterChip S Chip di filtro a scelta multipla
fit_sides f
format_clock f
Forward a
Frame S Cornice
Gesture E Gesto forte
Grid S Griglia a 12 colonne di larghezza…
grid_columns f
Guide S Contenuto della guida
GuideExample S Esempio guidato
GuideMode E Dove sta la guida «Come si usa»
GuideSection S Sezione libera della guida
HistoryEntry S
Inset S Blocco con padding (`div().pt_2()`,…
inspector_shown f
InspectorPlacement E Dove stanno i campi dello strumento
Items E Allineamento sull'asse trasversale…
Justify E Distribuzione sull'asse principale…
Layer S Strato
LEFT_W c
ListCell E Cella di colonna
ListItem S Voce dell'elenco
ListStatus S Stato dell'elenco dato dall'app, al…
MasterDetail S Elenco a sinistra e dettaglio a destra…
MasterDetailEvent E
MasterDetailMove S
MasterDetailSelection S Selezione
MasterDetailToggle S
MasterRowState S Stato di riga dell'app
MetricRow S Riga di tile (di norma `MetricTile`, o…
MiniMonth S Utilizzabile da solo o accanto a un…
MiniMonthEvent E
month_grid f
NavHistory S Pila di rotte con indietro e avanti,…
next_item f
now_line_index f
NumberSpec S Parametri di un campo numerico di…
on_navigate f
on_toggle_side_dock f
Page S Pagina
PageHeader S Intestazione di pagina da sola
PageState E Cosa mostra il corpo della pagina
PANE_CENTER_MIN c
pane_width f
PaneEdge E Lato del pannello
Panel S Slot generico della griglia dei…
PANEL_DEFAULT c
PANEL_MAX c
PANEL_MIN c
panel_mode f
PanelMode E Come si mostrano i pannelli dei risultati
PanelPlacement E Come si mostra il pannello sinistro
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
Row S Riga di figli (`div().flex()`)
SchemaEvent E
SchemaLabels S
SchemaSection S
scrim_rects f
Scroll S Colonna che scorre
Section S Sezione di navigazione del guscio
SettingChanged S Evento del modulo
SettingControl E Controllo di una riga di impostazioni
SettingRow S
SettingScope E
SettingsForm S Sezioni con titolo e descrizione, righe…
SettingSpec S Voce di catalogo
SettingsSchema S Da schema
SettingsSection S
SettingValue E
shell_layout f
ShellLayout E Come il guscio dispone la navigazione
SIDE_DOCK_MAX c
SIDE_DOCK_MIN c
SIDE_DOCK_W c
Sidebar S Aside a larghezza fissa `side_w` +…
sidebar_stacked f
SideDock S Dock destro
SidePane S Un pannello laterale comprimibile
SideSize S Un laterale ridimensionabile
Spacer S Prende lo spazio libero del genitore…
Span S Colonne occupate (su 12) per breakpoint
Stack S Colonna di blocchi a tutta larghezza con…
Step S Un passaggio di calcolo
Switcher S Riga che diventa colonna quando il…
switcher_stacked f
TaskState E Stato dell'azione lunga di una riga…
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
TourLabels S Testi dei pulsanti e del contatore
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
Confirm S Conferma con titolo, spiegazione e,…
confirm f
Dialog S Contenuto di un dialog modale
DialogAction S Bottone del piede del dialog
DialogCard S Il corpo di un dialog (titolo,…
filter f
Fullscreen S Contenuto di uno strato a tutto schermo…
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
Sheet S Contenuto di uno sheet laterale
Side re
substring_score f
Toast S Notifica in pila in basso a destra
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
DetachedRoot S Radice della finestra di sistema di un…
FloatingPanel S Pannello flottante
HoverCard S Scheda che compare dopo una sosta del…
menu_button f
menu_button_open f
menu_dropdown f
menu_from_entries f
menu_item f
menu_item_danger f
menu_separator f
MenuBuilder ty Costruttore delle voci di un menu
MenuEntry E
MenuItemSpec S Una voce di menu descritta come dato
MenuLabel E Contenuto del bottone che apre un menu
MenuTrigger S Innesco di un menu
ordered_entries f
Placement re
Popover S Contenuto ancorato a un elemento, aperto…
PopoverClose S Chiude il popover da dentro il suo…
PopupMenu re
PopupMenuItem re
SectionItem S Una voce di `SectionNav`
SectionNav S Navigazione di sezioni ad ancora
SectionSelected S Evento
Split S Due pannelli separati da una maniglia…
Tabs S Schede con sottolineatura d'accento…
```

## plot · [plot.md](plot.md)

```text
angle f
angle_of f
ANIM_FRAMES c
Arc S Un arco da disegnare, in px dal centro
Area S
AreaChart ty Grafico ad aree con gradiente
arrow f
Band S Una serie con incertezza
band_path f
band_runs f
BandChart S Vista con stato
BandRun S Un tratto continuo in pixel locali…
BarChart S Vista con stato come `AreaChart`
Bars S Una serie di barre
best_split f
border_width f
Built S Una serie pronta da disegnare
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
ForceLayout S Stato della disposizione
Form T Cosa distingue un grafico ad archi…
format_tick f
format_tick_in f
fraction f
fraction_span f
Frame S Posizioni in pixel per una data larghezza
frame f
frame_with f
GAP_MIN c
Gauge ty Quadrante a 270° con il valore al centro
GAUGE_START c
GAUGE_SWEEP c
GaugeData S
Geo S Ciò che le geometrie sanno del grafo
GOLDEN_ANGLE c
GraphEdge S Arco orientato dal nodo `from` al nodo…
GraphMap S Vista con stato
GraphMapEvent E Un clic su un nodo emette il suo id
GraphNode S Nodo
Grid S Griglia a colonne = settimane (da…
group_center f
grow f
H c
height_for f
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
Layout S Rango, posto nel livello e archi…
layout f
Layout S Passo fra due categorie e larghezza di…
layout f
legend f
LegendItem S Una voce di legenda
level_of f
Line S
LINE_H c
line_path f
LineChart ty Grafico a linee
LineMark S Un punto sulla retta
LineRun S Un tratto pieno fra due frazioni della…
Link S
localize f
Lod S
Map S Corrispondenza mondo ↔ riquadro
MARGIN c
margin_for f
MAX_BAR c
MAX_CELL c
MAX_DOTS c
MAX_LABEL_LINES c
MAX_LABELS c
metric_text f
Metrics S Misure della griglia in pixel locali al…
MetricTile S
MIN_CENTRE_HOLE c
MIN_RADIUS_SHARE c
MIN_RING c
MIN_WIDTH c
Mode E Come si affiancano le serie in una…
monotone_controls f
Nearest S Il punto più vicino al bersaglio
nearest f
nearest_point f
NetBadge S Distintivo di un nodo
NetEdge S Arco fra due nodi per id
NetEvent E Cosa il componente dice all'app
NetGraph S Vista con stato
NetLegend S Legenda
NetMode E Disposizione del grafo
NetNode S
NetState S
NetWheel E Cosa fa la rotella sul grafo
nice_domain f
nice_max f
nice_ticks f
NODE_H c
NODE_W_CAP c
NODE_W_MAX c
NODE_W_MIN c
NodeSpec S Un nodo per la geometria
number_line_layout f
NumberLine S Retta reale con le soluzioni di una…
NumberLineLayout S Disposizione calcolata
PAD c
pan_range f
Params S Costanti delle forze e del raffreddamento
pick f
Plan S Piano di un fotogramma
Plot S Grafico 2D interattivo sopra un…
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
Range ty Intervallo `(min, max)` in unità dei dati
rect f
Rect S Rettangolo di un nodo, relativo…
Rect S Rettangolo in pixel locali all'area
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
Role E Ruolo di un nodo nel fotogramma rispetto…
Round S Vista con stato
ROW c
runs f
Scale S Mappa lineare fra un intervallo di dati…
Scene S
sector_points f
seed_pos f
Seg S
Series S Una serie
SeriesStyle E
SHAPES c
Side E Su che lato del vertice si scrive…
Slice S Una fetta del `Donut`
slice_spans f
smooth f
snap_x f
Span ty Tratto di una barra sull'asse dei…
Span ty
span_bar f
span_contains f
SparkBars S Barre affiancate, una per valore
Sparkline S
SparkStrip S Striscia di celle, una per valore (0 =…
spread f
Spread E Come si scrive la banda in una scheda
spread f
stack f
stride f
stroke f
stroke_styled f
STYLES c
super_id f
SUPER_PREFIX c
Target S Un arco da testare
tick_side f
ticks_every f
TickSide E Allineamento dell'etichetta di una tacca x
TIER_GAP c
Tiers S
tiers f
timeline f
Tip ty Intestazione e righe `(tinta, nome,…
to_svg f
Topo S Dati fissi del grafo (cambiano solo con…
value_at f
value_extent f
vertex f
W c
weekday f
Ymd ty Una data civile `(anno, mese 1-12,…
ZOOM_MAX c
ZOOM_MIN c
zoom_range f
```

## presets · [presets.md](presets.md)

```text
athena f
riftgate_mono f
```

## system · [system.md](system.md)

```text
follow_window_appearance f
install_system f
SystemOptions S Quanto seguire il sistema
SystemPrefs S Preferenze lette dal sistema in un istante
```

## theme · [theme.md](theme.md)

```text
install f
install_tokens f
Kosmos S Stato globale
set_accessibility f
set_dark f
Theme S L'identità visiva di un'app
window_size f
```

## tokens · [tokens.md](tokens.md)

```text
BorderTone E Bordo del bottone secondario
ConsequencesStyle E Stile dell'elenco delle conseguenze di…
contrast f
Controls S Dettagli dei controlli che cambiano da…
DangerStyle E Bottone `Danger`
DotHalo E Alone del pallino di stato
Easing E Curve di movimento
Elevation E Quanto galleggia una superficie
ErrorStyle E Stato d'errore
Fonts S Famiglie e pesi
hex f
hexa f
HoverStyle E Risposta all'hover di un controllo…
Level E Livello di superficie della palette,…
ListRowStyle E Righe di `ListRow`
MetricStyle E Tile di misura
mix f
Motion S Durate del movimento
PageHeaderStyle E Intestazione di `Page`
Palette S Colori semantici di un aspetto (chiaro o…
ProgressFill E Riempimento della barra di avanzamento…
qr_colors f
RadiusStep E Raggio scelto fra quelli della forma (o…
SegmentedStyle E Scelte di `Segmented`
Shape S Forma e misure
SortCycle E Giro dell'ordinamento della tabella a…
Space S Passi della scala
Spacing E Un passo della scala per nome, per le…
STAGGER_MAX c
StateScale S Quanto un colore si sposta verso il…
ToastStyle E Toast
TypeRole E Ruoli semantici del testo, dal più…
TypeScale S La scala di un preset
TypeStyle S Un gradino della scala
```
