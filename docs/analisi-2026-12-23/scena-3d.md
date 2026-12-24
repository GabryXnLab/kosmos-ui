# Fase `scena-3d`: fondamenta (2026-12-23)
Etichette di `CRITERI.md`: **[V]** letto alla fonte, **[M]** misurato da noi, **[P]** pubblicato da altri, **[I]**
inferenza, **[N]** cercato e non trovato. Nessuna build fatta: L1 **non è provato**. Sigle dei percorsi: `gpui/` =
`gpui-pre-0.3.14/src`, `gwgpu/` = `gpui-pre-wgpu-0.3.14/src` (registro di cargo). Asse 14 di Kosmos oggi: **0** [V].

## Decisione in breve
1. **Motore**: codice nostro su `wgpu` 30, dietro un'interfaccia senza tipi di wgpu. **kiss3d 0.47** è il metro di
   confronto e il ripiego: copre già quasi tutti i bisogni e disegna senza finestra. Bevy no (peso).
2. **Integrazione**: L1 (fuori schermo, rilettura asincrona, `paint_image`), su un thread di resa con device proprio.
   L2 non è possibile da fuori con `gpui-pre`: serve una modifica al renderer.
3. **L0** è lavapipe con lo stesso codice, non un secondo rasterizzatore.
4. **Prima voce**: la prova usa-e-getta sul PC di casa; il motore si scrive solo dopo il suo esito (§4).

## 1. Bisogni veri
### Talos (robot, scena rigida)

| Fatto | Evidenza |
|---|---|
| Scena = oggetti (mesh, posa, colore), frecce, dichiarazioni testuali | [V] `talos-scena/src/scena.rs`, `struct Oggetto`, `Freccia`, `Scena` |
| Mesh oggi: parallelepipedi da 8 vertici e 12 triangoli, più aste per le gambe | [V] `Mesh::parallelepipedo`; `talos-vista/src/mondo.rs:522-535` |
| 10 voci `[[monta]]` per variante, quindi poche decine di mesh; le «~200» della richiesta sono una previsione | [V] `varianti/agile.toml`, `pesante.toml`; [I] il resto |
| Fisica a 1 kHz (`DT_S = 1e-3`) su un thread suo; la vista copia l'ultima istantanea sotto un lock | [V] `mondo.rs`, `conduttore.rs:55-115` |
| Vista attuale: suolo 40×40 m, una luce direzionale con ombre, camera, testo | [V] `talos-vista/src/finestra.rs:200-250` |
| Bevy 0.20 fuori schermo a 1280×720 sul PC di casa: prova con minimo 30 fps per 300 s dichiarata superata; gli fps veri non sono registrati | [V] `handoff/fase-2/voci.json` F2-08 |

