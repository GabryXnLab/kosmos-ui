# Concorrenti «altri stack» al 2026-12-23

Famiglia: Xilem/Masonry, Dioxus Native/Blitz, Freya, Makepad, Floem; fuori dal Rust Flutter, Qt Quick, Compose Desktop; novità trovata: **NSH**. Criteri: `CRITERI.md`. Nessuna build locale: tutto è [V] (letto alla fonte oggi), [P] (misura altrui), [I] o [N]; [M] non compare. Nessun 4: richiede una misura nostra a parità di contenuto e macchina.

## 1. Novità

| Stack | Stato oggi | Cosa conta | Fonte [V] |
|---|---|---|---|
| **NSH** (Longbridge, gli autori di gpui-component) | repo del 2026-10-14, v0.11.0 oggi, 5.490 stelle, Apache-2.0 | TSX o Rust, viste **native** (GTK4, AppKit, Win32, iOS, Android, web, terminale) e anche un backend GPUI Fast; `nsh/base` senza stile; `llms.txt` con ogni pagina in `.md`, trace senza finestra, UI generata da AI in sandbox | https://github.com/longbridge/nsh · https://nsh.dev/llms.txt |
| **gpui-kit 1.0.0 / gpui-fast 0.1.23** | usati dal banco del 16/12 | Kosmos è fermo a `=0.11.0` | https://huacnlee.github.io/gui-bench/data.json |
| Makepad | crate fermo a 1.0.0 (2025-05); repo vivo (push 22/12), MIT | riscrittura grande: ~200 moduli di widget, vetro con piramide di sfocatura condivisa, albero semantico proprio con adattatore AT-SPI, AppKit, UIA; IME XIM/Win32/AppKit; glTF, skinning, ombre; comando remoto via socket (grab, strumenti dell'app), patch a caldo JIT, manuale per agenti | https://github.com/makepad/makepad (`libs/a11y`, `libs/atspi`, `libs/gltf`, `widgets/core/src/{backdrop,gauss_view}.rs`, `docs/agents/`) |
| Freya | 0.6.0-alpha.5 (13/12), 3.520 stelle, MIT, ora `freya-rs/freya` | Skia; maschere, ridisegno della sola parte cambiata (PR #2648), Combobox, Table, ColorPicker, Calendar, docking, router animato, `llms.txt`, skill, test con `find::role` | releases; `website/public/llms.txt`, `skills/freya/SKILL.md` |
| Floem | tag 0.2.0 (2024-11), workspace **0.3.0 non pubblicato**, molto attivo (3 merge oggi) | **`crates/mcp`**: server MCP nell'app (localhost con token), banco senza finestra, test di accessibilità e benchmark dell'albero, parley 0.14, renderer Vello/vger/Skia/tiny-skia, molle | https://github.com/lapce/floem (`crates/mcp/src/lib.rs`) |
| Xilem/Masonry | 0.5.0 (3/12), Apache-2.0 | sottofinestre (tooltip, selector), cascata di proprietà per stati e temi, layout «CSS», test con Vello CPU deterministici; senza tema chiaro/scuro proprio | note di rilascio v0.5.0 |
| Parley / Vello | Parley 0.14.0 (2/12); Vello 0.12.1, sparse strips 0.5.0 (7/12) | Parley: **ri-shaping ai bordi di riga**, spezzature dentro le legature, riordino bidi L1, niente letter-spacing nelle scritture corsive; sillabazione non ancora. Vello CPU «ampiamente usabile», catene di filtri lineari, sfocatura di rettangoli arrotondati più veloce; API non stabile | CHANGELOG di Parley; rilascio `sparse-strips-v0.5.0` |
| Blitz / Dioxus | Blitz 0.3.0-beta.8 (17/12), Dioxus 0.7.12, 0.8.0-alpha.4 | HTML/CSS con Stylo, Taffy, Parley, AccessKit, muda; `onresize`, pointer capture; eventi di composizione IME dal 14/12, `DeleteSurrounding` aperto (#1986) | README e release Blitz |
| Flutter | stable **3.50.4** (21/12) | Impeller predefinito anche su desktop dalla 3.47 (agosto); multi-finestra sperimentale; `flutter_scene` (MIT, sull'API Flutter GPU) è un motore 3D con editor e MCP; a11y Linux in rifacimento (PR #196281, #198402; bug #196368) | https://startdebugging.net/2026/08/flutter-3-47-impeller-default-renderer-on-desktop/ (terzi) · https://github.com/bdero/flutter_scene |
| Qt | 6.12.1 (nov 2026) | 6.11: Canvas Painter, Quick 3D con SSGI/SSR; 6.12: preferenza di movimento dal portale Linux, AT-SPI con expanded, `qmlpreview`; skill ufficiali, MCP della documentazione e MCP di anteprima QML; `llms.txt` 200 | https://doc.qt.io/qt-6/whatsnew612.html · https://doc.qt.io/agentictools/ |
| Compose Desktop | 1.13.0 (1/12) | 1.12: MCP sperimentale su Hot Reload (screenshot, albero semantico, click, testo, log); 1.13: AOT, avvio a freddo 2017 → 424 ms (demo JetBrains, M1 Ultra) [P]; **a11y Linux non supportata** | https://kotlinlang.org/docs/multiplatform/compose-desktop-accessibility.html · https://blog.jetbrains.com/kotlin/2026/08/compose-multiplatform-1-12-0/ |
| Altri nuovi | zgui (ago, 618 stelle, CSS con Stylo, sperimentale); CPUI (28/11, 2.696 stelle, solo CPU, dichiara 28 MB a finestra ferma e avvio < 100 ms su macOS, non verificato); Vizia 0.5.0 (12/12) | | README dei tre repo |

## 2. Misure pubblicate [P]

**gui-bench**, corsa 2026-12-16: stessa dashboard, Core Ultra 7 270K Plus, GPU Intel integrata, Arch, compositor Wayland senza schermo, 1280×800 a 144 Hz. **Conflitto d'interesse**: banco e NSH sono dello stesso autore/organizzazione. Unità (ms, MB, ms di CPU/s) secondo la mia lettura [I]. Flutter, Qt e Tauri vengono dalla corsa del 4/12. https://huacnlee.github.io/gui-bench/data.json

| 1.000 righe non virtualizzate | avvio | RSS fermo | CPU ferma | hover | scroll fps |
|---|---|---|---|---|---|
| NSH (Rust) | 119 | 90 | 0,22 | 5,7 | 142 |
| Freya | 466 | 144 | 2,7 | 8,0 | 141 |
| Dioxus Native | 231 | 134 | 4,2 | 11,9 | 143 |
| Floem | 1.390 | 471 | 0,12 | 12,6 | 64 |
| Flutter | 724 | 340 | 0,07 | 41 | 18 |
| Qt | 321 | 236 | 5,5 | 39 | 115 |
| **gpui-kit 1.0.0** | 203 | 166 | **19,2** | **39** | **33** |

Lista virtuale da 1.000.000 di righe (RSS / avvio): Freya 51/230, zgui 65/64, NSH 95/91, gpui-kit 91/99, Floem 90/182, Flutter 141/300, Qt 127/161. A 30 righe: Freya 50 MB, gpui-kit 92 MB.

Secondo banco (Zortax, autore di zgui, 1/12, i9-13900K + RTX 3080 Ti): hover a 3.500 / 33.000 elementi zgui 0,8/1,7 ms, Freya 1,9/5,1, Floem 2,7/7,6, Dioxus 3,6/10,8, gpui-kit 0.11 **11,7/118,9**; con la vista `cached` la voce di navigazione scende a 6,0 ms, la riga di tabella no. RAM per riga: gpui ~71 KB, Freya ~82, Floem 376. https://blog.zortax.de/posts/benchmarking-gui-frameworks

Peso: dimensioni dei binari non confrontate alla stessa fonte [N]. Blitz #286 (aperta): 85-200 MB per demo semplici, segnalazioni degli utenti.

## 3. Voti (0-4)

X = Xilem/Masonry, B = Dioxus Native/Blitz, Fr = Freya, Mk = Makepad, Fl = Floem, Ft = Flutter, Qt = Qt Quick, C = Compose Desktop, N = NSH. La lettera è l'evidenza. I voti **I** vengono da conoscenza generale: valgono poco, ±0,5 non è una differenza.

| # | Asse | X | B | Fr | Mk | Fl | Ft | Qt | C | N |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Spaziatura e layout | 2V | 2,5V | 2V | 2,5V | 2,5V | 3I | 2,5I | 3I | 2,5V |
| 2 | Stati e transizioni | 1,5V | 2I | 2,5V | 2,5V | 2,5V | 3I | 3V | 3I | 2,5V |
| 3 | Focus e tastiera | 1,5I | 2I | 2V | 2V | 2V | 3I | 3I | 3I | 2I |
| 4 | Accessibilità | 2V | 2V | 2V | 2,5V | 2V | 2,5V | 3V | 1,5V | 2V |
| 5 | Uscite e layout animati | 1I | 1,5I | 2,5V | 2I | 2I | 3I | 3I | 3I | 2,5V |
| 6 | Effetti | 1,5V | 2I | 2,5V | 3V | 1,5I | 3I | 3I | 3I | 2V |
| 7 | Componenti dati | 1V | 1,5I | 2,5V | 3V | 2V | 2,5I | 3I | 2I | 2,5V |
| 8 | Tema | 1V | 2,5I | 2,5V | 2,5V | 2V | 3I | 3I | 2,5I | 2,5V |
| 9 | Agenti e documentazione | 1,5V | 1,5V | 2,5V | 3V | 2V | 2,5V | 3V | 2,5V | 3V |
| 10 | Fotogramma | 1,5I | 2P | 2,5P | 2I | 2P | 2P | 2,5P | 2I | 3P |
| 11 | Memoria e peso | 2I | 2P | 2,5P | 2,5I | 2P | 2P | 2P | 1I | 2,5P |
| 12 | Testo | 2,5V | 2,5V | 2,5I | 2I | 2V | 3I | 3I | 2,5I | 2,5V |
| 13 | IME e immissione | 2V | 1,5V | 2V | 2V | 2I | 3I | 3V | 2,5I | 2,5I |
| 14 | Scene 3D | 0N | 0,5V | 0,5V | 3V | 0N | 2,5V | 3V | 0I | 0N |
| 15 | Piattaforme | 2,5I | 2,5V | 3V | 3V | 2,5V | 3I | 3I | 2,5V | 3V |
| 16 | Prove e strumenti | 2V | 2I | 2,5V | 3V | 2,5V | 3I | 2,5V | 3V | 2,5V |
| 17 | Maturità | 1V | 1V | 1,5V | 1,5V | 1V | 3V | 3,0V | 2,5V | 1V |

Note sui voti:
- **4**: in Makepad l'adattatore esiste su tre desktop più iOS, ma nessuna prova con lettori veri trovata [N]. In Freya, Floem, Xilem, Blitz l'accessibilità è AccessKit; idem sulla prova con lettori [N].
- **6**: Freya ha sfocatura su immagine e maschere (Skia); sfocatura di sfondo per elemento non confermata [N].
- **9**: Makepad, Qt, Compose, Floem hanno un canale in cui l'agente guida l'app viva; NSH ha documentazione per modelli e trace.
- **10-11**: NSH primo sul banco, ma banco suo e 2 mesi di vita: niente 4.
- **14**: per Freya e Blitz è solo grafico 3D (plotters) o texture wgpu incollata; per Makepad la composizione dentro i widget è `SceneScope3D` (`draw/src/scene_3d.rs`), qualità non provata.
- **Licenza**: Makepad MIT (crate interni MIT/Apache), Qt LGPL/commerciale, gli altri permissivi.

## 4. Dove il migliore è qui, e come dimostrare di superarlo

Stessa regola per tutti: stessa dashboard, stessa macchina, comando nel repo. La base esiste: `huacnlee/gui-bench` (aggiungervi Kosmos; licenza del banco da verificare).

| Asse | Da battere | Metrica |
|---|---|---|
| 2, 5 | Flutter, Compose, Qt | elenco di 12 transizioni (hover, pressione, focus, uscita, riordino, espansione, elemento condiviso, interruzione a metà…): quante passano un test senza finestra con valore intermedio verificato; salto massimo in px all'interruzione |
| 3 | Qt | percorso solo tastiera su 10 schemi (menu, dialog, tabella, albero, form…): % di azioni raggiungibili, ritorni di focus corretti |
| 4 | Qt | dump AT-SPI della stessa schermata: nodi senza nome/ruolo/bounds, testo statico leggibile con interfaccia Text, sessione Orca scriptata con annunci attesi |
| 6 | Makepad (vetro), Qt, Flutter | ms di GPU per fotogramma con 1/8/32 superfici sfocate a 1080p e differenza di immagine rispetto al riferimento |
| 7 | Qt, Makepad | tabella 1.000.000 × 20: hover, ordinamento, scroll p99, RSS; numero di componenti dati con tastiera e a11y passate |
| 9 | Makepad, NSH, Qt, Compose | stesso compito dato a Sonnet su Kosmos e sul rivale: turni, token, errori di compilazione, difetti nella cattura; tempo modifica → cattura |
| 10 | NSH (banco suo), zgui | hover p95 e scroll p99 a 1.000 e 3.000 righe; **0 commit a finestra ferma** e < 0,3 ms di CPU/s |
| 11 | Freya (RSS 50 MB), zgui (avvio 64 ms) | RSS a finestra vuota e a 30/1.000 righe, avvio fino al primo fotogramma, binario release strip |
| 12, 13 | Qt, Flutter; Parley in Rust | corpus di shaping (bidi, arabo spezzato, emoji, legature a fine riga) confrontato con HarfBuzz/ICU; matrice IME (preedit, caret, posizione candidati, tasti morti) su X11 e Wayland con ibus/fcitx5 |
| 14 | Qt Quick 3D, Makepad | stesso glTF con skinning e morph dentro un pannello con UI sopra: fps, VRAM, selezione corretta |
| 15, 17 | Flutter, Qt, NSH | piattaforme provate in CI con cattura; app vere in produzione |
| 16 | Flutter, Makepad | secondi da salvataggio a fotogramma nuovo; quota di componenti con test senza finestra e golden |

## 5. Cosa copiare (idee; codice solo con la licenza indicata)

| Da | Cosa | Licenza |
|---|---|---|
| NSH | navigazione `llms.txt` con ogni pagina anche in `.md`; guide di design e di codice per modelli; trace senza finestra; controllo delle classi a build; base senza stile separata dal tema | Apache-2.0 |
| gui-bench | banco a input reali in compositor senza schermo, metriche `idle_commits` e `idle_cpu` | licenza non letta [N] |
| Makepad | piramide gaussiana condivisa fra superfici di vetro disgiunte, costruita solo nei fotogrammi che la chiedono (`backdrop.rs`); un solo albero semantico letto da lettori, agenti e test; registro tipizzato dei token con intervalli e test di deriva (`theme_tokens.rs`); richieste annotate sullo schermo verso l'agente | MIT |
| Floem | server MCP nell'app: solo localhost, token, rifiuto di `Origin` | MIT |
| Freya | indice di skill con regole brevi; query di test per ruolo e testo; ridisegno della sola parte danneggiata | MIT |
| Parley | ri-shaping ai bordi di riga, editor con AccessKit (`text_accessibility.rs` di Masonry) | Apache-2.0 |
| Masonry | Vello CPU nei test: catture deterministiche senza soglia | Apache-2.0 |
| Compose | strumenti MCP `get_semantic_tree`, `get_ui_error`, `get_logs` sopra il ricaricamento a caldo | Apache-2.0 |
| Qt | skill per compito (scrivere, rivedere, testare, documentare); preferenza di movimento dal portale (Kosmos la legge già) | solo idee |
| flutter_scene | editor 3D con MCP, test di resa incrociati fra backend | MIT |

## 6. Conseguenze per il piano [I]

1. Il divario su GPUI è misurato da terzi e pesa su Kosmos: hover e CPU a riposo crescono con gli elementi non virtualizzati. Servono subito un banco nostro, l'aggiornamento di gpui-kit e una regola «niente lista non virtualizzata oltre N righe», con `cached`/GPUI Fast.
2. NSH va valutato nella ricognizione (backend GPUI, stesso gruppo di gpui-component: possibile spostamento del loro investimento).
3. «Agente guida l'app viva» è ormai parità (Makepad, Floem, Compose, Qt, NSH): Kosmos ha cattura e albero, non un canale.
4. Vetro e sfocatura hanno un modello Rust leggibile e MIT (Makepad): input diretto per R-08.
5. 3D: in Rust solo Makepad; fuori Qt e flutter_scene. Se è un asse da vincere, va progettato a livelli (riquadro wgpu facoltativo).

## 7. Non verificato

- Niente build né esecuzione: nessuna affermazione su resa, IME, lettori di schermo o 3D è provata.
- Voti [I] di Flutter, Qt, Compose su layout, focus, animazioni, testo, componenti: non riletti alla fonte.
- Le misure di gui-bench e Zortax sono di parte e su una sola macchina ciascuna; unità di `data.json` dedotte; README della corsa non letto; `gpui-kit` del banco non virtualizza nello scenario «app».
- Novità Flutter 3.47/3.50 da fonti terze; note ufficiali di 3.50 non lette.
- Makepad: letti intestazioni e albero dei file, non il codice; widget contati dai nomi. Freya e Floem: titoli di PR e documenti.
- Binari e peso non confrontati; CPUI, zgui, Vizia, Kael solo README o metadati.
