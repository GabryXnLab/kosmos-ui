# Analisi critica di Kosmos (2026-11-23)

Quattro rapporti di subagenti, sola lettura, che hanno generato il piano v2 (`docs/PIANO.md`). Sono fotografie di quel
giorno: una voce le legge invece di rimisurare, e non si aggiornano (la serie nel tempo sta in `docs/MISURE.md` §KPI).

| File | Cosa contiene | Limiti |
|---|---|---|
| `passive.md` | feature passive rispetto al web, voce per voce con `file:riga`; 15 lacune in ordine d'impatto; incoerenze interne | lettura statica, nessuna build, nessuna prova con lettore di schermo |
| `riuso.md` | uso di Kosmos in Athena e Riftgate per cartella, stile a mano, doppioni locali, simboli mai usati, tendenza per fase | conteggi su testo, non su AST; fasi attribuite per data |
| `token.md` | costo in token dai transcript di Athena prima e dopo Kosmos, letture, errori di compilazione, sprechi | prezzi ipotizzati («$» relativi); campione «prima» di 6 commit |
| `stack.md` | Rune, gpui-kit 0.11, altri stack Rust, pratiche per agenti, limiti di GPUI con fonti | ricerca web; molte fonti di parte |

Sintesi: il costo marginale di una schermata è sceso (14,1k → 6,8k token per riga) ma il costo totale della UI è salito
(+48% per riga), perché il 44% della spesa è sviluppo di Kosmos e il bisogno di componenti nuovi non cala; le feature
passive sono coperte a metà (mancano scala di spaziatura, focus, accessibilità, uscite animate); l'impaginazione nelle
app si rifà a mano. Il piano v2 risponde punto per punto.
