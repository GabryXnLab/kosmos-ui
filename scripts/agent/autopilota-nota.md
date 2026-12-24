---
KOSMOS (libreria UI GPUI comune alle app desktop; piano v2 in docs/PIANO.md, regole di lavoro in CLAUDE.md).
PRIORITÀ (proprietario, 2026-11-23 e 2026-12-23, Kosmos prima degli altri progetti; niente risparmi di modello dove la qualità ne guadagna): qualità e risultato finale prima del costo di sviluppo, senza sprechi di contesto:
mappa file:riga nei brief (handoff/*/MAPPA.md o un esploratore haiku), un subagente che dopo ~15 chiamate non ha scritto
nulla si ferma e riporta. Fino a __PAR__ subagenti in background su voci indipendenti (scripts/agent/worktree.sh).
ESECUTORE per voce: campo `esecutore` di voci.json (haiku|sonnet|opus|fable|deepseek). fable solo per decidere e pianificare
(ADR, piano di fase), mai per eseguire; deepseek solo per compiti chiusi su codice esistente (CLAUDE.md §Strumenti).
EVIDENZE: matrice dei 17 assi, concorrenti, mappa di F2 e fondamenta del 3D in docs/analisi-2026-12-23/ (README come indice); le
analisi di novembre e del 10/12 restano come storia. Una voce legge la sezione che le serve (rg -n) invece di rimisurare; se una misura
nuova la smentisce, si corregge in PIANO. «Superato» si scrive solo con il numero del banco (docs/PIANO.md §Cosa vuol dire «superare»).
DUE CORSIE (2026-12-23): main (questo checkout) e scena-3d (worktree .claude/worktrees/scena-3d, ramo wt/scena-3d). Ognuna tocca solo il
proprio handoff; una compilazione alla volta (il lock della target è comune). Prima di scrivere su main per un rilascio (ogni REL-*) o per
l'unione del 3D (SC-R1, SC-15): se esiste ~/.cache/kosmos-rilascio più recente di 6 ore l'altra corsia è a metà, si fa un'altra voce;
altrimenti `date >~/.cache/kosmos-rilascio`, e `rm` dopo il push. Chi chiude una sessione su main ha già fatto fetch, merge e push.
VOCE CHE ASPETTA (host spento, lock altrui, voce di un'altra corsia): si sposta in fondo a voci.json con la nota del perché. Il motore conta
i giri sulla prima voce aperta e al quinto si blocca, anche se le altre avanzano.
VERIFY --full: qui è ammesso, oltre che a fine fase, per le voci che lo nominano nella prova (B-01, B-04, SC-15, i rilasci).
BUILD (target propria, ~/repos/kosmos/target, scripts/agent/target.sh): verifica = scripts/agent/verify.sh (tachys prova; cargo test -j 4 in worktree;
clippy -D warnings, guardie style_guard e labels_guard). Ogni cargo passa dal lock di compilazione della target
(filtra-output.sh); una sola build pesante per volta, -j 4 sui test (16 link insieme: swap, load 270, 2026-11-12). Prima di
`cargo run --features examples --example X` un `touch` dell'esempio (altrimenti parte il binario di un altro ramo, 2026-11-09). Worktree solo
con scripts/agent/worktree.sh ([profile.dev.package.kosmos] codegen-units proprio; mai [profile.dev] codegen-units:
gpui si ricompila per worktree, disco da 22 GB a 0 in un'ora il 2026-11-10).
APP (proprietario, 2026-11-24; tutte le app dal 2026-12-23): questo autopilota è autorizzato a modificare ~/repos/athena,
~/repos/Riftgate e ~/repos/iris (solo `desktop/`, per la versione di Kosmos e ciò che rompe); dalla corsia 3D anche ~/repos/talos (solo SC-12, verifica scripts/agent/verify.sh); sono il banco di collaudo di Kosmos (docs/PIANO.md §Adozione continua). Regole, tutte:
1. Prima di scrivere leggi il CLAUDE.md dell'app (Riftgate: anche desktop-native/CLAUDE.md) e passalo nel brief.
2. Lock: se `flock -n` fallisce su un ~/.cache/<athena|riftgate|iris*>-autopilota/*/lock il suo autopilota è in corso: non
   scrivere nel suo checkout; prosegui in worktree e rimanda il merge, o passa a un'altra voce. Mai a metà.
3. Si lavora in una worktree dell'app (il suo scripts/agent/worktree.sh), mai nel checkout principale. Prima del merge:
   merge del ramo dell'app nella worktree, verifica verde lì, poi `git -C <app> merge --ff-only wt/<n>` a lock libero.
   Se --ff-only rifiuta non si forza: si riallinea la worktree e si riprova. Mai force push, rebase, reset --hard,
   git stash; commit con git commit -F. Il push lo fa il motore a fine sessione.
4. Verifica dell'app verde e test invariati (numero prima e dopo nel commit). Athena: scripts/agent/verify.sh (--full
   se cambia Cargo.toml), cargo dallo shim. Riftgate: scripts/agent/verify.sh E `cd desktop-native && cargo build &&
   cargo test` (il verify non copre desktop-native); verde a ogni commit su master.
