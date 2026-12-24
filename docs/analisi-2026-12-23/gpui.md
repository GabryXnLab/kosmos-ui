# Strato GPUI: gpui-kit, gpui, gpui-pre, GPUI Fast (2026-12-23)

Criteri ed etichette: `CRITERI.md`. Nessuna build: tutto è **letto** nei sorgenti pubblicati o nelle pagine citate, salvo
le misure di altri ([P]). Abbreviazioni dei percorsi: `kit/` = `gpui-kit-1.1.0`, `gpui/` = `gpui-0.3.0`, `pre/` =
`gpui-pre-0.3.14`, `fast/` = `gpui-fast-0.1.24`, `fast-wgpu/` = `gpui-fast-wgpu-0.1.24` (crate di crates.io);
`gpui#N`, `fast#N`, `kit#N` = issue, PR o discussioni di `zed-industries/gpui`, `longbridge/gpui-fast`, `longbridge/gpui-kit`.

## In breve

1. **Kosmos è indietro di quattro minori**: gpui-kit è a **1.1.0** (21/12). La 1.0 (14/12) promette API stabile per tutta la 1.x.
2. **Texture wgpu dell'app dentro la finestra, senza copia: esiste già, solo su GPUI Fast e solo su Linux (e web)**, e c'è
   anche nella 0.1.19 che gpui-kit 0.11 già risolve. Nella GPUI ufficiale non c'è. Questo sblocca il 3D (asse 14).
