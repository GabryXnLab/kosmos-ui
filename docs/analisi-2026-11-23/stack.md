# Kosmos tra gli stack GPUI e gli altri: ricerca del 2026-11-23

Letto prima `docs/RICERCA-COMUNITA.md` (2026-11-11), che non ripeto. Nessun file modificato. Convenzioni: **[V]** è un fatto letto alla fonte, **[I]** è una mia inferenza, **[N]** è non trovato o non verificato. Le date sono quelle delle fonti.

## 1. Che cos'è «rune»

| Candidato | Esiste? | Fonte | Probabilità |
|---|---|---|---|
| **Rune di Anomaly** (gli autori di OpenCode): framework UI Rust a render GPU, con renderer, testo, layout e molle propri | **Sì [V]**. Creato 2026-10-22, 7,9k stelle, MIT, pre-release, ultimo push oggi. Il README dice che le PR non si accettano e che un agente deve lavorare dal repo. | https://github.com/anomalyco/rune · API: https://api.github.com/repos/anomalyco/rune · HN 2026-11-06: https://news.ycombinator.com/item?id=50394569 | **Alta, circa 85%.** Il proprietario usa OpenCode e il nome combacia. |
| rune-shell (shell Hyprland su GPUI), zackham/rune (note adesive su GPUI) | Sì [V], piccoli | https://github.com/jamespotz/rune-shell | Bassa |
| Player musicale Rune, linguaggio di scripting Rune | Sì [V], ma estranei a GPUI | https://github.com/Losses/rune | Quasi nulla |

**Rune non è «su GPUI».** Il PLAN dice di non forkare GPUI ma di riusare con licenza Apache-2.0 sum-tree, BoundsTree, cache delle righe di testo, codice IME e bridge web [V]. Il PLAN motiva così: GPUI ridisegna l'intera finestra a ogni fotogramma sporco, non ha group opacity né compositing a livelli, anima rirenderizzando le viste sul main thread e può andare in panic su borrow rientranti [V]. Fonte: https://github.com/anomalyco/rune/blob/dev/PLAN.md

Cosa fa Rune:
- Due thread: l'app manda diff all'albero di render, che anima da solo senza rieseguire viste né layout.
- Un pass unico con sei primitive, tra cui `Backdrop` (blur) e `Slug` (testo a contorni).
- Ambiente per agenti: headless, PNG, dump dell'albero, ispettore JSON su socket, scene con fixture, rendering deterministico, `llms.txt`, lint sul movimento e sui target tattili sotto i 44 pt.
- Hot patch di Rust misurato a circa 989 ms [V].

Stato:
- Il PLAN dichiara Rune pre-release e prevede anni di lavoro per un team umano.
- Il thread HN lo critica come «vibe coded», con il 99% dei commenti negativi sulla maturità [V].
- Non ci sono benchmark di Rune [N].

Se per «rune» il proprietario intendeva altro, nessun altro oggetto GPUI si chiama così. Altri candidati («Loungy», «Longbridge») sono reali ma più lontani come suono.

## 2. Mappa GPUI al 2026-11-23

