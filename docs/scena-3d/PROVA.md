# SC-01: prova di L1, L2 e kiss3d sulla GPU vera (2026-12-24)

**Stato: parziale.** L1 e L2 sono misurati alle due risoluzioni, ma con la macchina **carica** (carico 16-27 su 8 thread:
build di altri progetti e, in parte, le nostre). kiss3d non è misurato: il PC di casa si è spento prima della fine della sua
build. Il confronto L1/L2 vale, perché i casi sono stati alternati nelle stesse condizioni; le soglie di CPU e di intervallo
non si possono dichiarare né raggiunte né mancate a macchina libera.
Uscite grezze: `prova/esiti-2026-12-24.txt`. Finestre vere: `prova/finestre-l1-l2.jpg` (sopra L1, sotto L2).

## Macchina
| | |
|---|---|
| CPU, memoria | Ryzen 5 PRO 2400G, 8 thread, 14,6 GB; 3,7-5,5 GB di swap in uso durante le prove |
| GPU | Vega 11 integrata, `RADV RAVEN`, Mesa 26.1.8, Vulkan; `TIMESTAMP_QUERY` presente (letto da `AdapterInfo`) |
| Sistema | NixOS 26.05, kernel 7.3.9, rustc 1.99.1 |
| Sessione vera | Hyprland (Wayland), 1920×1080 a 60 Hz. **Non usata** |
| Sessione di prova | KWin 6.6.6 `--virtual` 2880×1620, GPU vera; la pagina vuota va a 60,0 fotogrammi/s, p50 16,7 ms |
| Spazio | 25 GB liberi alla fine; la target della prova era 3,0 GB a metà delle build |

## Cosa si misura
Scena uguale nei due modi: 200 tori da 500 triangoli (geometrie distinte, 200 disegni), corpo da 80.000 triangoli con 21
giunti e 4 influenze, suolo, ombra 2048² con 9 campioni, MSAA 4×. Attorno, una pagina GPUI semplice, **non** una pagina di Kosmos.
- **Intervallo**: fra due fotogrammi 3D nuovi, alla fine del `present` di GPUI.
- **UI CPU**: tempo di CPU del thread della UI per fotogramma, tutto compreso. **UI muro**: dall'inizio del fotogramma al
  primo compito dopo il `present`; comprende attese e prelazioni. «In più» = modo meno pagina vuota (differenza dei percentili).
- **Posa → schermo**: dalla lettura della posa alla fine del `present`; il compositore non è compreso.
- **GPU scena**: timestamp delle due passate. In L2 il device di GPUI non ha i timestamp: resta il tempo GPU del processo
  (contatore del kernel, `fdinfo`), una **media** per fotogramma che comprende GPUI e le copie.
- **Memoria**: PSS più memoria grafica del processo (`fdinfo`). Con la GPU integrata è tutta RAM; la PSS da sola non la vede.

## Prima misura: una texture d'atlante nuova a ogni fotogramma
Immagine sintetica, `paint_image` più `drop_image` di quella vecchia, nessuna scena.

| | 1280×720 (20 s) | 2560×1440 (15 s) |
|---|---|---|
| `paint_image` + `drop_image`, p50 / p95 | 2,3 / 3,7 ms | 7,8 / 10,0 ms |
| UI CPU in più, p50 / p95 | 2,9 / 3,3 ms | 11,3 / 11,9 ms (¹) |
| Fotogrammi/s | 59 | 27 |

(¹) Pagina vuota a 2560×1440 misurata solo con GPUI Fast: base 3,0 / 4,1 ms.

Sotto carico il solo trasporto a 2560×1440 non regge i 30 fotogrammi/s, qualunque sia il motore.

## Tabella delle soglie
15 s per caso dopo 5 s di riscaldamento, carico 16-17. Le soglie sono quelle di `scena-3d.md` §4, non spostate.

| Misura | Soglia | L1 | L2 | kiss3d |
|---|---|---|---|---|
| **1280×720** intervallo p50 / p95 | p95 ≤ 16,7 ms | 20,7 / **32,0** | 16,7 / **21,8** | non misurato |
| fotogrammi/s | 60 | 45 | 60 | non misurato |
| UI CPU in più, p50 / p95 | ≤ 2 / ≤ 4 ms | **4,7 / 5,4** (²) | **2,8** / 3,8 | — |
| UI muro in più, p50 / p95 | — | 9,4 / 10,2 (²) | 5,0 / 7,2 | — |
| GPU scena p95 | ≤ 8 ms | **9,2** (10,2 nel giro da 20 s) | non misurato | non misurato |
| GPU del processo, media | — | 13,1 | 10,4 (pagina vuota 1,1) | non misurato |
| posa → schermo p95 | ≤ 34 ms | **43,6** | 10,5 | — |
| PSS in più | ≤ 150 MB | 18 | 8 | non misurato |
| PSS + memoria grafica in più | — | **170** (³) | 110 | non misurato |
| a riposo, 10 s | 0 fotogrammi 3D | 0 | 0 | — |
| 10 minuti, memoria stabile | entro 5 MB | non misurato | non misurato | — |
| **2560×1440** intervallo p95 | ≤ 33 ms | **55,9** | **35,5** | non misurato |
| fotogrammi/s | 30 | 20 | 36 | non misurato |
| UI CPU in più, p50 / p95 | ≤ 8 ms | **17,5 / 19,5** | 1,5 / 1,8 | — |
| GPU scena p95 | — | 19,3 | non misurato | non misurato |
| posa → schermo p95 | — | 90,3 | 9,2 | — |
| PSS + memoria grafica in più | — | 338 (³) | 235 | non misurato |