3. **La sfocatura di sfondo si è riaperta a monte**: un membro del progetto ha detto sì il 18/12 (gpui#374), e il 20/12 un
   utente ha offerto un prototipo sui tre renderer. `RENDERER.md` dice il contrario e va aggiornato.
4. **L'accessibilità resta il punto debole**: le cinque issue sono aperte; un manutentore la definisce «generally in a bad
   state right now» (gpui#325, 18/12).
5. **La prossima GPUI romperà molto più della 0.3**: conviene saltare adesso a 1.1 e tenere separato il salto dopo.

## Versioni e novità

| Crate | Ultima [V: crates.io API] | Kosmos oggi | Novità dal 10/12 |
|---|---|---|---|
| `gpui-kit` / `gpui-component` | **1.1.0, 21/12** (1.0.0 il 14/12) | `=0.11.0` (23/11) | 1.0: GPUI ufficiale di default, semver, `driver` (guida le finestre vere da script o socket, con schermate e registrazioni). 1.1: selezione multipla in Table/List/Tree, riordino di TabBar, `accessibility_id`, dettagli di accessibilità nell'ispettore. Note: `gh api repos/longbridge/gpui-kit/releases/tags/v1.0.0` (e `v1.1.0`) |
| `gpui` (ufficiale) | **0.3.0, 09/12** | non usata | Nessun crate dopo; su `main` note «Unreleased» molto lunghe (https://gpui.rs/docs/reference/release-notes/) |
| `gpui-pre` | **0.3.16, 07/12** | 0.3.14 | **Nessuna uscita dopo il 07/12**, mentre prima era quasi settimanale; gpui-kit 1.0 l'ha lasciata. È un ramo a fine corsa [I] |
| `gpui-fast` | **0.1.24, 21/12** | 0.1.19 (facoltativa, spenta) | 0.1.23: allineata a `gpui` b0c463b. 0.1.24: meno CPU nello scorrimento, niente lavoro a riposo su macOS (fast#259), correzioni XIM e Wayland |

**Ecosistema** [V, `gh api search/repositories`, 23/12]: gpui-kit 23.790 stelle, gpui 8.587, gpui-fast 844. App pubbliche su
GPUI con molte stelle: Argus (34.330), OpenLogi (27.479), Arke (25.019), anarlog (13.703), più Zed. Arke riferisce di
utenti non vedenti con NVDA (gpui#325): è la prima evidenza trovata di uso reale con un lettore di schermo.

## Voti di gpui-kit 1.1.0

Con il motore di default (`gpui` 0.3.0); dove GPUI Fast cambia il voto è scritto. Nessun 4: manca una prova sulla stessa macchina.

| # | Asse | Voto | Evidenza |
|---|---|---|---|
| 1 | Layout a token | 2 | Tema semantico e taglie dei componenti; nessuna scala di spazi con densità trovata [N, ricerca non esaustiva]. Taffy 0.16 [V `gpui/Cargo.toml`] |
| 2 | Stati e transizioni | 2,5 | Molle e keyframe [V `gpui-base-1.1.0/src/motion.rs:516,721`], stile premuto proprio `Button::active` (kit#4707), movimento ridotto di sistema. Non verificato che ogni stato sia animato |
| 3 | Focus e tastiera | 3 | Roving, anello solo da tastiera, ritorno del focus (0.12, 0.13), scorrimento automatico verso il controllo a fuoco (kit#4759), Shift+F10 in tabella (kit#4917) [V note] |
| 4 | Accessibilità | 2 | Ruoli, `LiveRegion`, nomi, `accessibility_id` [V note]; ma issue di base aperte e giudizio del manutentore, vedi (d) |
| 5 | Uscite e layout animati | 2 | Dissolvenze e movimento in `gpui-base` [V]; elemento condiviso [N] |
| 6 | Effetti | 1 | Solo gradiente lineare, ombre (anche interne) e sfocatura della finestra; il resto manca, vedi (c) |
| 7 | Componenti dati | 3 | Righe congelate, ordinamento multiplo (0.13), selezione multipla (1.1), editor con LSP, 7 tipi di grafico [V `gpui-component-1.1.0/src/chart/`] |
| 8 | Tema | 2 | Chiaro, scuro, segue il sistema [V `gpui-component-1.1.0/src/theme/mod.rs:385`]; alto contrasto [N: 0 occorrenze in component e base] |
| 9 | Agenti e documentazione | 3 | `llms.txt` (49.802 B) e `llms-full.txt` (2,4 MB) su gpui-kit.com, risposta 200 [V]; plugin Claude Code; `driver` con schermate [V `kit/src/driver/`]. Anche `gpui.rs/llms.txt` risponde 200 |
| 10 | Prestazioni di fotogramma | 2,5 (3 con Fast) | [P] vedi (f) |
| 11 | Memoria e peso | 2 | [P] vedi (f); peso del binario e avvio [N] |
| 12 | Testo | 2 | RTL incompleto (gpui#262, #36, #438), niente tracking; emoji a colori e troncamento per grapheme sì |
| 13 | IME e immissione | 2 | Funziona, con difetti aperti, vedi (e) |
| 14 | Scene 3D | 0 (1 con Fast) | Nessuna scena, mesh o glTF; con Fast c'è il solo aggancio della texture, vedi (b) |
| 15 | Piattaforme | 3 | Linux X11 e Wayland, Windows, macOS, web; iOS nel repo (`crates/gpui_platform_ios`) |
| 16 | Prove e sviluppo | 3 | Test senza finestra, ispettore, `hot-reload` inoltrato al motore (kit#4887), `driver` con registrazioni |
| 17 | Maturità | 2,5 | Semver sulla 1.x e app commerciale in produzione; ma riesporta GPUI 0.x, che può rompere a ogni minore (note 1.0, §What can still change) |

## (a) Versioni, rotture, salto

**Rotture da 0.11 a 1.1 che toccano Kosmos** [V: note di 0.12, 0.13, 1.0, 1.1 confrontate con `rg` su `crates/kosmos`]:

| Rottura | Da | File in Kosmos |
|---|---|---|
| Con `default-features = false` il motore va chiesto: aggiungere `"gpui-pre"` (nome storico: ora seleziona la GPUI **ufficiale**) o `"gpui-fast"` | 0.12, 1.0 | 1: `Cargo.toml:13` |
| Rust minimo **1.100** | 0.13 | 1: `rust-toolchain.toml` (oggi 1.99.0), più il flake comune |
| `open_window` asincrona, restituisce `Task` | 0.13 | **1 in `src`** (`panels/detached.rs:35`) e **9 esempi** |
| `open_dialog` restituisce `DialogId` | 0.13 | 0 attesi: `overlays/dialog.rs:112` è l'unico punto che chiama gpui-kit; da confermare in build |
| `IconName` non esaustiva, `Colorize::mix`, `Sheet::title`, campi di `PopupMenuItem`, tree-sitter 0.27 | 0.12-1.0 | 0 trovati per `mix`, tree-sitter e `match` esaustivi; `PopupMenuItem` compare in 6 file di `src`, `Sheet::` in 2: da confermare in build |

**Totale certo: 12 file** (2 di configurazione, 1 sorgente, 9 esempi), su 361 file e 61.823 righe in `src`. La parte
delicata è `detached.rs`: la funzione pubblica restituisce `Result<AnyWindowHandle>`, quindi **anche l'API di Kosmos
diventa asincrona** e le app che la usano cambiano. `open_window(` compare in 3 file di Athena e 1 di Iris; Riftgate non
contato. Il costo vero è la revisione dei pixel: cambia il motore, e 1.0 e 1.1 cambiano comportamenti senza cambiare firme
(focus, scorrimento, righe incollate nei campi a riga singola).

Correzione a `ricognizioni/gpui-kit-component/PROPOSTE.md` §Salto: per Kosmos dichiara «nessun» punto toccato perché
confronta i nomi; le sfuggono `open_window` asincrona, la feature del motore e Rust 1.100. La sua raccomandazione («non
saltare ora») guardava solo i componenti: con (b) e con la fine di `gpui-pre` non regge più.

**Quale salto e quando.** Direttamente **0.11 → 1.1.0, subito**, come voce unica prima di F2, poi le app in sequenza.
- Fermarsi a 0.13 non conviene (stesse rotture, su un motore che non esce più). Aspettare non conviene: le note «Unreleased» di GPUI elencano decine di rotture. Quelle visibili in Kosmos: contesti di
  test (`TestAppContext` e simili in 69 file di `tests` e 21 di `src`; i test non ridisegnano più da soli, serve
  `run_frame()`), `add_empty_window`/`add_window_view` (7 e 5), `timer` che restituisce `Timer` (8 di `src`, 12 esempi;
  `.await` invariato), `FontFeatures` privata (1), geometria di `linear_gradient` (8, resa diversa), accesskit 0.24 → 0.25
  (`modules/lay.rs`). Molti compileranno senza modifiche: sono i file **da controllare**, non da riscrivere.
- La data della prossima GPUI non è annunciata: `RELEASING.md` usa «0.4.0, 2027-01-15» solo come esempio. gpui-kit la
  adotterà in una minore 1.x: pin `=1.1.0`, mai `^1`.

**Ufficiale o gpui-pre?** Ufficiale (o Fast, che la segue). `gpui-pre` non ha più un consumatore principale. Fra 0.3.14 e
0.3.0 le API quasi coincidono (sparisce `should_truncate_line`, non usato); dentro cambia `window.rs`: 1.520 righe di diff su
12.433 [V, `diff`]. accesskit è 0.24 in entrambe, 0.25.2 in Fast 0.1.24 [V `Cargo.toml`].

**Toolchain**: 1.100.0 nei `rust-toolchain.toml` di gpui e gpui-fast; sulla macchina la 1.99.0 è attiva e la 1.100 non
risulta installata per nome. I manifest pubblicati non dichiarano `rust-version`, quindi l'errore arriverebbe in compilazione.

## (b) Contenuto GPU dell'app dentro la finestra

**Renderer** [V]: Linux = wgpu (**30.0.1** in pre 0.3.14 e Fast 0.1.19; **31.0.1** in gpui 0.3.0 e Fast 0.1.24:
`gpui_renderer_wgpu-0.3.0/Cargo.toml:168`, `fast-wgpu/Cargo.toml:152`); Windows = Direct3D 11; macOS = Metal.

**GPUI ufficiale e gpui-pre: no su Linux e Windows.**
- `Window::paint_surface` esiste solo per macOS e iOS e accetta un `CVPixelBuffer` (`pre/src/window.rs:5648`, `gpui/src/window.rs:6035`).
- Su wgpu il ramo è vuoto: `PrimitiveBatch::Surfaces(_surfaces) => {}` (`gpui-pre-wgpu-0.3.14/src/wgpu_renderer.rs:1546`,
  uguale in `gpui_renderer_wgpu-0.3.0/src/wgpu_renderer.rs:1562`). Su D3D11 `draw_surfaces` non fa nulla
  (`gpui-pre-windows-0.3.14/src/directx_renderer.rs:845`).
- Ripiego: `paint_image` con pixel in RAM. Un'app misura per il solo disegno **42,59 ms p50 a 4K30** e 5,29 ms a 1080p60 su wgpu [P gpui#355].
- Aperte: gpui#11 (il caso inverso: GPUI dentro una texture dell'ospite), gpui#833 (aggiornare un'immagine sul posto),
  gpui#355 (video YUV; un membro rimanda alle viste native, oggi solo su macOS). gpui#872 (texture D3D11 condivisa) chiusa senza merge il 20/12.

**GPUI Fast: sì, e pubblica.**

| Meccanismo | Dove | Copie | Piattaforme |
|---|---|---|---|
| `WgpuContext::create_dynamic_texture` → `WgpuDynamicTexture::render(window, \|view\| …)` e `paint(window, bounds)` | `fast-wgpu/src/fast/dynamic_textures.rs:1046,1091,1112` (stesse righe in 0.1.19) | **zero**: l'app disegna sulla stessa `Device`, GPUI campiona la stessa texture nel fotogramma, con ritaglio, opacità e ordine suoi | Linux, web |
| `wgpu_context()`: il device che disegna le finestre | `fast-wgpu/src/fast/wgpu_context.rs`; `None` su macOS e Windows | — | Linux |
| `Window::create_dynamic_texture` / `update_…` / `paint_…` | `fast/src/fast/dynamic_textures.rs:465,544` | un caricamento per regione cambiata, fuori dall'atlante | Linux, Windows, macOS |
| `WindowComposition::create_external_gpu_surface` | `fast/src/fast/composition.rs:1009` (anche in 0.1.19) | zero, compone il sistema operativo; sincronizzazione a carico dell'app | macOS, Windows, X11, Wayland |

Il commento di `wgpu_context.rs` nomina proprio il caso d'uso: «a map engine, a 3D viewport». Vincoli letti nel codice:
1. la texture ha formato `color_texture_format()`, un campione, nessuna profondità: MSAA e z-buffer li crea l'app e poi risolve sulla vista;
2. i comandi si inviano sulla coda di quel contesto prima di uscire da `render`;
3. alla perdita del device le texture vanno ricreate;
4. **la versione di wgpu dell'app deve essere la stessa** (`gpui-fast-wgpu` riesporta `wgpu`: usare quella);
5. gpui-kit non riesporta questa API: serve una dipendenza diretta da `gpui-fast-wgpu`, alla versione esatta.

Conseguenza: **`kosmos-3d` su Linux si fa con wgpu 31 e senza fork**. Per Windows e macOS restano la superficie esterna o la
copia; scrivere un produttore D3D11 o Metal per `create_external_gpu_surface` è lavoro nostro, non stimato. Prestazioni
della via a zero copie: non misurate da nessuno [N].

## (c) Effetti

| Effetto | GPUI ufficiale | GPUI Fast | Stato a monte |
|---|---|---|---|
| Sfocatura di sfondo per elemento | no [N in `gpui/src`] | no [N] | **Riaperta**: gpui#374, «I think this makes sense to have!» (membro, 18/12); proposta `Style::backdrop_blur` e `Window::paint_backdrop_blur` sui tre renderer, senza PR al 23/12. Priorità dichiarata: prima le correzioni (gpui#466) |
| Sfocatura della finestra | Wayland, macOS, Windows; X11 no (gpui#53) | idem | gpui#910 (Acrylic su Windows 11) aperta |
| Opacità di gruppo | no: resta per primitiva | no: i ritagli arrotondati si valutano «without intermediate render targets» (`docs/upstream-sync.md`) | nessuna issue trovata nei titoli [N] |
| Gradienti radiali e conici | no [N] | no [N] | nessuna issue trovata; il lineare diventa conforme a CSS nella prossima versione (gpui#812) |
| Spaziatura fra lettere | no [N in `style.rs`, `styled.rs`, `text_system.rs`] | no [N] | nessuna issue trovata |

La strada A di `RENDERER.md` (`kosmos::fx`) resta giusta per lo statico. Cambia la strada B: con la texture dinamica Kosmos può
calcolare **su GPU** gradienti, grana e sfocature di uno sfondo noto, senza fork (Linux con Fast). Non risolve la sfocatura del
contenuto vivo, perché l'API non dà accesso a ciò che GPUI ha già disegnato [I dalla firma].

## (d) Accessibilità

Tutte e cinque **aperte** al 23/12 [V `gh api`]:

| Issue | Tema | Stato pratico |
|---|---|---|
| gpui#200 | viste dalla cache perdono i nodi | aperta, ma attenuata: gpui-kit 1.1 non usa la cache con un lettore attivo (kit#4831); idem sul `main` di GPUI (note Unreleased) |
| gpui#201 | macOS, focus riferito alla finestra | aperta, attività fino al 16/12 |
| gpui#204 | elementi ritagliati dati per visibili | aperta |
| gpui#223 | Linux, finestra senza rettangolo | aperta; la radice riceve i limiti nella prossima GPUI, effetto su AT-SPI non verificato |
| gpui#224 | **Linux, testo statico illeggibile in modalità lettura** | aperta, nessun commento: per Kosmos è la più grave |

Le raccoglie gpui#679. Il manutentore dice che stanno rifacendo l'albero della scena anche per questo (gpui#325). Con NVDA e
Windows 11, all'avvio il primo Tab è stato annunciato 0 volte su 5 (checkbox) e 2 su 5 (albero) [P gpui#325]. **Occasione:**
correggere #224 a monte darebbe a Kosmos un vantaggio che nessun'app GPUI su Linux ha.

## (e) IME, bidi, Windows

- **IME**: aperte gpui#124 (X11: dopo un errore XIM non si riconnette), #165 (finestra dei candidati fuori posto), #118 e #218
  (Windows), #109 e #134 (macOS). gpui-kit 1.1 conclude la composizione alla perdita del focus (kit#4823), ma kit#4181 su
  Windows è aperta. Fast 0.1.24 corregge testo XIM duplicato nel **suo** crate Linux (fast#284): non usare Fast più vecchie su X11.
- **Bidi**: parziale. gpui#262 elenca ciò che manca (cursore dentro i tratti RTL, direzione del paragrafo e del layout,
  allineamento inizio/fine); #36 e #438 aperte. Fast manda a capo l'RTL nell'ordine giusto (fast#204); gpui-kit 1.1 corregge
  cursore e clic nei campi (kit#4792).
- **Windows**: D3D11 stabile e in uso; aperte gpui#515 (thread, handle e memoria persi a ogni ciclo di `Application`) e
  gpui#221 (Acrylic). Fast dichiara un blocco noto se una finestra si apre o chiude mentre la GPU si riprende (`docs/benchmarks/windows-idle-frames.md`).

## (f) Memoria e prestazioni pubblicate

Tutte [P], di chi sviluppa il codice, su macchine diverse: non confrontabili con le nostre.

| Misura | Valore | Fonte |
|---|---|---|
| CPU di scorrimento, 76 storie di gpui-kit, Linux Wayland 4K | media 13,8% → 8,7% di un core (**-37%**), 75 storie su 76 migliori | gpui-fast `docs/story-scroll-cpu.md` (pre 0.3.9 contro Fast 0.1.7: **versioni vecchie**) |
| 60 pannelli da 64 etichette, nessuno cambiato | 3,31 → 0,19 ms; uno cambiato 6,72 → 0,71; tutti 10,33 → 7,38 | gpui-fast `docs/architecture.md` §Results |
| Pagina che scorre, 24 sezioni | 0,618 → 0,068 ms con gli strati | ivi |
| Costo di Fast dove gli strati non servono | +0,85% di istruzioni in media, +2,7% al massimo; primo fotogramma di uno strato fino a 5-6,5 ms contro 0,6; fino a 64 MB di tessere per finestra | `docs/architecture.md` |
| RAM macOS, app minima | 24 MB senza finestra, 28 a 400×300, 55 a 1200×800 | gpui#13 (pre 0.3.14) |
| RAM Linux, tutte le finestre chiuse | ~83 MB anonimi: il contesto wgpu non si libera | gpui#375 (Radeon 780M) |

Le note Unreleased di GPUI sostituiscono la cache delle viste con registrazioni per sottoalbero: il vantaggio di Fast sulla
prossima GPUI potrebbe ridursi [I]. Alla domanda se integrare Fast a monte (gpui#365) nessuno ha risposto.

## (g) Adottare GPUI Fast oggi

**Vantaggi**: la texture senza copia (b), meno CPU soprattutto a riposo e nello scorrimento, menu che escono dalla finestra,
composizione con viste native. Stessa API: è una feature di Cargo, e gpui-kit prova entrambi i motori in CI (note 1.0).

**Costi e rischi**
- Kosmos e tutte le app devono accendere la stessa feature, o i tipi non combaciano.
- Su 0.11 Fast compilerebbe due motori insieme (la separazione arriva con 0.12, kit#4164): si adotta **dopo** il salto.
- Fork con una sola azienda dietro. Le note di rilascio sono firmate da un agente AI per conto del manutentore; il ritmo è
  settimanale e alcune correzioni riguardano regressioni proprie (fast#284, #274).
- API extra (`dynamic_textures`, `composition`) dichiarate «ours to change»: vanno chiuse in un solo modulo di Kosmos.

**Proposta**: feature `gpui-fast` di Kosmos, **facoltativa e spenta** nel core, accesa dal livello 3D e da chi vuole le
prestazioni («livelli invece di compromessi»). Diventa il default solo se una nostra misura mostra almeno -20% di CPU nello
scorrimento, `regressione.sh` senza differenze non spiegate e RSS entro +10% (soglie proposte da me, da confermare).

## Che cosa copiare

1. **`driver`** (Apache-2.0): guida la finestra vera da socket, con schermate e video, e può rifiutare l'input alle finestre
   sensibili. Confrontarlo con `scatta.sh` e `inspect` prima di scrivere altro.
2. **Politica di API** della 1.0: deprecare e togliere solo nella maggiore, cambi di comportamento elencati a parte.
3. **Misura per istruzioni** su scenari senza finestra (`gpui_perf`, 65 scenari): stabile anche su macchina carica, adatta a R-10a.

## Ordine consigliato

1. Salto a gpui-kit 1.1.0 con GPUI ufficiale e Rust 1.100 (Kosmos, poi le app).
2. Spike di mezza giornata: un triangolo wgpu 31 in una `WgpuDynamicTexture` dentro la vetrina con Fast, misurando ms e RSS.
3. Misura A/B ufficiale contro Fast sulle pagine della vetrina: decide (g).
4. Aggiornare `RENDERER.md`: riga sulla sfocatura, R-08 e strada B. Intervenire su gpui#374 o mandare una PR per #224 è un invio esterno: decide il proprietario.

## Non verificato

- **Nessuna compilazione**: né Kosmos su 1.1, né Fast, né la texture dinamica. Il conteggio dei file viene da `rg` e dalle note.
- Riftgate non contato; flake e Rust 1.100 sulle altre macchine non controllati. Differenze di resa fra `gpui-pre` 0.3.14 e `gpui` 0.3.0; comportamento di Fast sotto Xvfb con lavapipe (il nostro banco).
- Per opacità di gruppo, radiali, conici e tracking la ricerca a monte è sui titoli o per parola chiave: una discussione con altri termini può esistere.
- Assi 1, 2, 5: voti da note e sorgenti letti a campione. Plugin Claude Code: dall'analisi del 10/12. Note Unreleased lette solo in parte.
