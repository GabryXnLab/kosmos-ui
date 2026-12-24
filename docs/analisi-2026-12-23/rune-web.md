# Rune e web (2026-12-23)

Criteri, scala ed etichette: `CRITERI.md`. Parte da `docs/analisi-2026-12-10/stack.md` e scrive solo ciò che cambia.

- **Rune**: letto al commit `60692252b` (ramo `dev`, 23/12 17:35 UTC). I percorsi `rune:` sono sotto
  `https://github.com/anomalyco/rune/blob/60692252b/`; `rune#N` e `opencode#N` sono issue o PR di quei repo.
- **Web**: React 19.3.1, Tailwind 4.3.5, Radix o Base UI o shadcn, su Chromium. Electron e Tauri per memoria e peso.
- Nessuna build di Rune: tutto ciò che lo riguarda è **letto**, salvo i **[P]**. Misurata da noi solo la memoria del web.

## In breve

1. **Rune non è più un esperimento**: dal 17/12 regge OpenCode Desktop 2.6.0, uscito da Electron, su tre sistemi e web.
2. **Tre dei motivi di `RENDERER.md` §«Perché non C» sono caduti**: non ci sono più patch da copiare, l'IME non passa più
   da winit, l'albero di accessibilità è proprio e usato in un'app vera. Restano: nessuna versione, nessuna PR accettata,
   e **non convive con GPUI nella stessa finestra** (motivo del 23/11, non riprovato). La scelta «non C» regge ancora, ma va riscritta con questi motivi.
3. **Né Rune né il web hanno un 4**: nessuno dei due pubblica un confronto con gli altri sulla stessa macchina Linux.
   Ogni asse si può ancora vincere, ma solo con una misura che oggi nessuno ha.
4. **Il punto debole di Rune è la stabilità**, quello del web è la memoria. Sono i due posti dove Kosmos può passare.

## 1. Novità dal 10/12

### Rune

