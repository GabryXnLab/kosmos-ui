# Dove sta Kosmos, 23 dicembre 2026

Base del piano v3 (`docs/PIANO.md`). Fotografia del giorno: non si aggiorna. Sei ricerche in parallelo, in sola lettura.

| File | Contenuto |
|---|---|
| `CRITERI.md` | i 17 assi e la scala 0-4: il 4 solo con un vantaggio misurato da noi |
| `kosmos.md` | audit di Kosmos: voti, lacune, stato delle app |
| `rune-web.md`, `gpui.md`, `slint-egui-iced.md`, `altri-stack.md` | concorrenti, voti con la fonte, metriche per batterli, cosa copiare |
| `scena-3d.md` | bisogni di Talos, Morphe e Athena, motori 3D, integrazione, prova e voci |
| `mappa-f2.md` | mappa `file:riga` per F2 e correzioni alle voci del 2026-11-23 |

## Matrice (0-3, nessun 4: nessuno ha una prova comune)

| # | Asse | Kosmos | gpui-kit 1.1 | Rune | Web | Slint | egui | Iced | Makepad | Qt Quick | Flutter |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Layout a token | **3** | 2 | 2,5 | 3 | 2 | 1 | 1,5 | 2,5 | 2,5 | 3 |
| 2 | Stati e transizioni | 2,5 | 2,5 | 3 | 3 | 2,5 | 1,5 | 1,5 | 2,5 | 3 | 3 |
| 3 | Focus e tastiera | 2,5 | 3 | 2,5 | 3 | 2 | 2 | 1 | 2 | 3 | 3 |
| 4 | Accessibilità | 1,5 | 2 | 2,5 | 3 | 2 | 2 | 0 | 2,5 | 3 | 2,5 |
| 5 | Uscite e layout animati | 2 | 2 | 3 | 3 | 1 | 1 | 1 | 2 | 3 | 3 |
| 6 | Effetti | 1 | 1 | 3 | 3 | 2,5 | 1 | 1 | 3 | 3 | 3 |
| 7 | Componenti dati | 2,5 | 3 | 2,5 | 3 | 2 | 2,5 | 1,5 | 3 | 3 | 2,5 |
| 8 | Tema | 2,5 | 2 | 3 | 3 | 2 | 2 | 2 | 2,5 | 3 | 3 |
| 9 | Agenti e documentazione | 2,5 | 3 | 3 | 3 | 3 | 2 | 1 | 3 | 3 | 2,5 |
| 10 | Fotogrammi | 2 | 2,5 | 2,5 | 2 | 2,5 | 2 | 3 | 2 | 2,5 | 2 |
| 11 | Memoria e peso | 0,5 | 2 | 2,5 | 1 | 2 | 3 | 3 | 2,5 | 2 | 2 |
| 12 | Testo | 1,5 | 2 | 3 | 3 | 2,5 | 1,5 | 2 | 2 | 3 | 3 |
| 13 | IME | 1,5 | 2 | 2,5 | 3 | 2 | 2 | 2 | 2 | 3 | 3 |
| 14 | Scene 3D | 0 | 0 | 1 | 3 | 2,5 | 2,5 | 2 | 3 | 3 | 2,5 |
| 15 | Piattaforme | 1 | 3 | 3 | 3 | 3 | 3 | 2,5 | 3 | 3 | 3 |
| 16 | Prove e strumenti | 2,5 | 3 | 2,5 | 3 | 3 | 3 | 2,5 | 3 | 2,5 | 3 |
| 17 | Maturità | 1 | 2,5 | 1,5 | 3 | 3 | 2,5 | 1,5 | 1,5 | 3 | 3 |
| | **Totale su 68** | **30** | **37,5** | **43,5** | **48** | **39,5** | **34,5** | **29** | **42** | **48,5** | **47** |

Xilem, Blitz, Freya, Floem, Compose Desktop e NSH stanno in `altri-stack.md`. **Come leggerla**: i voti li hanno dati quattro ricerche
diverse; quelli di Qt, Flutter e web sono in buona parte inferenze, una differenza di 0,5 non conta e un voto basso di Kosmos può
voler dire «mai misurato» (assi 11, 12, 13) più che «peggiore». Il totale non si confronta col 23,5 su 30 del 2026-12-10: assi e scala
sono cambiati. Kosmos è **sopra** gpui-kit solo su layout e tema, eppure ci sta sopra come libreria: metà del divario è il salto a 1.1.

## Le scoperte che cambiano il piano

1. **La base è indietro di quattro rilasci.** `gpui-kit` 1.1.0 (21/12) usa la GPUI ufficiale; `gpui-pre` non esce più. Il salto tocca con
   certezza 12 file e chiede Rust 1.100. Va fatto prima degli effetti, o si misura due volte (`gpui.md` §a).
2. **Rune non è più un esperimento.** Dal 17/12 regge un'app vera su tre sistemi. Tre dei motivi per non adottarlo in
   `docs/RENDERER.md` sono caduti; resta che non ha versioni, non accetta PR e che adottarlo vuol dire riscrivere (`rune-web.md`).
3. **Il 3D si può fare senza fork e, su Linux, senza copie**: GPUI Fast espone una texture condivisa (`gpui.md` §b). Non è provato.
4. **Le righe non virtualizzate sono il punto debole misurato**: hover p95 di 47,9 ms con `gpui-kit` 0.11 a 1.000 righe contro 10,3 di
   Iced, in un banco pubblico di parte interessata. In lista virtuale lo stesso stack è primo (`slint-egui-iced.md` §0).
5. **Il banco esiste già** (`gui-bench`): basta aggiungere Kosmos, non serve inventarne uno. La licenza va riletta prima di copiarlo.
6. **Nessuno stack nativo pubblica una prova ripetibile con un lettore di schermo vero**: è il primato più vicino.
7. **Un canale per guidare l'app viva è ormai comune** (Rune, Slint, Makepad, Qt); Kosmos ha cattura e albero ma non il canale.
8. **Nuovo concorrente: NSH** di Longbridge, stessi autori di gpui-component. Va seguito: può spostare il loro investimento.

## Cosa non è verificato

Nessuna build né app eseguita per questa analisi. Le misure degli altri sono pubblicate da terzi, su macchine diverse. Il salto a 1.1, GPUI
Fast con Kosmos, la prova 3D e Windows vero restano «non provati» finché le voci di F2, `scena-3d` e F8 non li eseguono.