Z in alto, `f64`. Servono: pose dal produttore più veloce dello schermo (vale l'ultima), frecce scalate, colore per vertice (tensioni),
suolo, ombre, selezione, etichette. Non servono skinning né morph.

### Morphe (Fiocco e Gunter)
Letto dai GLB consegnati, `personaggi/*/out/*.glb` [M]:

| Misura | Fiocco | Gunter |
|---|---|---|
| Triangoli / vertici | 78.154 / 39.962 | 61.080 / 31.133 |
| Primitive / materiali | 28 / 16 | 13 / 8 |
| Giunti (una pelle) / influenze per vertice | 21 / 4 | 19 / 4 |
| Morph per mesh, massimo | 19 (becco); 8 occhi; 2 corpo | 19; 0; 2 |
| Clip / canali per clip | 13 / 63 | 14 / 57 |

- I morph spostano posizione **e** normale; accessor sparsi 213 e 50, da saper leggere; clip LINEAR e STEP [M].
- Estensioni usate, non richieste: `KHR_materials_specular` (colore speculare 1,4 e 1,6, sopra 1) e `KHR_materials_ior`
  (1,45), solo sull'occhio [M]. Tutti i materiali sono a doppia faccia, metallicità 0; `shine` di Fiocco è emissivo [M].
- Tetto del contratto: 80.000 triangoli (`tools/controlla.py:203`); LOD ≤ 20.000 previsto da V10, non fatto [V].
- V11 chiede skinning, morph, clip e contratto in Kosmos (`gunter/PIANO.md:30`) [V]. La richiesta aperta copre solo Talos:
  `fiocco/README.md` dice che quella per l'avatar **non è scritta** [V].
- Aspetto di riferimento (`viewer/index.html:125-143`) [V]: ACES filmico, sRGB, `RoomEnvironment` filtrato (0,04), luce
  emisferica 0,9, sole 2,0, ombre PCF morbide. Senza ambiente riflesso occhi e becco non possono combaciare [I].

**Formule da riprodurre** (`viewer/runtime.js`) [V]:

| Cosa | Regola | Riga |
|---|---|---|
| Ordine del fotogramma | annulla correzioni, moto, mixer, `takes`, ammicco, voce, preset, bocca, espressioni, sguardo, morph | 201 |
| Smorzamento | `1 − exp(−k·dt)`; k = 8 sguardo, 30/14 ampiezza che sale/scende, `3/blend` visemi | 26, 397, 567 |
| Overlay | additivo rispetto a `rest`; `takes` sostituisce le ossa (slerp col peso) | 251, 286 |
| Ammicco | sale in 0,06 s, chiuso fino a 0,10, apre fino a 0,20; intervallo 2-6 s | 457 |
| Preset | peso lineare in `fade`; contributi sommati | 470, 492 |
| Morph finale | `clamp(utente + contributi, 0, 1)`; soppressi `·(1−b)`; ammicco `max(v, b)` | 534 |
| Sguardo | quote per osso in `look.bones`; limite sulla **somma** con gesti e preset; Eulero YXZ nello spazio del personaggio | 559, 567 |
| Contorno | scafo invertito: normale × 0,004 m, facce posteriori | 627 |
| Moto | rotazione 6 rad/s, passo se l'errore è < 0,6 rad, arrivo a 2 cm | 780 |

In Kosmos va la parte generica (mixer, additivo, sostituzione per ossa, morph per nome, contorno, collisori). Visemi,
preset e sguardo dipendono dal contratto di Morphe: vanno in un crate di quel repo (regola «componenti generici»).

### Athena (grafici 3D)
Codice: `apps/athena-desktop/src/screens/tools/canvas3d.rs` e `crates/athena-geo/src/space/`; `area3d/` è solo l'area di
lavoro attorno. `graph-workspace-3d` come nome non esiste nel codice letto [N].

- **Tutto CPU, algoritmo del pittore**: ogni triangolo proiettato, ombreggiato piatto, ordinato per profondità media e
  dipinto come poligono 2D di GPUI (`scene3.rs:126`, `canvas3d.rs:251-275`) [V]. La lista si rifà a ogni disegno.
- Disegna superfici, curve, frecce, assi con numeri, linee di flusso, mesh con colore per triangolo, punti, sfere
  (dischi), etichette (`mesh.rs`, `enum Item3`) [V].
- Limiti: superficie ≤ 120×120 celle, cioè 28.800 poligoni (`mesh.rs:11`) [V]; superfici che si intersecano ordinate male,
  nessuna normale liscia né ombra [I dal codice]; il clic prova ogni triangolo e solo le superfici (`pick.rs`) [V].
- «Pochi ms» è un commento per poche migliaia di poligoni, **non una misura** (`canvas3d.rs:2`) [V].
- Servono: profondità vera, normali lisce, trasparenza, colore per vertice, linee a spessore in pixel, scala diversa per
  asse (`box_scale`), punto colpito in coordinate dei dati, resa solo quando la camera si muove.

**Unione**: base = mesh, istanze, colore per vertice, profondità, MSAA, linee, frecce, etichette, pose da un altro thread,
selezione (oggetto, collisore, punto). Feature `gltf` = pelle, morph, clip. L3 = ombre morbide e ambiente riflesso.

## 2. Motori
Versioni, date, licenze e dipendenze dirette da `crates.io/api/v1/crates/<nome>` (e `/<versione>/dependencies`);
attività da `api.github.com/repos/<repo>`; tutto letto il 2026-12-23 [V]. «Dip.» = dirette obbligatorie, tutti i target.

| Motore | Versione, data | wgpu | Licenza | Dip. | Fuori schermo | Skin / morph / glTF | Ombre / PBR | Manutenzione |
|---|---|---|---|---|---|---|---|---|
| **wgpu nudo** | 31.0.1, 2026-12-05; noi 30.0.1 | è lui | MIT/Apache | già in `Cargo.lock` | sì | da scrivere (`gltf` 1.4.1 per leggere) | da scrivere | molto attiva |
| **kiss3d** | 0.47.0, 2026-10-04 | ^30 | BSD-3 | 26, `winit` compreso | sì, `OffscreenSurface`; rilettura non bloccante dalla 0.45.1 | sì / sì, 64 / sì | sì / sì | push 2026-12-06 |
| **Bevy** | 0.20.1, 2026-10-28 | ^30 | MIT/Apache | `bevy_render` 53, `bevy_pbr` 36 | sì, esempio ufficiale | sì, 256 giunti / sì, 256 / sì | sì / sì | push di oggi |
| **renderling** | 0.4.9, 2024-09-20; ramo principale 0.6.0 | ^22; ramo ^30 | MIT/Apache | 17 | sì | sì / sì / sì | sì / sì | push 2026-11-24, crate vecchio |
| **Fyrox** | 1.0.1, 2026-03-28 | no: OpenGL (`glow`) | MIT | 47 | non verificato | glTF sì; altro non verificato | non verificato | push 2026-12-22 |
| **three-d** | 0.19.0, 2026-04-17 | no: `glow` | MIT | 6 | non verificato | **no / no** (issue 307 e 308 aperte) / sì | non verificato | push di oggi |
| **rend3** | 0.3.0, 2022-02-12 | ^0.12 | MIT/Apache/Zlib | 23 | non verificato | non verificato | non verificato | **archiviato** |
| **Filament (FFI)** | 1.82.0, 2026-12-14 | no: Vulkan/GL/Metal/WebGPU | non riletta | C++ da compilare | non verificato | sì / sì / sì | sì / sì | attiva; i legami Rust `filament` 0.1.3 hanno 45 scaricamenti recenti |
| **blade-render** | 0.6.0, 2026-09-06 | no: `blade-graphics` | MIT | non contate | non verificato | non verificato | rasterizza e traccia raggi | push 2026-12-13 |

Fonti per le caselle: [kiss3d, CHANGELOG](https://github.com/dimforge/kiss3d/blob/master/CHANGELOG.md) (0.42, 0.44,
0.45.1, 0.46, 0.47); [Bevy, headless_renderer](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/app/headless_renderer.rs),
`bevy_pbr-0.20.1/src/render/skin.rs:28`; [renderling, README](https://github.com/schell/renderling);
[three-d 307](https://github.com/asny/three-d/issues/307) e [308](https://github.com/asny/three-d/issues/308);
[Filament, README](https://github.com/google/filament). **Memoria pubblicata**: non cercata a fondo, nessun dato
raccolto per nessun motore; la dà la prova.

**Bevy nel dettaglio.** Tre strade: app senza finestra (`WinitPlugin` spento, come già in Talos), sotto-app, solo
`bevy_render`. L'ultima perde `bevy_pbr`, cioè ciò per cui la si prende [I]. Accetta un device esterno
(`RenderCreation::Manual`, `bevy_render/src/settings.rs:222`) [V], utile per L2. Peso [M]: `cargo tree` di `talos-vista`
passa da **66 a 511 righe** uniche con la feature `finestra` (che include finestra, testo e gamepad: è un massimo).

**Precedenti su GPUI**: [r4ai/bevy-gpui](https://github.com/r4ai/bevy-gpui) fa proprio L1 con Bevy 0.19 e riporta 1-2
fotogrammi di ritardo e ~500 MB/s a 1080p60 [P, macchina non detta]; lo giudica adatto agli strumenti e non ai giochi.
[GPUI-3D](https://github.com/RandazzoMaxime/GPUI-3D) fa L2 su un fork; Linux «untested» [V].

### Decisione: wgpu nostro, con kiss3d come metro
- **Perché**: il bisogno è stretto (una luce con ombra, un materiale, 4 influenze, 19 morph, linee) e abbiamo due
  personaggi come prova; `wgpu` è già compilato con GPUI, quindi il crate aggiunge poco oltre a `gltf` e `glam`; il
  thread, il device e la rilettura restano sotto controllo nostro, ed è lì che si decide la fluidità. Dimensione attesa
  2.500-3.500 righe più gli shader [I].
- **Perché non kiss3d subito**: `winit` obbligatorio accanto alla finestra di GPUI; contesto globale per thread
  (`src/context/context.rs:12`), quindi device e ciclo di vita non nostri; versione di wgpu decisa da loro.
- **Quando si cambia idea**: se SC-05 e SC-08 insieme superano il doppio delle righe attese, o la fedeltà di SC-10 non
  passa dopo tre tentativi, si mette kiss3d dietro la stessa interfaccia. Le voci 02, 03, 04, 06 restano valide.
- **Versione di wgpu**: con L1 il nostro device è separato, quindi due versioni potrebbero convivere al costo di
  compilarne due. L2 invece la vuole **identica**. wgpu 31 è già uscito: chi si sposta per primo rompe L2, non L1 [I].

## 3. Integrazione con GPUI
### Cosa fa `paint_image` a ogni fotogramma nuovo [V]
1. `RenderImage` è BGRA a 8 bit, con id nuovo a ogni `new` e dati privati: non si aggiorna, se ne crea una nuova
   (`gpui/assets.rs:43-75`).
2. Il primo `paint_image` chiede il posto in atlante (`gpui/window.rs:5547`). Lato minimo 1024: a 1280×720 nasce una
   texture 1280×1024 (`gwgpu/wgpu_atlas.rs:184-200`).
3. I byte vengono copiati anche se già in BGRA (`_ => bytes.to_vec()`, riga 391), poi `queue.write_texture` li ricopia
   nella memoria di passaggio (riga 268).
4. `drop_image` (`gpui/window.rs:5669`) libera il posto; se la texture resta vuota viene **distrutta** (riga 140).

Conseguenze [I]: sopra ~1024 px ogni fotogramma 3D crea e distrugge una texture; sotto, sta nell'atlante con icone e
immagini. Senza `drop_image` la memoria cresce di 5,2 MB a fotogramma a 1280×720. La vecchia immagine va tolta **un
fotogramma dopo**: una vista in cache che la cita ancora la salta e lampeggia (commento a `get_texture_info`, riga 83).
Ogni fotogramma 3D fa ridisegnare la finestra: la PR sul ridisegno parziale è chiusa
([zed 62455](https://github.com/zed-industries/zed/pull/62455)) [V].

### L1: percorso e costi
`thread di resa: disegno → copia in buffer (3 a rotazione) → map_async → copia in Vec → RenderImage → canale`
`thread UI: paint_image(nuova) → copia dell'atlante → write_texture; drop_image(precedente) al giro dopo`

Una copia di memoria sul thread di resa e due su quello della UI, più due copie sulla GPU. Costo di **una** copia [M,
2026-12-23, Python `bytearray`, 60 giri, p50 / p95 in ms, allocazione nuova]:

| Formato | MB | PC di casa (carico 0,6) | build-server (carico 31) | 3 copie sul PC di casa, p50 |
|---|---|---|---|---|
| 1280×720 | 3,7 | 0,27 / 1,01 | 0,31 / 2,15 | ~0,8 ms |
| 1920×1080 | 8,3 | 1,18 / 2,22 | 0,80 / 3,11 | ~3,5 ms |
| 2560×1440 (= 1280×720 a 2x) | 14,7 | 2,16 / 2,72 | 1,51 / 4,87 | ~6,5 ms |

Non è la misura di L1: mancano GPU, creazione della texture e attese. Dice che a 1280×720 le copie non sono il
problema e che a 2x diventano la voce principale.

- **Memoria mappata**: kiss3d ha guadagnato ~18× nella lettura copiando prima le righe in memoria normale, perché il
  buffer era *write-combined* [P, CHANGELOG 0.45.1]. wgpu-hal chiede `HOST_CACHED` per le letture
  (`wgpu-hal-30.0.1/src/vulkan/device.rs:925`) [V]; cosa dia RADV sulla Vega va misurato.
- **Righe**: wgpu le vuole allineate a 256 byte; la larghezza di resa si arrotonda a multipli di 64 px e si salta la
  ricomposizione.
- **Latenza attesa**: 1-2 fotogrammi (17-33 ms a 60 Hz) [I, coerente con bevy-gpui]. Accettabile per orbita e robot.
  Le etichette ancorate si disegnano con la camera **del fotogramma mostrato**, non con l'ultima, o scivolano sulla scena.
- **Memoria attesa** a 1280×720 [I, conto]: MSAA 4× colore e profondità 29,5 MB, ombra 2048² 16,8, buffer 11, atlante
  10,5, immagini 7,4, risoluzione 3,7: **~79 MB** più mesh e driver.
- **HiDPI**: scala di resa 1,0-2,0 decisa dal tempo misurato; in movimento può scendere, da fermo torna piena.
- **A riposo**: niente fotogrammi se scena, camera e dimensione non cambiano.

### L2: texture condivisa

| Variante | Fattibile oggi? | Evidenza |
|---|---|---|
| Stesso device | **no**: `GpuContext` sta nei client Linux, `Window` dà solo `gpu_specs` | [V] `gpui-pre-linux/.../x11/client.rs:198`, `gpui/window.rs:7466` |
| dma-buf | **no** senza modifiche: wgpu-hal importa (`texture_from_dmabuf_fd`, `device.rs:525`) ma il device di GPUI chiede solo `DUAL_SOURCE_BLENDING` | [V] `gwgpu/wgpu_context.rs:438-478` |
| Disegno della superficie | **no**: `PrimitiveBatch::Surfaces(_) => {}` su Linux; `paint_surface` solo Apple | [V] `gwgpu/wgpu_renderer.rs:1546`, `gpui/window.rs:5649` |
| Upstream in Zed | improbabile a breve: PR 60573 (compositore esterno, 2.186 righe) chiusa in attesa della discussione; PR 42905 (shader propri) chiusa «without a Zed use case» | [V] [60573](https://github.com/zed-industries/zed/pull/60573), [discussione 60572](https://github.com/zed-industries/zed/discussions/60572), [42905](https://github.com/zed-industries/zed/pull/42905) |
| **gpui-ce** | **c'è già**: elemento `Surface` di wgpu per Linux unito il 2026-06-07 (304 righe) | [V] [gpui-ce 39](https://github.com/gpui-ce/gpui-ce/pull/39) |

`gpui-ce` è un'altra famiglia di crate: adottarlo significa lasciare `gpui-kit`, decisione fuori da questa fase. La PR 39
è però la patch più piccola da studiare e da proporre a chi mantiene `gpui-pre` (invio solo col sì del proprietario).

**L1b, superficie sorella.** `Window` espone le maniglie di finestra e schermo (`gpui/window.rs:8112-8123`) [V]: si può
creare una sottosuperficie Wayland con swapchain nostra, zero copie e ritmo proprio. Sotto la finestra serve un «buco»
trasparente; sopra, copre menu e dialoghi. Niente angoli arrotondati né opacità di GPUI, ridimensionamento da
sincronizzare, X11 da trattare a parte (finestra figlia, sempre sopra). GPUI non usa sottosuperfici [V, 0 occorrenze].
Riserva per il tutto schermo di Talos, non strada principale.

### L0: host senza GPU
GPUI su Linux ha bisogno di un adattatore Vulkan o GL (`wgpu_context.rs:492`) [V]: dove si apre la finestra, wgpu
c'è. Sul server ARM è lavapipe, già usato da `scatta.sh`. Un rasterizzatore a mano servirebbe solo senza finestra e
senza Mesa: nessun caso nostro. **L0 = stesso codice, adattatore software dichiarato, scala 0,5, ombre e MSAA spenti,
resa solo su richiesta.** Costo su lavapipe: non misurato.

### Come fanno gli altri
egui-wgpu 0.38.1 disegna nel proprio passaggio (`CallbackTrait`) o registra una texture
([renderer.rs](https://github.com/emilk/egui/blob/main/crates/egui-wgpu/src/renderer.rs)); Iced 0.14 dà device e coda a un
trait `Primitive` ([primitive.rs](https://github.com/iced-rs/iced/blob/master/wgpu/src/primitive.rs)); Slint 1.19.1 mette la
versione di wgpu nel nome della feature, `unstable-wgpu-30` e `-31`
([Cargo.toml](https://github.com/slint-ui/slint/blob/master/api/rs/slint/Cargo.toml)) [V]. Tutti condividono il device: L1 ci
porta a parità di funzioni sull'asse 14, non di costo.

## 4. Proposta
### Architettura
Due crate facoltativi; `kosmos` non dipende da nessuno dei due.

- **`kosmos-scene-core`**: `scene`, `mesh`, `camera`, `pick`, `anim`, `mailbox`, `gltf` (feature). Dipende da `glam` e, a
  scelta, `gltf`; **né GPUI né wgpu**.
- **`kosmos-scene`**: `view`, `theme`, `worker`, `transport`, `render/` con gli shader. Dipende da `kosmos`, dal core e da `wgpu`.

Il core si prova senza GPU, ed è dove sta la matematica. `transport` è il solo punto che cambia fra L1 e L2.

```rust
// kosmos-scene-core
impl Scene {                                                    // campi privati
    pub fn new(up: UpAxis) -> Self;
    pub fn add_mesh(&mut self, mesh: Mesh) -> Result<MeshId, SceneError>;
    pub fn add_material(&mut self, material: Material) -> MaterialId;
    pub fn add_node(&mut self, node: Node) -> NodeId;
    pub fn set_lines(&mut self, layer: &str, lines: Vec<Line>);
    pub fn set_arrows(&mut self, layer: &str, arrows: Vec<Arrow>);
    pub fn add_label(&mut self, anchor: Anchor, text: impl Into<Arc<str>>) -> LabelId;
    pub fn set_axis_scale(&mut self, scale: [f32; 3]);
    pub fn pick(&self, ray: Ray) -> Option<Hit>;
}
pub struct Mesh { pub positions: Vec<[f32; 3]>, pub normals: Option<Vec<[f32; 3]>>, pub indices: Vec<u32>,
    pub uvs: Option<Vec<[f32; 2]>>, pub colors: Option<Vec<[u8; 4]>>, pub skin: Option<SkinWeights>,
    pub morphs: Vec<MorphTarget> }
pub enum Tint { Token(SceneToken), Srgb([u8; 4]) }              // il tema risolve i token
pub struct Material { pub base: Tint, pub texture: Option<ImageId>, pub roughness: f32, pub metallic: f32,
    pub emissive: [f32; 3], pub ior: f32, pub specular: [f32; 3], pub double_sided: bool }
pub struct Pose { pub position: [f64; 3], pub rotation: [f64; 4], pub scale: [f64; 3] }
pub struct Hit { pub node: NodeId, pub point: [f64; 3], pub distance: f64, pub triangle: u32 }
impl PoseSender { pub fn publish(&self, frame: PoseFrame); }    // Clone + Send + Sync, vale l'ultimo
pub struct PoseFrame { pub time_s: f64, pub poses: Vec<(NodeId, Pose)>, pub morphs: Vec<(MorphId, f32)> }
impl Mixer {
    pub fn play(&mut self, clip: &str, fade_s: f32, speed: f32) -> Result<(), SceneError>;
    pub fn overlay(&mut self, clip: &str, rest: &str, takes: &[NodeId], weight: f32) -> Result<(), SceneError>;
    pub fn advance(&mut self, dt_s: f32, out: &mut PoseFrame);
}
pub fn load_glb(bytes: &[u8]) -> Result<Model, SceneError>;     // Model: Scene, clip, extras in JSON
// kosmos-scene
impl SceneView {                                                // entità GPUI
    pub fn new(scene: Scene, cx: &mut Context<Self>) -> Self;
    pub fn poses(&self) -> PoseSender;
    pub fn camera(self, mode: CameraMode) -> Self;              // Orbit, Follow(NodeId), FirstPerson
    pub fn quality(self, quality: Quality) -> Self;             // Auto, Low, Standard, Rich
    pub fn update_scene(&mut self, f: impl FnOnce(&mut Scene), cx: &mut Context<Self>);
    pub fn status(&self) -> RenderStatus;                       // Gpu, Software, Unavailable(motivo); più select, stats
}
pub enum SceneEvent { Picked(Option<Hit>), Hovered(Option<Hit>), CameraChanged, StatusChanged }
```

Pose in `f64` perché Talos le ha così; si passa a `f32` relative alla camera al caricamento. Testi e `Unavailable` da
`Labels`. Accessibilità: ruolo immagine con nome, frecce e più/meno da tastiera, etichette come testo GPUI vero.

**Livelli**: L0 software, automatico e dichiarato · **L1** base · L1b sottosuperficie, solo se L1 non basta a tutto schermo ·
L2 texture condivisa, stessa API, quando `gpui-pre` ha l'aggancio · L3 ombre, ambiente riflesso, contorno (`Quality::Rich`).

### Prova L1 sul PC di casa
Ryzen 5 PRO 2400G, Vega 11, 14 GB, uno schermo 1920×1080 [V/M, `ssh`, 2026-12-23]. Esempio usa-e-getta fuori dal
workspace: 200 mesh da 500 triangoli più un corpo da 80.000 con pelle a 21 giunti, ombra 2048², MSAA 4×; attorno una
pagina vera di Kosmos. Release, 60 s per caso, 5 di riscaldamento; compilazione nel flake di sviluppo, a macchina libera.

| Misura | Soglia | Motivo |
|---|---|---|
| Intervallo fra fotogrammi presentati, 1280×720 | p95 ≤ 16,7 ms | 60 Hz; la richiesta di Talos |
| Costo L1 sul **thread UI** (copie, texture, `drop_image`) | p50 ≤ 2 ms, p95 ≤ 4 ms | la richiesta dà 4; GPUI ne usa ~1,3 (`MISURE.md` K-05), così resta metà fotogramma |
| Tempo GPU della scena | p95 ≤ 8 ms | l'altra metà serve a GPUI sulla stessa GPU |
| Dalla posa pubblicata al fotogramma | p95 ≤ 34 ms | due fotogrammi; oltre, l'orbita si sente gommosa [I] |
| 2560×1440 (simula il 2x) | p95 ≤ 33 ms, UI ≤ 8 ms | 30 fps; sotto, scala dinamica obbligatoria |
| RSS in più rispetto alla pagina senza 3D | ≤ 150 MB | 79 calcolati, il doppio per driver e mesh |
| A riposo, 10 s | 0 fotogrammi 3D | consumo |
| 10 minuti continui | RSS stabile entro 5 MB | errore tipico: atlante mai svuotato |

Stesso contenuto anche con kiss3d `OffscreenSurface`: dà la misura del motore separata da quella del trasporto.

**Esiti**: tutto verde → si procede. Rosso solo a 2x → scala dinamica. Rosso il thread UI a 1280×720 → L1b o L2 prima
di altro. Rosso solo la GPU → si taglia (ombra 1024, MSAA 2×). Le soglie sono proposte: se cadono si riportano.

### Prove permanenti
1. **Geometria senza GPU** (`tests/it/`, ermetiche): proiezione e inversa, raggio-triangolo, inquadratura, normali.
2. **Contro three.js, numerica**: matrici dei 21 giunti e 200 vertici deformati di Fiocco per ogni clip a 5 istanti, più
   overlay con `takes`; vettori congelati prodotti da three. Tolleranza 0,1 mm. Trova gli errori che un'immagine nasconde.
3. **Contro three.js, visiva**: stessa camera e luci, 6 pose; sagoma con IoU ≥ 0,99, poi `scripts/fedelta.py` e l'occhio.
   Una soglia di colore si fissa solo dopo la prima misura.
4. **Cattura di riferimento** su lavapipe, soglia di `regressione.sh`; file GPU nel binario `esterni` (la regola di
   ermeticità vieta di dipendere dal driver).
5. **Guardia**: `cargo tree -p kosmos` non contiene `kosmos-scene`; nessun `wgpu::` nei tipi pubblici.

I GLB di Morphe pesano 5,6 e 3,7 MB e Gunter è un personaggio altrui: **nel repo pubblico non entrano**. Nei test
va un modello piccolo generato da noi con pelle, morph sparsi e additivi; Fiocco si prova da un percorso esterno.

### Rischi

| Rischio | Contromisura |
|---|---|
| Creare una texture per fotogramma costa più del previsto su RADV | si misura per prima cosa in SC-01 |
| Device perso (sospensione) | il thread ricrea tutto dal core, che tiene i dati |
| Alfa e colore: resa sRGB in un atlante non sRGB | sfondo opaco di default; prova con campioni noti in SC-04 |

## 5. Voci di lavoro

| Id | Voce | Dipende | Prova osservabile | File |
|---|---|---|---|---|
| SC-01 | Prova L1 sul PC di casa, con kiss3d a confronto | — | tabella delle soglie riempita, comando ripetibile | `docs/f0/SPIKE-SCENA.md`; codice fuori dal workspace |
| SC-02 | `kosmos-scene-core`: scena, mesh, camera, tema astratto | 01 | prove di geometria; nessuna dipendenza da GPUI o wgpu | `crates/kosmos-scene-core/src/{scene,mesh,camera}.rs` |
| SC-03 | Selezione con struttura di accelerazione | 02 | uguale alla forza bruta su 10.000 raggi; tempo su 80.000 triangoli | `…/pick.rs` |
| SC-04 | Thread di resa, tre buffer, `paint_image`, sfratto | 01 | RSS stabile per 10 minuti; colori campione esatti | `crates/kosmos-scene/src/{worker,transport}.rs` |
| SC-05 | Motore base: mesh, istanze, luce, MSAA, colore per vertice | 02, 04 | cattura di riferimento su lavapipe | `…/render/{mod,mesh}.rs`, `mesh.wgsl` |
| SC-06 | `SceneView`: layout, gesti, tastiera, token, stati, etichette | 04, 05 | pagina di vetrina nei tre temi; albero accessibile verde | `…/view.rs`, `theme.rs`, `examples/` |
| SC-07 | Linee, frecce, punti, suolo, assi | 05 | spessore costante in pixel a tre distanze | `…/render/line.rs` |
| SC-08 | glTF, skinning, morph sparsi | 05 | vettori di three entro 0,1 mm | `core/gltf.rs`, `render/skin.rs`, `skin.wgsl` |
| SC-09 | Mixer: dissolvenza, additivo, sostituzione, scatola delle pose | 02, 08 | stessi vettori; produttore a 1 kHz senza blocchi | `core/{anim,mailbox}.rs` |
| SC-10 | L3: ombre, ambiente riflesso, contorno, speculare e ior | 05, 08 | tavola Fiocco contro three; tempi sul PC di casa | `render/{shadow,env,outline}.rs` |
| SC-11 | Qualità automatica, L0, HiDPI, stato dichiarato | 06 | su lavapipe `Software`; a 2x scala secondo il tempo | `view.rs`, `worker.rs` |
| SC-12 | Adozione in Talos: `talos-scena` → `Scene` | 06, 07 | stessa scena di Bevy a fianco; fps e RSS a confronto | richiesta al repo di Talos |
| SC-13 | Adozione in Athena: adattatore da `Scene3` | 03, 06, 07 | superficie 120×120: ms prima e dopo; due superfici che si intersecano corrette | richiesta al repo di Athena |
| SC-14 | Avatar: contratto di Morphe in Rust | 09, 10 | le prove di `prova-runtime.html` rifatte in Rust | richiesta al repo di Morphe |
| SC-15 | L2: scheda della PR gpui-ce 39 e patch per `gpui-pre` | 04 | patch provata in locale; invio solo col sì | `docs/f0/SPIKE-SCENA-L2.md` |

Prima ondata utile a Talos: 01, 02, 04, 05, 06, 07, 12. Athena aggiunge 03 e 13, l'avatar 08, 09, 10 e 14. SC-06 crea una
pagina nuova: per regola la costruisce Antigravity.

## 6. Non verificato
- Nulla di L1 è stato eseguito: fps, tempo GPU, latenza e memoria sono obiettivi o conti; le copie sono misurate da Python.
- Caselle «non verificato» dei motori; le funzioni di kiss3d vengono dal suo CHANGELOG, non da una prova.
- Protocollo grafico, frequenza dello schermo e driver Vulkan del PC di casa (manca `vulkaninfo`); macOS e Windows.
- Alfa premoltiplicata o diritta nella pipeline delle immagini di GPUI: la chiude SC-04.