| Cosa | Evidenza |
|---|---|
| **4.731 commit** dal 10/12, 14.219 stelle (10.159 il 10/12), 315 fra issue e PR aperte; nessun tag, nessuna release | [V] `gh api repos/anomalyco/rune` e `…/commits?since=2026-12-10` (ultima pagina) |
| **OpenCode Desktop 2.6.0 (17/12) lascia Electron per Rune**; ultima 2.6.7 del 22/12 | [V] https://github.com/anomalyco/opencode/releases/tag/v2.6.0 |
| **Via `wgpu`, `wgpu-hal`, `naga`** (16/12): backend propri Metal, DX12, Vulkan, WebGPU e compilatore WGSL proprio | [V] `rune:changelog/unreleased/2026-12-16-m2-g2-zero-vendor-retire-wgpu-naga.md`; in `Cargo.lock` nessun `wgpu`, `winit`, `taffy`, `parley`, `accesskit`, `skrifa` |
| **Finestre, layout, testo e accessibilità propri**: `rune-window`, `rune-layout`, `rune-text`, `rune-a11y` | [V] `rune:AGENTS.md` §Layout. `PLAN.md` e parte di `ARCHITECTURE.md` citano ancora wgpu, Taffy, AccessKit: sono indietro |
| **Nessun `[patch.crates-io]`** da copiare nell'app | [V] `rune:crates/rune/README.md` §«Depending on Rune» |
| Pubblicazione su crates.io **preparata, non fatta** | [V] `rune:README.md` §«Development builds»; crates.io risponde «crate `rune-ui` does not exist» |
| Server **MCP** e `rune inspect` (albero, differenza d'albero, azioni, input, cattura, controllo di accessibilità) | [V] `rune:crates/rune-cli/src/inspect_mcp/catalog.rs:98-243` |
| Controllo **WCAG 2.2** sul fotogramma vero | [V] `rune:crates/rune-runtime/src/runtime/semantic/hooks.rs:293` |
| Linux: interfacce AT-SPI Table, TableCell, Text, testo dei valori | [V] `rune:crates/rune-a11y/src/linux/` ; `changelog/unreleased/2026-12-18-atspi-table-interface.md` |
| Banco di prova ripetibile (`perf-bench`, `bench-suite.py`), senza risultati pubblicati | [V] `rune:examples/perf-bench/README.md` |

### Web

| Cosa | Evidenza |
|---|---|
| React 19.3.1 e Tailwind 4.3.5 **fermi**; shadcn 4.24.1 fermo al 04/12 | [V] registry.npmjs.org |
| Base UI **1.10.0** (18/12): focus nei modali, lettori di schermo, posizioni ai pixel | [V] https://github.com/mui/base-ui/releases/tag/v1.10.0 |
| `radix-ui` **1.9.1** e `react-dialog` 1.3.6 (17/12) | [V] registry.npmjs.org |
| Electron **45.8.2** (18/12), 46 in beta; Tauri **2.13.1**, 3.0.0-alpha.7 (13/12); three.js **0.188** (21/12) | [V] npm, crates.io, release GitHub |
| **HTML-in-Canvas stabile in Chrome 157**: DOM vivo dentro WebGL e WebGPU | [V] https://chrome.dev/css-wrapped-2026 ; https://developer.chrome.com/blog/html-in-canvas |
| 2026 in Chrome: transizioni di vista per elemento (147), `contrast-color` (147), `text-fit` e `flex-wrap: balance` (150) | [V] https://chrome.dev/css-wrapped-2026 |

## 2. Voti

Nessun 4: manca ovunque la prova ripetibile chiesta da `CRITERI.md`.

| # | Asse | Rune | Web | Kosmos (`kosmos.md`) |
|---|---|---|---|---|
| 1 | Spaziatura e layout | 2,5 | **3** | 3 |
| 2 | Stati e transizioni | **3** | **3** | 2,5 |
| 3 | Focus e tastiera | 2,5 | **3** | 2,5 |
| 4 | Accessibilità | 2,5 | **3** | 1,5 |
| 5 | Uscite e layout animati | **3** | **3** | 2 |
| 6 | Effetti | **3** | **3** | 1 |
| 7 | Componenti dati | 2,5 | **3** | 2,5 |
| 8 | Tema | **3** | **3** | 2,5 |
| 9 | Agenti e documentazione | **3** | **3** | 2,5 |
| 10 | Prestazioni di fotogramma | **2,5** | 2 | 2 |
| 11 | Memoria e peso | **2,5** | 1 | 0,5 |
| 12 | Testo e tipografia | **3** | **3** | 1,5 |
| 13 | IME e immissione | 2,5 | **3** | 1,5 |
| 14 | Scene 3D | 1 | **3** | 0 |
| 15 | Piattaforme | **3** | **3** | 1 |
| 16 | Prove e strumenti | 2,5 | **3** | 2,5 |
| 17 | Maturità | 1,5 | **3** | 1 |
| | **Totale su 68** | **43,5** | **48** | **30** |

### Motivi: Rune

| # | Perché |
|---|---|
| 1 | [V] Flexbox, griglia e blocchi propri, metriche per componente nel `Kit`. [N] densità globale e query sul contenitore: `density_for` solo per la barra delle schede (`rune:crates/rune-kit-core/src/shell/tab_strip/types.rs:71`) |
| 2 | [V] Molle analitiche che riprendono posizione **e velocità** (`rune:crates/rune-motion/src/spring.rs:217`); hover e pressione senza rieseguire la vista; movimento ridotto |
| 3 | [V] Trappole, `focus_group`, 13 passi d'instradamento dei tasti documentati. Aperto rune#11879: Esc chiude il modale sbagliato quando ce ne sono due |
| 4 | [V] Il testo statico ha l'interfaccia Text di AT-SPI (`rune:crates/rune-a11y/src/linux/node_text.rs:1`), cioè ciò che manca a GPUI; annunci con `Tx::announce`. [V] Le issue citano NVDA (46) e Orca (34). Non 3: le differenze di OpenCode non si leggono del tutto (opencode#75629), macOS si blocca (rune#11862), Orca provato da qualcuno: [N] |
| 5 | [V] Elemento condiviso con velocità, raggio e colore (`rune:crates/rune-el/src/el/motion.rs:557`), uscite montate finché finiscono, riordino a molla |
| 6 | [V] Sfocatura di sfondo con saturazione e contrasto (`rune:crates/rune-el/src/el/backdrop.rs:261`), gradienti radiali e conici (`…/el/visuals/paint.rs:152`, `:181`), opacità di gruppo (`:497`), maschere (`:636`), shader sull'elemento (`…/el/shader.rs:525`). Grana pronta: [N] |
| 7 | [V] `Table` con colonne bloccate e virtuali, `Tree`, `CodeEditor`, `DiffView`, `NodeGraph`, testo ricco. Solo `LineChart` e `BarChart` (`rune:crates/rune-kit-core/src/chart/`): Kosmos ne ha 46 |
| 8 | [V] Palette accessibile da tre colori in OKLab (`rune:crates/rune-kit-core/src/tokens/palette.rs:97`), contrasto alto (`tokens/contrast.rs:72`), segue sistema, movimento e trasparenza |
| 9 | [V] PNG, albero e input da script senza finestra, MCP, indice dei metodi generato. Contro: gli indici pesano 482 KB e 1,2 MB, si usano solo con `rg`; `anoma.ly/llms.txt` risponde 404 |
| 10 | [P] CPU per fotogramma misurata da noi il 23/11: ~1,36 ms contro 1,27 di GPUI (`docs/RENDERER.md`), ma su una Rune ormai riscritta. [V] A riposo non disegna. Contro: opencode#74577 segnala GPU alta a riposo su M1 Pro |
| 11 | [P] Finestra con una riga di testo, Windows 11, 25/11: 22,2 MB su Intel, 69,6 su RTX 3080 Ti, contro 37,5 e 31,9 di GPUI (`rune:examples/hello-floor/README.md`, misura **loro**). OpenCode: «as low as 40 MB CPU / 90 MB GPU» (note di 2.6.0). Contro: perdita di 3-5 MB/s segnalata su Windows (opencode#72893, aperta). Su Linux: [N] |
| 12 | [V] Motore proprio, bidi, spaziatura fra lettere (`rune:crates/rune-text-types/src/span/style.rs:268`), a capo «pretty» come Chromium (`…/el/text_spec.rs:612`), giustificazione di paragrafo (`rune:crates/rune-justify/`), subpixel. Sillabazione: non ancora |
| 13 | [V] XIM e `text_input_v3` propri. Ma la 2.6.0 è uscita con il **cinese rotto su X11 con fcitx5** (opencode#72061, chiusa lo stesso giorno). Pressione e inclinazione della penna: [N] |
| 14 | [V] Rotazioni e prospettiva CSS sull'elemento (`rune:crates/rune-el/src/el/visuals/motion.rs:239`, `:283`) e `Compositor` per passate proprie (`rune:crates/rune-host/src/compose.rs:71`). [N] mesh, glTF, scheletri, morph: zero riscontri. `rune-light` illumina i riquadri della UI, non è 3D |
| 15 | [V] Sei piattaforme, tre desktop con un'app distribuita. Wayland ha molte issue aperte (rune#11850, #11899, #11907) |
| 16 | [V] ~34.000 `#[test]`, renderer di riferimento su CPU, orologio virtuale, controllo del movimento. Non 3: la CI dei test su Linux e Windows non è mai verde (§5) |
| 17 | [V] MIT, un'app vera in produzione, un'azienda dietro. Contro: nessuna versione, nessuna PR accettata, si fissa una rev |

### Motivi: web

| # | Perché |
|---|---|
| 1-3 | [V] Tailwind, query sul contenitore, Base UI 1.10 per focus e modali. [I] È lo stato dell'arte, senza lacune rilevanti note |
| 4 | [I] L'unico stack con un albero maturo e lettori veri provati per anni. HTML-in-Canvas dà al canvas un DOM vivo |
| 5 | [V] Transizioni di vista per elemento da Chrome 147; `motion` 15.0.3 (15/12) |
| 6 | [I] Sfocatura, conici, maschere, fusione, filtri: completi |
| 7 | [V] TanStack Virtual 3.15.4 (18/12); [I] editor, grafici e griglie maturi e numerosi |
| 8 | [V] `contrast-color` in tutti i browser; [I] `light-dark()`, contrasto forzato |
| 9 | [V] shadcn: `llms.txt` (200), Skills, MCP. [I] In più i modelli lo conoscono già dall'addestramento |
| 10 | [I] Animazioni fluide sul compositore, ma stile, layout e React sul thread principale. Nessuna misura nostra |
| 11 | **[M]** tabella sotto. [V] Il solo runtime di Electron 45.8.2 per Linux è uno zip da 124-125 MB |
| 12-13 | [I] Riferimento per testo, IME, penna e tocco |
| 14 | [V] three.js 0.188 e react-three-fiber 9.8.2; con HTML-in-Canvas la UI entra nella scena |
| 15-17 | [I] Ovunque; Playwright 1.66 [V]; standard, licenze aperte, milioni di app |

**Memoria del web misurata qui** [M]: 23/12, macchina Linux aarch64 a 4 core, Xvfb 1280×800, senza GPU, tre corse, somma dei
PSS (`/proc/<pid>/smaps_rollup`) di tutto l'albero dei processi dopo 12-15 s. Lo script non è nel repo: va riscritto in
`scripts/` insieme alla misura di Kosmos.

| | Pagina vuota | `docs/anteprima.html` |
|---|--:|--:|
| Chromium 158, finestra `--app` (9 processi) | 251-270 MiB | 245-254 MiB |
| WebKitGTK 4.1, finestra GTK da Python (5 processi) | 294-295 MiB | 490-523 MiB |

Tre avvertenze. Chromium non è Electron: manca il processo Node. WebKitGTK è il motore di Tauri su Linux, ma qui ~93 MiB
sono dell'interprete Python: tolti quelli restano ~200 e ~400-430 MiB. Senza GPU la resa è software e la memoria sale.
**Conseguenza: su Linux «Tauri è leggero» non è confermato**; con la pagina vera pesa più di Chromium.

## 3. Metriche con cui Kosmos può superarli

Regole comuni: stessa schermata (`docs/anteprima.html` e la sua copia in Kosmos), stessa macchina Linux, build release,
almeno 5 corse alternate, mediana e p95, comando salvato in `scripts/`. Serve una **GPU vera** per 6, 10 e 14.

| Asse | Chi guida | Metrica e soglia | Come si riproduce |
|---|---|---|---|
| 1 Layout | Web | Difformità di spaziatura fuori scala su 20 schermate: 0, contro N del web | `style_guard` da una parte, lettura degli stili calcolati con Playwright dall'altra |
| 2 Stati | pari | Salto di velocità quando si inverte un'animazione a metà: 0 px/s | traccia per fotogramma a orologio fisso; sul web `getAnimations()` |
| 3 Focus | Web | Percorsi da sola tastiera riusciti su 30 (menu, modali annidati, tabella): 30 | input da script; stesso elenco con Playwright |
| 4 Accessibilità | Web | Nodi giusti (nome, ruolo, testo) su AT-SPI e frasi lette da Orca: ≥ Chromium | `atspi.py` sulle due finestre; registro di Orca |
| 5 Uscite | pari | Fotogrammi con salto oltre 1 px in 10 transizioni, elemento condiviso incluso: 0 | traccia dei rettangoli, come `motion-audit` di Rune |
| 6 Effetti | pari | ms di GPU con 1, 4 e 16 sfocature a 1280×800, a parità d'immagine | query di tempo; `fedelta.py` contro Chromium |
| 7 Dati | Web | 1 milione di righe: p95 ≤ 2 ms di CPU per fotogramma e PSS, contro TanStack Virtual | scorrimento da script; tracce di Chrome |
| 8 Tema | pari | Coppie testo/fondo sotto AA su 100 palette casuali: 0 | test di proprietà; `Kit::from_palette` sugli stessi semi |
| 9 Agenti | pari | Stesso compito e modello: chiamate, token, errori di compilazione, voto alla cieca | prova A-09, contro shadcn + MCP e Rune + MCP |
| 10 Fotogramma | Rune | CPU p95 e GPU p95 su 4 scene; risvegli al secondo a riposo: 0 | `KOSMOS_FRAME_STATS`; Rune `--clip-out`; `perf stat` |
| 11 Memoria | Rune | PSS a vuoto e con contenuto, peso del binario, primo fotogramma | somma dei PSS dell'albero, come sopra; proposta: ≤ 80 MiB con `anteprima` |
| 12 Testo | pari | Pixel diversi da Chromium su un corpus (latino, arabo, CJK, emoji) | `fedelta.py` sul corpus |
| 13 IME | Web | Sequenze riuscite su 40 (fcitx5 e ibus, X11 e Wayland, tasti morti): 40 | sessione con IME vero, input da script |
| 14 3D | Web | ms per fotogramma e PSS con lo stesso glTF animato, ombre, UI sopra | three.js 0.188 contro il riquadro di Kosmos |
| 15 Piattaforme | pari | Regressione visiva verde per piattaforma | CI. Superarli in numero non è realistico: basta la parità sui tre desktop |
| 16 Prove | Web | Secondi da modifica a verdetto; falsi rossi su 100 corse: 0 | `verify.sh --fast`; per il web Vite e Playwright |
| 17 Maturità | Web | Rotture per rilascio, giorni con `main` rosso | semver e storico della CI |

**Dove il 4 è più vicino** [I]: 11 contro il web, 13 contro Rune, 7 sui grafici, 16 sull'affidabilità.
**Dove non conviene promettere «superiore»** [I]: 15 e 17 contro il web, e l'ecosistema del 14.

## 4. Dieci cose da copiare da Rune

Licenza: **MIT**, © Anomaly (`rune:LICENSE`, `rune:Cargo.toml:214`). Il codice si può riusare tenendo l'avviso; font e
moduli di terzi hanno licenze proprie (`rune:THIRD_PARTY_NOTICES.md`).

| # | Cosa | Dove |
|---|---|---|
| 1 | Sfocature vicine o indipendenti fuse in un solo passaggio (fino a 32 per lotto), memoria resa a riposo | `crates/rune-render-fx/src/backdrop_blur/plan/batches.rs:273`, `plan.rs:23` |
| 2 | Contratto della sfocatura: filtro colore incluso, spenta con «riduci trasparenza» | `crates/rune-el/src/el/backdrop.rs:27`, `:261` |
| 3 | Opacità di gruppo che crea il livello solo se i contenuti si sovrappongono | `crates/rune-el/src/el/visuals/paint.rs:497` |
| 4 | Molla analitica con velocità ereditata | `crates/rune-motion/src/spring.rs:217`, `:342` |
| 5 | Elemento condiviso `matched(id)`, anche con movimento ridotto | `crates/rune-el/src/el/motion.rs:557` |
| 6 | Controllo WCAG sul fotogramma: nome, ruolo e focus, bersaglio, etichetta visibile, nomi doppi | `crates/rune-runtime/src/runtime/semantic/hooks.rs:293` |
| 7 | Testo statico leggibile da AT-SPI: è il progetto di riferimento per la correzione a monte in GPUI | `crates/rune-a11y/src/linux/node_text.rs:1` |
| 8 | MCP piccolo (albero, differenza, azione, input, cattura, attesa, orologio, controllo) | `crates/rune-cli/src/inspect_mcp/catalog.rs:98` |
| 9 | «Di chi è questo pixel?»: dall'immagine all'elemento | `crates/rune-ref/src/blame.rs:116` |
| 10 | Palette accessibile da fondo, testo e accento | `crates/rune-kit-core/src/tokens/palette.rs:97` |

Riserva: macchine a stati con gettone contro le risposte in ritardo (`crates/rune-core/src/machine.rs:85`) e giustificazione
di paragrafo (`crates/rune-justify/src/lib.rs`).

## 5. Limiti strutturali da sfruttare

**Rune**

- **Prove rosse** [V]: nelle ultime 100 corse di `linux-windows-tests.yml` (20-23/12) **nessuna è verde**: 74 fallite, 25
  annullate, 1 in corso (`gh api …/actions/workflows/linux-windows-tests.yml/runs`). Le cause non le ho lette.
- **Nessun punto fermo** [V]: niente tag né versioni, 4.731 commit in 13 giorni; nel changelog, regressioni corrette a decine.
- **Porta chiusa** [V]: «We don't take pull requests». Un difetto che ci blocca dipende da loro.
- **Tutto in casa** [V]: ~4,9 milioni di righe Rust in `crates/` (test e tabelle generate compresi), con driver, testo,
  IME e codec propri. Ogni errore già risolto altrove può ripresentarsi: il cinese su X11 ne è un esempio.
- **Un thread** [V]: vista, layout, disegno e invio insieme (`rune:PLAN.md` §3); il thread di resa è ancora un obiettivo.
- **Pochi grafici e nessun 3D** [V]: due vuoti che coincidono con i bisogni di Athena, Riftgate e Talos.

**Web**

- **Memoria** [M]: ~250 MiB di PSS prima di scrivere una riga di app.
- **Più motori** [I]: Tauri usa quello del sistema, quindi su Linux le novità di Chrome (HTML-in-Canvas, transizioni per
  elemento) non sono garantite. Electron le ha, ma porta il runtime da 124 MB.
- **Coerenza non imposta** [I]: nessuna guardia obbliga a usare i token. In Kosmos lo fa un test.
- **Confine di processo** [I]: dati grandi dal Rust alla pagina passano da serializzazione; in Kosmos no.

## 6. Non verificato

- **Rune non è stato compilato né eseguito**: i voti dicono che il codice c'è, non che funzioni. Il dato di CPU è del 23/11.
- Memoria di Rune **su Linux**: nessun dato. Quelli su Windows sono dell'autore, anche il confronto con GPUI.
- La memoria del web è senza GPU, su una macchina carica (load 9-17), con una sola pagina. Electron e Tauri **veri** non sono
  stati misurati: Chromium e WebKitGTK sono approssimazioni. I confronti trovati sul web si contraddicono e non li uso.
- La memoria di Kosmos nella stessa prova **non è stata misurata**: finché manca, «usiamo meno RAM» è un'ipotesi.
- Orca, NVDA, fcitx5 e ibus: nessuna prova nostra, né su Rune né sul web. I conteggi NVDA e Orca sono risultati di
  ricerca nelle issue, non difetti confermati.
- I voti del web segnati [I] vengono da conoscenza generale. HTML-in-Canvas: stato letto, funzione non provata.
- `PLAN.md` e `ARCHITECTURE.md` di Rune sono indietro rispetto al codice: dove divergono ho seguito `Cargo.lock` e `AGENTS.md`.
- Costo di Rune in un'app nostra (tempi di build, dimensione del binario): non misurato.