In **grassetto** i valori oltre la soglia. La pagina **vuota** ha già un intervallo p95 di 17,9-18,0 ms sotto questo carico:
la soglia di 16,7 ms, uguale al periodo dello schermo, non la passa nemmeno senza 3D. (²) Pagina vuota di `gpui-pre` misurata a carico 24 e L1 a carico 17: la
differenza è per difetto. A carico pari (24-25) L1 costa 6,1 / 6,8 ms di CPU e 13,3 / 16,4 ms di muro in più.
(³) Con `MemoryHints::MemoryUsage`, 10 s; con il valore predefinito la memoria grafica di L1 era 328-358 MB invece di 212.

### Tagli di qualità, 1280×720, 10 s, carico 24-27
| | L1 GPU scena p95 | L1 fotogrammi/s | L1 UI muro p50 | L2 GPU processo | L2 fotogrammi/s |
|---|---|---|---|---|---|
| ombra 2048², MSAA 4× | 9,9 ms | 43 | 18,3 ms | 10,4 ms (a carico 17) | 60 |
| ombra 1024², MSAA 4× | 7,9 ms | 42 | 17,3 ms | 9,0 ms | 60 |
| ombra 1024², senza MSAA | 3,5 ms | 51 | 14,6 ms | 5,3 ms | 60 |

Ridurre la GPU a un terzo non riporta L1 a 60: sotto carico il limite è il trasporto sul thread della UI, non la scena.

## Decisione
**Trasporto: non ancora deciso; i numeri favoriscono L2.** Nelle stesse condizioni L2 tiene 60 fotogrammi/s dove L1 ne fa
43-45, ha un quarto della latenza e a 2560×1440 costa al thread della UI un decimo. Manca L1 a macchina libera, che è ciò
che distingue «L1 non basta» da «L1 non basta sotto carico». Regola fissata prima della misura che manca:
- L1 a 1280×720 con UI CPU in più p95 ≤ 4 ms e intervallo entro la soglia → L1 predefinito ovunque, L2 dove c'è GPUI Fast;
- altrimenti → L2 predefinito dove c'è GPUI Fast, L1 come ripiego con scala di resa ≤ 1.

In entrambi i casi **L1 a 2x non è una strada**: 8-10 ms di sola `paint_image`. Serve la scala dinamica, oppure L2.

**Motore: non deciso.** Manca kiss3d. Il motore minimo nostro fa la scena intera, con pelle e ombra, in 182 righe fra
Rust e WGSL (geometria esclusa); non è un confronto di prestazioni.

**wgpu: 31.** Non viene dai tempi ma da un vincolo provato: L2 prende device e vista da GPUI Fast 0.1.24, che usa wgpu 31.
Lo stesso sorgente del motore compila e disegna con la 30 e con la 31; per il motore cambia solo un campo di
`TextureDescriptor`. L1 ha un device suo e può usare la stessa versione.

**Qualità su questa GPU**: ombra 2048² con MSAA 4× supera gli 8 ms in tutti i giri. Con ombra 1024² si sta a 7,9, al limite.

## Da sapere per SC-04 e SC-05
- **`gpui-fast` 0.1.24 non compila con rustc 1.99.1**: usa `std::mem::DropGuard`, instabile (E0658). La prova usa una copia
  corretta (`prova/toppa.sh`); un rustc più nuovo non è stato provato. Riguarda chiunque accenda `gpui-fast`.
- `open_window` torna un `Task` in GPUI Fast 0.1.24, un `Result` in `gpui-pre` 0.3.14. wgpu 31 aggiunge
  `texture_binding_view_dimension` a `TextureDescriptor`.
- La texture dinamica di GPUI Fast è `Bgra8Unorm`, senza `COPY_SRC`: la codifica sRGB va nello shader, una cattura chiede
  una tela a parte. I timestamp sul suo device si accendono solo con la feature `bench-support`.
- Per il device di L1 chiedere `MemoryHints::MemoryUsage`: ~116-146 MB in meno a 1280×720.
- kiss3d: la pelle entra solo dal caricatore glTF (`set_skin` è privata); la prova genera un GLB in memoria.

## Rifare e completare
```bash
docs/scena-3d/prova/completa.sh        # 60 s per caso; SOLO=1 salta la compilazione
```
Copia, compila, aspetta un carico sotto 2 (al più 30 minuti per caso, poi misura comunque: il carico è scritto in ogni esito),
misura tutto, compresi kiss3d, tempo GPU di L2 e 10 minuti continui, e riporta in `prova/risultati/`. Host e ambiente come
`scripts/su-pc.sh`. Apre solo un KWin virtuale con cartella di runtime e bus propri.
`prova/quando-acceso.sh` la lancia una volta sola se il PC risponde (al più 3 tentativi, `risultati/fatto` alla fine). Riga di
crontab, **non installata**, da togliere dopo: `*/20 8-20 * * * <radice del repo>/docs/scena-3d/prova/quando-acceso.sh`.
`completa.sh` non è mai stato eseguito per intero e `metro` (kiss3d) non è mai arrivato alla fine della compilazione.

## Limiti
- Giri da 10-20 s invece di 60, uno per caso; niente ripetizioni a macchina libera.
- Un altro processo usava la GPU (un browser senza finestra) e la frequenza letta variava fra 400 e 1240 MHz: anche i tempi GPU
  possono essere peggiori del vero.
- Ritmo del KWin virtuale, non di uno schermo: 60 Hz da un timer, nessuna misura di quando il pixel appare.
- L1 e L2 stanno su due GPUI diverse: la pagina vuota costa 3,3 ms di CPU con `gpui-pre` (carico 24) e 2,1 con GPUI Fast (carico 17).
- La memoria grafica somma `drm-memory-vram` e `drm-memory-gtt` per client; non è verificato se conti due volte le condivise.
