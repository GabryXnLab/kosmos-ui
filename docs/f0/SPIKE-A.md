# SPIKE-A — strada A, `kosmos::fx` (voce S-10)

Effetti calcolati in CPU e dipinti come immagine in cache dal renderer attuale (gpui-pre 0.3.14 via gpui-kit =0.11.0).
Prototipo: `crates/kosmos/examples/fx_spike/` (`fx.rs` effetti puri, `effects.rs` le sei carte dai token, `bench.rs`
banco senza finestra, `main.rs` finestra). Nessun modulo in `src/`: lo spike misura, non rifinisce.

## Come funziona

- API di gpui: `RenderImage::new(vec![image::Frame::new(ImageBuffer)])` → `Arc<RenderImage>` → `img(arc)`
  (`ImageSource::Render`). Pixel **BGRA8 ad alfa diritto** (non premoltiplicato); `img(..).rounded(r)` taglia gli angoli
  nello shader degli sprite (gratis). `RenderImage::scale_factor` è `pub(crate)` = 1: l'immagine si genera a
  `logico × window.scale_factor()` pixel e si dà all'`img` la misura logica con `.w().h()`.
- Le immagini vanno nell'atlante della GPU con chiave `ImageId`: a ogni rigenerazione le vecchie si liberano con
  `window.drop_image(old)`, altrimenti le tessere restano nell'atlante.
- Dipendenza nuova solo di sviluppo: `image = { version = "0.25", default-features = false }` (la stessa 0.25.10 di gpui,
  nessuna ricompilazione). Un modulo vero in `src/` la vorrebbe fra le dipendenze normali.
- Colori: `Hsla` dei token → `Rgba::from` → f32. Nessun letterale di colore. Dithering di ±½ livello alla conversione
  (niente bande nei gradienti lunghi: è un vantaggio rispetto a un gradiente GPU a 8 bit).
- Effetti: radiale (smoothstep), conico (fermate cicliche), rumore (fbm value noise 3 ottave + grana), maschera sfumata
  (rettangolo arrotondato SDF con bordo morbido + dissolvenza verso il basso), vetro = ritaglio dello sfondo noto sotto
  la carta → sfocatura → velo `surface` al 35 %. Due sfocature: gaussiana separabile vera (nucleo 3σ, σ = 18 px × scala)
  e 3 box per asse a somme correnti (costo indipendente da σ).

## Catture (Xvfb + lavapipe, `scripts/scatta.sh fx_spike`, build debug)

| File | Cosa |
|---|---|
| `spike-a/athena-scuro-1x.png` | athena scuro 1440×900: le sei carte sullo sfondo noto |
| `spike-a/athena-chiaro-1x.png` | athena chiaro |
| `spike-a/mono-scuro-1x.png` | riftgate_mono scuro |
| `spike-a/athena-scuro-760.png` | 760 px: carte più piccole, rigenerate alla misura |
| `spike-a/athena-scuro-2x.png` | `KOSMOS_SCALE=2` (`Window::set_scale_factor`, solo test-support): Xvfb resta 1440×900, si vede il quarto in alto a sinistra a densità doppia; bordi e grana nitidi, nessuna sfocatura da ingrandimento |

Il vetro è allineato allo sfondo (le righe proseguono sfocate sotto la carta) nei due temi; il testo sopra il vetro è
testo vivo di gpui. Gauss e box×3 a σ = 18 non si distinguono a occhio.

## Misure

Macchina build-server, 16 core, **un solo thread, codice scalare senza SIMD**, load 10-40 durante le misure (altre build
in corso): i numeri sono un tetto, non il meglio ottenibile. Grezzi in `spike-a/bench-release.txt` e
`spike-a/frame-resize-release.txt`.

### Generazione (release, `KOSMOS_FX_BENCH=1`, effetto + conversione in BGRA8, mediana di 5)

| Effetto | carta 400×240 1x | carta 2x (800×480) | pannello 1280×800 1x | pannello 2x (2560×1600) |
|---|---|---|---|---|
| radiale | 1,7 ms | 6,9 | 18,4 | 92 |
| conico | 4,4 | 17,8 | 49 | 215 |
| rumore (fbm + grana) | 3,8 | 15,2 | 42 | 188 |
| maschera sfumata (radiale + maschera) | 2,7 | 11,1 | 30 | 140 |
| vetro, gaussiana vera σ=18·s | **28,7** | **215** | **316** | **2387** |
| vetro, box×3 σ=18·s | 3,6 | 18,9 | 48 | 445 |
| sfondo di scena (per il vetro) | 4,1 | 16,3 | 43,5 | 197 |

Sola conversione f32 → BGRA8 a 2560×1600: 49 ms (il buffer intermedio è f32×4 = 16 B/pixel, 65 MB a 2560×1600).
In debug tutto è ~10× più lento (vetro gauss di una carta 2,05 s; rigenerazione intera a 2x 19,4 s): con una build
debug delle app il vetro gaussiano è inutilizzabile.