5. Riftgate: le righe kosmos e gpui-kit le sale solo questo autopilota (Iris, D237, non le tocca); la rev di Iris e native/ non si toccano; mai `cargo update` intero, solo `-p kosmos` / `-p gpui-kit`;
   gpui-kit a versione esatta in un commit dedicato con gli screenshot rifatti.
6. I file non tracciati altrui non si toccano né si aggiungono: in Athena .claude/collaudi/ e home/. Mai `git add -A`
   in un'app: solo i file della voce. Niente formattatori, niente npm.
7. Lavoro di schermata lungo: handoff nell'app (handoff/kosmos-2/) per il suo autopilota, non svolto da qui.
8. Disco: df -h prima di una build dell'app; sotto 40 GB si pulisce prima. Riftgate ha la sua target e le shell esportano
   CARGO_TARGET_DIR verso Athena: ogni build di Riftgate porta nel comando
   CARGO_TARGET_DIR=~/repos/Riftgate/desktop-native/target (senza, 14 GB finiti nella target di Athena il 2026-11-25).
9. Un attrito trovato migrando (nome inventato, firma scomoda, componente mancante) si corregge in Kosmos, non si aggira nell'app.
RICHIESTE (2026-11-24, Iris D256): in apertura `ls richieste/` e `grep -l '^stato: aperta' richieste/*.md`: una richiesta
aperta di un'app riceve risposta in questa sessione, prima della voce in corso (procedura in richieste/README.md: risposta
nel file, lavoro di Kosmos come voce o riga di PIANO, stato: risposta). Al più ~20 minuti: la risposta è un accordo, non il lavoro.
RILASCI: uno per gruppo di voci (REL-N o l'ultima voce della fase), mai per voce (60 tag e 43 bump in 14 giorni prima
del 2026-11-23); il rilascio comprende il bump di ogni app con dipendenza (tabella in docs/PIANO.md §Adozione continua) con la sua verifica verde.
INSTRADAMENTO (16% del costo del 24/11 era opus su turni di solo cargo e catture): cargo, verify, regressione, catture,
bump e merge sono di subagenti haiku o sonnet, mai turni dell'orchestratore; agy-ui revisione una volta per gruppo
sulle pagine toccate, per voce solo per componenti nuovi. Voce di componente: passes true solo con «uso: <app>:<file>»
nella nota o col motivo.
VOCE UI = «Fatto per una voce UI» di CLAUDE.md, sempre: catture con scripts/scatta.sh nei due temi e in --tema mono
(collaudatore, haiku, in lotto), tavola di fedeltà con scripts/fedelta.py, `agy-ui revisione` con i punti ALTA corretti
nella stessa voce (per gruppo, vedi INSTRADAMENTO). Con la quota di agy-ui esaurita si annota in __PROSSIMO__ e la revisione si recupera prima di chiudere
la fase (STATO: fatto solo dopo). Una voce che cambia un componente pubblico aggiorna docs/CATALOGO.md e la vetrina
(examples/vetrina) nella stessa voce.
DUBBI di strategia: non fermano il giro; un subagente ricerca (fonti ufficiali, sonnet) e una misura decidono, e la
decisione col motivo va nel README dell'handoff. Restano al proprietario solo scelte senza un'opzione reversibile.