**GPUI upstream** [V]
- Su crates.io `gpui` è fermo a 0.2.2 del 2025-10-22: https://crates.io/api/v1/crates/gpui
- Gli snapshot `gpui-pre` escono ogni settimana: 0.3.14 il 2026-11-23, 0.3.9 il 2026-10-12. https://crates.io/api/v1/crates/gpui-pre
- Il commit del 2026-11-20 «Wire up crates.io client in GPUI publishing xtask» (https://github.com/zed-industries/zed/pull/67278) fa pensare che la pubblicazione ufficiale stia tornando [I].
- La voce «Zed ha frenato GPUI» è un commento HN riferito a un post su Discord, senza data certa: https://news.ycombinator.com/item?id=47003569. I commit dell'ultima settimana la smentiscono in pratica (animazioni SVG senza re-render, native views, layout cache). https://api.github.com/repos/zed-industries/zed/commits?path=crates/gpui
- Il repo Zed ha 95,5k stelle [V]. Il fork `gpui-ce` ne ha 1,7k [V].

**Novità 2026**

| Area | Stato [V] | Fonte |
|---|---|---|
| Web/wasm | `gpui_web` fuso in main il 2026-02-26 (PR "basic"). Lacune dichiarate da gpui-kit: menu, tree-sitter, input, font CJK. Nel 2026-11 arrivano fix per iOS. | https://github.com/zed-industries/zed/pull/50228 · https://github.com/zed-industries/zed/pull/67259 |
| AccessKit | `accesskit` è dipendenza non opzionale di `gpui` in main. Bug aperti il 2026-11: nodi della cache persi, finestra Linux senza bounds, testo statico senza interfaccia Text AT-SPI, focus macOS. | https://raw.githubusercontent.com/zed-industries/zed/main/crates/gpui/Cargo.toml · https://github.com/zed-industries/zed/issues/67305 · https://github.com/zed-industries/zed/issues/66690 |
| Blur (finestra) | Wayland con protocollo `ext-background-effect` (PR #59842, 2026-06). Acrylic su Windows 11 rotto (#67282). Fix macOS 27 (#65361). | https://github.com/zed-industries/zed/pull/59842 |
| Blur di backdrop per elemento | **Non nel main.** La PR #63780 (blur variabile sotto maschera) è stata chiusa senza merge il 2026-09-04. | https://github.com/zed-industries/zed/pull/63780 |
| Native views | Composite nella scena su macOS, merge 2026-11-22. | https://github.com/zed-industries/zed/pull/67311 |
| Layout | Cache dei nodi tra i frame (#67222, #67223): PR aperte. | https://github.com/zed-industries/zed/pull/67222 |
| Hot reload | Feature `hot-reload` in `gpui/Cargo.toml`. Granularità e uso reale: [N]. | Cargo.toml sopra |

**gpui-component**
- Il README e il repo sono diventati **GPUI Kit** (`longbridge/gpui-kit`, 21,2k stelle, 98 issue).
- La licenza è Apache-2.0 per il codice e CC BY 4.0 per la prosa della documentazione. GitHub la mostra come «NOASSERTION» perché è mista. https://raw.githubusercontent.com/longbridge/gpui-component/main/README.md
- Versioni di `gpui-kit`: **0.11.0 il 2026-11-23**, 0.10.0 il 2026-11-16, 0.9.1 il 2026-11-09, 0.8.0 il 2026-10-19, 0.7.2 il 2026-10-12. Cadenza settimanale. https://crates.io/api/v1/crates/gpui-kit
- **Kosmos è fermo a `=0.7.0`: quattro minori indietro** [V per le versioni; il pin viene da `CLAUDE.md`].
- Contenuto: oltre 75 componenti, tabelle da centinaia di migliaia di righe, editor da 200k righe, Dock serializzabile, Markdown/HTML, grafici.
- Novità che toccano Kosmos:
  - strato `gpui-base` senza stile (modello Base UI);
  - AccessKit nel layer di interazione, con test;
  - test di integrazione headless;
  - wasm;
  - `gpui-shell` per estensioni JavaScript;
  - dalla 0.10: RTL globale, `reduced-motion` esplicito, roving focus in Tabs;
  - dalla 0.9: GridLayout trascinabile, transizioni di movimento.
- Release notes: https://api.github.com/repos/longbridge/gpui-component/releases/latest

**GPUI Fast** (fork Longbridge, opzionale con `features=["gpui-fast"]`)
- 673 stelle, sperimentale, Apache-2.0. Rendering incrementale e scroll layer.
- Benchmark dichiarato dagli autori (Linux, release): spinner da 5,91 a 0,73 ms, tabella da 3,07 a 0,54 ms, lista da 2,66 a 0,39 ms. Minor consumo di CPU in 75 storie su 76 della galleria. https://github.com/longbridge/gpui-fast
- Una critica indipendente ha un conflitto di interesse (l'autore sviluppa un concorrente). Misura 8,4 ms per un'etichetta in 3.000 righe con cache (92 ms senza) e 3,4 ms con gpui-fast. Ma il costo segue la dimensione dell'albero, non quella della modifica. https://braindetox.kr/en/posts/gpui_critique_rust_ui_framework.html (originale zortax, 2026-11-08)

**Altre librerie su GPUI** (stelle e push da API GitHub [V]; qualità non valutata [N])

| Libreria | Stelle | Ultimo push | Nota |
|---|---|---|---|
| adabraka-ui | 496 | 2026-02-19 | MIT, simile a shadcn, richiede il suo fork `adabraka-gpui`, docs.rs rotto sulla 0.3.9 |
| Ely-GPUI-Components | 570 | 2026-10-09 | MIT, demo nel browser |
| bezel | 205 | 2026-11-23 | stile SwiftUI, token via ambiente |
| guise | 141 | 2026-11-03 | stile Mantine |
| gpui-kumo | 4 | 2026-10-05 | con accessibilità |
| hig-gpui | 3 | 2026-10-24 | Apple HIG |

Fonte: https://api.github.com/search/repositories?q=gpui+component+library

- **gpuix** (`remorses/gpuix`): renderer React/Solid che pilota GPUI via Rust, pre-1.0. https://raw.githubusercontent.com/remorses/gpuix/main/README.md. Una demo di Svelte su GPUI esiste (`khromov/gpuix-svelte-sveltekit-shared-components-demo`).
- Il `ui` crate di Zed ha `Banner`, `Callout`, `ChoiceCard`, `KeybindingHint` e altri. È già coperto dalla ricerca dell'11/11 [V].
- Il storybook di Zed è stato rimosso (stessa ricerca).

**App notevoli oltre Zed** (awesome-gpui, mirror 2026-08, non letto il repo vivo: [N] sullo stato attuale)
- Codux, termy, zqlz, pgui, OpenMango, Vellum, hummingbird, hunk, Lumia, rox, Kallax, Loungy (dormiente).
- Longbridge Pro è l'app commerciale che ha dato origine alla libreria (README gpui-kit).
- Altre app con dati di base: https://upd.dev/zed-industries/awesome-gpui

## 3. Confronto fra stack (versione, stelle e licenza da crates.io e GitHub [V])

| Stack | Versione (data) | Stelle | Licenza | Accessibilità | Nota |
|---|---|---|---|---|---|
| GPUI | gpui-pre 0.3.14 (2026-11-23) | 95,5k (repo Zed) | Apache-2.0 | AccessKit in core, con bug aperti | Un sondaggio 2026 non riesce a far parlare lo screen reader [V] |
| Iced | 0.14.0 (2025-12-07) | 32,1k | MIT | Assente in mainline secondo Levien (https://linebender.org/blog/next-100-guis/, 2026-11-21) | Sviluppo lento |
| Slint | 1.19.0 (2026-11-16) | 24,7k | GPL-3.0 o licenze Slint (royalty-free/commerciale) | Fonti discordi | DSL `.slint`, live preview |
| Dioxus | 0.8.0-alpha.3 (2026-10-16) | 39,9k | Apache-2.0 | n/d 2026 [N] | Renderer nativo Blitz sperimentale |
| egui | 0.37.0 (2026-10-15) | 32,5k | Apache-2.0 | AccessKit di default, la più matura (wybxc 2026) | Layout e stile base |
| Freya | 0.5.4 (2026-11-22), 0.6 alpha | n/d | n/d | AccessKit | Ora indipendente da Dioxus (https://freyaui.dev/posts/0.4, 2026-07-16) |
| Makepad | crates.io 1.0.0 del 2025-05; usa git | 7,6k | MIT | n/d | DSL propria |
| Floem | 0.2.0 (2024-11) | 4,3k | MIT | n/d | Push 2026-09 |
| Xilem | 0.4.0 (2025-10-29) | 5,6k | Apache-2.0 | AccessKit | Non pronto (survey 2026-03) |
| Rune | git `dev` | 7,9k | MIT | AccessKit pianificato per M2 | Pre-release |
| Tauri / Electron | n/d [N] | n/d | n/d | quella del browser | Versioni non verificate |

Fonti: crates.io API e api.github.com per ogni riga; survey https://blog.wybxc.cc/blog/rust-gui-survey-2026/ (403 al fetch diretto, letto solo come estratto di ricerca).

**Fedeltà visiva** (ombre, gradienti, tipografia, animazioni):
- Web e Electron restano il riferimento: blur di backdrop, filtri, mask, conici e variable font sono gratis [conoscenza generale, non verificata alla fonte].
- GPUI: ombre e gradienti lineari sì. Backdrop per elemento no, né filtri generici [V sulla PR chiusa].
- Rune pianifica `Backdrop` e `UberQuad` con ombre e gradienti [V]. Il rendering è «non provato» rispetto a Chromium secondo il suo stesso PLAN.

**Adatto agli agenti**
- Nessuno studio confronta React/Tailwind con Rust GUI per LLM [N].
- Misura più vicina (HackerNoon 2026-06-17, solo token di input, tokenizer GPT-4): Svelte 1,000, Vue 1,115, Solid 1,196, React 1,254, Angular 1,381. Su 5 componenti piccoli, nessun Rust: https://hackernoon.com/we-measured-the-llm-token-cost-of-5-frontend-frameworks-angular-costs-38percent-more-than-svelte
- Levien cita danluu per dire che il costo LLM di Rust non è molto superiore ad altri linguaggi, ma non è una misura di UI (Linebender, 2026-11-21).
- Tempi di compilazione nel ciclo dell'agente: nessun dato pubblico [N]. Dato interno di Kosmos: scatto in meno di 10 s a build calda.
- [I] GPUI è poco rappresentato nei dati di addestramento rispetto a React. Le regole «non inventare API» di gpui-kit servono proprio a questo.

## 4. Efficienza in token

**Misure pubbliche trovate**

| Cosa | Numero | Qualità | Fonte |
|---|---|---|---|
| OpenUI Lang contro A2UI e json-render, 46 schermate, 6 modelli | 6.393 contro 15.433 e 10.909 token per schermata (prompt di sistema più output); circa -59% e -41% | Misura, ma pubblicata dall'autore di OpenUI; la latenza è stimata a 50 tok/s | https://www.openui.com/benchmarks |
| daisyUI contro Tailwind puro | circa -79% di HTML su un progetto da 100 file | **Stima**, non misura; data non indicata | https://daisyui.com/blog/generate-ui-with-less-token/ |
| Costo di contesto dei MCP (shadcn) | 195 token per 4 tool | Stima di un vendor terzo | https://policylayer.com/token-cost/shadcn |
| Storybook MCP / manifest | nessun benchmark | Il costo del manifest è dichiarato da Chromatic | https://storybook.js.org/docs/ai/manifests |

**Per React+Tailwind+shadcn contro toolkit nativi: nessuna misura pubblica di token o costo per schermata [N].**

**Pratiche note e applicabilità a una libreria Rust/GPUI**

| Pratica | Fonte | Applicabile a Kosmos |
|---|---|---|
| `llms.txt` come indice, `llms-full.txt` solo quando serve, un `.md` per componente | gpui-kit: ~380 voci, divulgazione progressiva, mappa delle sezioni, instradamento per argomento (https://raw.githubusercontent.com/longbridge/gpui-kit/main/skills/gpui-kit/SKILL.md, https://gpui-kit.com/llms.txt) | Sì. Il CATALOGO unico va spezzato e indicizzato. |
| Registry con server MCP | shadcn MCP accetta registri propri con prefisso `@namespace` (https://ui.shadcn.com/docs/mcp) | Parziale. Il modello di copia del sorgente non si applica a una crate. Un MCP minimo (`cerca`, `vedi`) sul catalogo sì. |
| Skill per Claude Code come plugin | `/plugin marketplace add longbridge/gpui-kit` [V] | Sì: Kosmos ha già la skill `usa-kosmos`. |
| DSL compatta | OpenUI Lang come sopra; `.slint` e Makepad DSL come famiglia; nessuna misura Slint o Makepad [N] | Solo [I]: una macro `rsx!` non misurata. Il rischio sono gli errori di compilazione opachi. |
| JSON→UI (A2UI 1.0, 2026-11-11) | Renderer React, Angular, Lit, Flutter, SwiftUI, Compose, Lynx. **Nessun renderer Rust/GPUI** (https://developers.googleblog.com/en/a2ui-10-build-delightful-fast-reliable-agentic-experiences/) | Lacuna di mercato. Serve solo se un agente di runtime compone schermate. |
| Figma MCP | n/d [N] | Non analizzato. |

## 5. Cosa il web dà gratis e lo stato in GPUI

| Funzione | Stato GPUI oggi |
|---|---|
| Backdrop blur per elemento | No in main (PR #63780 chiusa 2026-09-04). Blur finestra sì: Wayland `ext-background-effect` (#59842), macOS e Windows con bug aperti. Rune lo prevede come primitiva. |
| Accessibilità | AccessKit in core, ma con bug aperti (#66690, #66730, #67304, #67305, #66691). Gpui-kit lo copre nel suo layer con test. Non provato con uno screen reader reale. |
| Selezione del testo | `SelectableText` in gpui-kit 0.11 [V]; in GPUI core: [N]. |
| IME | Correzioni IME nell'editor di gpui-kit 0.11 [V]; Linux e web: [N]. |
| Animazioni | `with_animation` e SVG senza re-render (#66896, merge 2026-11-13) [V]. Animazioni di layout e di uscita: [N]. |
| Gradienti conici, maschere, filtri | [N] su GPUI. Rune: gradienti sì (primitiva `UberQuad`), conici non citati. |
| Container query, variable font, subpixel | [N]: non trovata nessuna fonte per GPUI. |
| Hot reload | Feature `hot-reload` in core [V]; Rune ~1 s [V]; subsecond di Dioxus già nella ricerca dell'11/11. |
| Wasm | Sì, di base (#50228) con lacune su input, menu e font CJK. |

Numeri sul tema è `KOSMOS_REDUCED_MOTION`: gpui-kit 0.10 ha un'impostazione esplicita di movimento ridotto e RTL globale, quindi Kosmos non è più il solo ad averla [V].

## 6. Dove GPUI batte Electron: numeri pubblicati

- **Non esiste un benchmark indipendente e riproducibile [N].** Le cifre sono dichiarazioni del venditore o blog non verificabili.
- Zed (aggiornata 2026-05-01): avvio sotto 1 s contro 3-5 s di VS Code; latenza di input sotto 10 ms contro oltre 50 ms sotto carico; RAM circa 600 MB contro 3-4 GB. La pagina non dice come sono state misurate. https://zed.dev/compare/vscode
- Un blog (tech-insider, retest luglio 2026) riporta 222 MB (5 processi) contro 3.549 MB a riposo. Non letto (403), solo estratto di ricerca: affidabilità bassa.
- Liste e tabelle enormi: gpui-kit dichiara «centinaia di migliaia di righe» virtualizzate e 120 FPS. Nessun benchmark indipendente.
- [I] La direzione (meno RAM e avvio più rapido) è coerente fra le fonti, l'ordine di grandezza no.

## Collocazione di Kosmos

- **Rispetto a gpui-kit:** Kosmos è uno strato di token, moduli di schermata e ricette sopra un lavoro già grande e molto attivo. Il suo valore è la coerenza visiva fra le app e la guida per agenti, non i componenti di base. [I]
- **Rispetto a Rune:** Rune parte da un renderer proprio e punta alla fedeltà a Chromium e all'ergonomia per agenti. Kosmos è molto più concreto oggi (140 colori, preset testati, vetrina), ma è legato ai limiti di GPUI (niente backdrop per elemento, animazioni sul main thread). [I]
- **Rispetto a React/HTML+CSS:** il web vince su fedeltà visiva, ecosistema e dati di addestramento degli LLM. GPUI vince su RAM e avvio, ma senza misure indipendenti. [I]

## 10 cose da copiare che la ricerca dell'11/11 non aveva (per impatto)

1. **Aggiornare il pin da `gpui-kit =0.7.0` a 0.11** (quattro minori; settimanale). Porta a11y, reduced-motion, RTL, GridLayout e fix IME. Prima una prova di compilazione e test con `-j 4`. [V]
2. **`llms.txt` + un `.md` per componente + `llms-full.txt`**, con divulgazione progressiva come gpui-kit (https://gpui-kit.com/llms.txt). Il `CATALOGO.md` unico paga ogni volta tutto il contesto.
3. **Regole di skill «non inventare API, leggi la fonte»**, mappa delle sezioni per grep e instradamento per argomento (SKILL.md di gpui-kit).
4. **Plugin di marketplace per Claude Code** oltre alla skill locale: `/plugin marketplace add`. Dà anche a Sonnet e DeepSeek un punto di ingresso unico.
5. **Ispettore JSON su socket, scene con fixture e rendering deterministico** (Rune PLAN): un agente verifica rect, ruoli e stili invece di leggere PNG. Kosmos ha già `scatta.sh` e Xvfb: manca la parte strutturata.
6. **Lint sul movimento e sui target sotto 44 pt** (Rune PLAN), accanto al test di contrasto già esistente.
7. **Separare comportamento e stile** (modello `gpui-base`): i moduli di Kosmos dovrebbero dipendere dal comportamento, non dal tema. [I]
8. **Benchmark per fotogramma come gate** (gpui_perf di GPUI Fast: ms mediani di CPU per spinner, scroll, tabella) invece di sole misure a mano. Kosmos ha già `KOSMOS_FRAME_STATS`.
9. **Server MCP minimo sul catalogo** (`cerca`, `vedi`, `esempio`) sul modello del registry shadcn. Nessun dato di risparmio pubblicato: da misurare prima di adottarlo.
10. **Un renderer A2UI per GPUI** come idea di lungo periodo: A2UI 1.0 non ha un renderer Rust (2026-11-11), quindi sarebbe terreno libero. Utile solo se un agente di runtime compone schermate. [I]

**Non verificato:** versioni di Tauri/Electron; stato di Blitz; accessibilità di Dioxus nel 2026; hot reload di GPUI; gradienti conici, maschere, filtri e variable font in GPUI; numeri indipendenti su RAM e avvio. Rischio residuo: gran parte dei dati di confronto viene da blog e README di parte.

File letto: `~/repos/kosmos/docs/RICERCA-COMUNITA.md`.