### Fotogramma a regime (release, `KOSMOS_FRAME_STATS=1`, ridisegno continuo, 10 s, 1440×900)

| | fotogrammi | media | p95 | max |
|---|---|---|---|---|
| sei carte + sfondo a immagine | 209 | 0,14 ms | 0,16 ms | 0,31 ms |
| stessa disposizione, carte a tinta unita (`KOSMOS_FX=0`) | 214 | 0,13 ms | 0,15 ms | 1,37 ms |

Costo CPU per fotogramma di sette immagini in cache: **+0,01 ms**, entro il tetto di 1 ms di `docs/PIANO.md`. Il timer
non comprende la rasterizzazione GPU (sette sprite campionati, trascurabile a occhio su lavapipe; non misurata).

### Memoria

Ogni immagine pesa `w × h × 4` byte in RAM (dentro `RenderImage`, finché l'`Arc` vive) **e** di nuovo nell'atlante della
GPU. Finestra 1440×900 con sfondo + sei carte: 7,3 MiB a 1x, 29,3 MiB a 2x (2880×1800), quindi ~15 / ~60 MiB contando
la copia GPU. Un pannello 1280×800 a 2x da solo: 16 MiB + 16 MiB. Il picco durante la generazione aggiunge il buffer
f32 (4× l'immagine finale).

### Ridimensionamento (release, `KOSMOS_FX_RESIZE=1`: 1440×900 ↔ 1100×700 ogni 600 ms)

Rigenerazione sincrona dentro `render` alla prima misura nuova: 99-148 ms a 1440×900, 63-78 ms a 1100×700 (di cui il vetro
gauss 19-30 ms, lo sfondo il resto). Non c'è sfarfallio da fotogramma vuoto (il fotogramma esce già con le immagini
nuove), ma **quel fotogramma tarda di 60-150 ms**; durante un trascinamento continuo dal window manager ogni misura
intermedia rigenera → 7-15 fps mentre si trascina. Rimedi possibili, non provati: rigenerare in un task di sfondo
(`background_executor`) e intanto stirare l'immagine vecchia; quantizzare la misura (rigenerare a gradini di 64 px);
generare a risoluzione ridotta e lasciare che l'immagine scali (un gradiente sfocato regge 1/2 o 1/4).

## Cosa questa strada NON può fare

- **Sfondi che cambiano**: il vetro sfoca una copia dello sfondo noto al momento della generazione. Se sotto la carta
  passa una lista che scorre, un grafico vivo, un'animazione, un'altra finestra o il desktop, il vetro mostra il vecchio.
  Rigenerare a ogni fotogramma costa 30-2400 ms: impossibile.
- **Contenuti dinamici sotto il vetro**: gpui non espone la lettura del framebuffer o di un sotto-albero renderizzato;
  la strada A sfoca solo ciò che Kosmos stesso ha calcolato in CPU (sfondi di scena, decorazioni), mai componenti,
  testo o immagini dipinti da gpui.
- **Testo e componenti dentro l'effetto**: il testo resta testo vivo di gpui disegnato sopra; non può essere sfocato,
  mascherato con sfumatura o ricevere opacità di gruppo da questa strada (servirebbe la strada B).
- **Effetti animati** (gradiente che ruota, rumore che scorre, alone che pulsa): ogni passo è un'immagine nuova da
  generare e caricare nell'atlante; con i costi sopra si regge solo con pochi fotogrammi pre-generati e piccoli.
- **Cambio di tema o di scala a caldo**: tutto da rigenerare (stessa sorte del ridimensionamento).
- Sfocatura di sfondo della finestra (desktop dietro) e tracking del testo: fuori portata.

## Verdetto

Adatta per decorazioni **statiche** e piccole (gradienti radiali e conici, rumore, maschere sfumate, vetro su uno sfondo
di scena fisso): costo per fotogramma nullo (+0,01 ms), generazione 2-20 ms per carta in release; da evitare la
gaussiana vera (box×3 è 8-10× più veloce a pari resa) e le superfici grandi a 2x senza generazione in sfondo. Non è una
risposta al vetro su contenuti vivi: quello resta alla strada B.

## Rischi e cose non provate

- Generazione su un solo thread e senza SIMD: con parallelismo per righe e sfocatura a risoluzione ridotta il pannello
  2x scenderebbe verosimilmente sotto i 100 ms (non misurato).
- 2x simulato con `set_scale_factor` (API di test) su Xvfb: niente schermo HiDPI vero né Wayland frazionario provati.
- Costo GPU dei campionamenti e del caricamento nell'atlante non misurato (il timer misura solo la CPU).
- Il comportamento visivo durante un trascinamento vero dal window manager non è stato osservato (Xvfb senza WM).
