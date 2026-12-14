"""Tavola 8: stati del vault: salute («Da sistemare»), da aggiornare, segnaposti, cestino, primo avvio. Uso: python3 gen/t78_salute.py"""
import pathlib
from t78_base import *

CSS = r"""
.hh{display:flex;align-items:center;gap:18px;flex-wrap:wrap}
.hh .tx{flex:1;min-width:220px}.hh h2{font:var(--heading);letter-spacing:var(--heading-ls)}
.hh p{margin-top:4px!important;font:var(--small)!important;color:var(--fg2)}
.kpis{display:flex;gap:8px;flex-wrap:wrap}
.kpi{display:flex;flex-direction:column;gap:3px;min-width:76px;padding:8px 12px;border-radius:var(--r-md);background:var(--raised);border:1px solid var(--line)}
.kpi b{font:600 20px/1 var(--font);font-variant-numeric:tabular-nums;color:var(--fg)}
.kpi span{font:var(--eyebrow);font-size:10.5px;letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3)}
.kpi.z b{color:var(--ok)}
.ring.s52{width:52px;height:52px}
.hgrid{display:grid;grid-template-columns:1fr 1fr;gap:12px}
.hc{--hc:var(--fg3);position:relative;display:flex;flex-direction:column;gap:10px;padding:14px 16px 14px 18px;border-radius:var(--r-lg);background:var(--raised);border:1px solid var(--line);box-shadow:inset 3px 0 0 var(--hc)}
.hc.full{grid-column:1/-1}
.hc .hd{display:flex;align-items:center;gap:8px}
.hc .hd .lab{font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--hc)}
.hc .hd .ago{margin-left:auto;color:var(--fg3);font:12px/1 var(--font)}
.hc h4{margin:0;font:600 14.5px/1.3 var(--font);color:var(--fg)}
.hc p{font:13px/1.45 var(--font)!important;color:var(--fg2)!important;max-width:none!important}
.hc .acts{display:flex;gap:8px;flex-wrap:wrap;margin-top:auto;justify-content:flex-end}
.hc .refs{display:flex;gap:6px;flex-wrap:wrap}
.cmp{display:grid;grid-template-columns:1fr auto 1fr;gap:10px;align-items:stretch}
.cmp .bx{display:flex;flex-direction:column;gap:6px;padding:10px 12px;border-radius:var(--r-md);background:var(--surface);border:1px solid var(--line)}
.cmp .bx small{display:flex;align-items:center;gap:6px;color:var(--fg3);font:12px/1.2 var(--font)}
.cmp .bx .math{font-size:16px}
.cmp .eqv{align-self:center;display:grid;place-items:center;width:30px;height:30px;border-radius:50%;background:color-mix(in srgb,var(--gold) var(--soft),transparent);color:var(--gold);font:600 15px/1 var(--font)}
.proofl{display:flex;align-items:center;gap:8px;color:var(--gold);font:12.5px/1.4 var(--font)}.proofl .i{width:15px;height:15px;flex:none}.proofl code{font:500 11.5px var(--mono);color:var(--fg2)}
.fb{display:flex;align-items:center;gap:10px;color:var(--fg2);font:12px/1 var(--font)}
.fb .bar{flex:1;height:6px;border-radius:99px;background:var(--surface);overflow:hidden}.fb .bar i{display:block;height:100%;background:var(--warn);border-radius:99px}
.fb b{font-variant-numeric:tabular-nums;color:var(--warn)}
.vs{display:flex;gap:10px;align-items:baseline;font:13px/1.4 var(--font);color:var(--fg2)}
.vs b{color:var(--fg);font-weight:500}
.cal{display:flex;gap:12px;padding:14px 16px;border-radius:var(--r-lg);border:1px solid color-mix(in srgb,var(--cc) 35%,transparent);background:color-mix(in srgb,var(--cc) var(--soft),transparent)}
.cal>.i{width:20px;height:20px;color:var(--cc);flex:none;margin-top:1px}
.cal h4{margin:0 0 4px;font:600 14.5px/1.3 var(--font);color:var(--fg)}
.cal p{font:13px/1.5 var(--font)!important;color:var(--fg2)!important}
.cal .acts{display:flex;gap:8px;margin-top:10px}
.ph3{--pc:var(--err);display:flex;gap:12px;padding:14px 16px;border-radius:var(--r-lg);border:1.5px dashed var(--pc);background:color-mix(in srgb,var(--pc) 6%,transparent)}
.ph3>.i{width:20px;height:20px;color:var(--pc);flex:none;margin-top:1px}
.ph3 h4{margin:0 0 3px;font:600 14px/1.3 var(--font);color:var(--fg)}
.ph3 p{font:13px/1.45 var(--font)!important;color:var(--fg2)!important}
.ph3 .chain{display:flex;align-items:center;gap:6px;flex-wrap:wrap;margin:8px 0 2px;font:500 12px/1 var(--font);color:var(--fg2)}.chain .i{width:13px;height:13px;color:var(--pc)}
.ph3 .acts{display:flex;gap:8px;margin-top:10px;flex-wrap:wrap}
.ph3.w{--pc:var(--warn)}
.embed.err{border-color:var(--err);box-shadow:inset 3px 0 0 var(--err)}
.pars{display:flex;gap:6px;flex-wrap:wrap}
.unk{display:flex;gap:12px;align-items:center;padding:14px 16px;border-radius:var(--r-lg);border:1.5px dashed var(--line2);background:var(--raised);color:var(--fg2);font:13px/1.45 var(--font)}
.unk>.i{width:20px;height:20px;color:var(--warn);flex:none}.unk b{color:var(--fg);font-weight:600}
.tools{display:flex;align-items:center;gap:10px;flex-wrap:wrap}
.trow{display:flex;align-items:center;gap:12px;height:56px;padding:0 12px;border-radius:var(--r-md);background:var(--raised);border:1px solid var(--line)}
.trow.hv{background:var(--hover);border-color:var(--line2)}
.trow .tx{flex:1;min-width:0}.trow .t{color:var(--fg);font:500 14px/1.2 var(--font)}.trow .s{color:var(--fg3);font:12px/1.4 var(--font)}
.trow .when{color:var(--fg3);font:12.5px/1 var(--font);white-space:nowrap}
.tlist{display:flex;flex-direction:column;gap:8px}
.empty{flex:1;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:14px;padding:28px;text-align:center}
.empty h2{font:var(--heading);letter-spacing:var(--heading-ls)}
.empty p{max-width:46ch;color:var(--fg2);font:var(--body)}
.acts3{display:grid;grid-template-columns:repeat(3,1fr);gap:12px;width:100%;max-width:720px;margin-top:6px;text-align:left}
.at{display:flex;flex-direction:column;gap:10px;padding:14px;border-radius:var(--r-lg);background:var(--raised);border:1px solid var(--line)}
.at.pri{background:var(--accent-soft);border-color:color-mix(in srgb,var(--accent) 40%,transparent)}
.at b{font:600 14px/1.3 var(--font);color:var(--fg)}.at span{font:12.5px/1.45 var(--font);color:var(--fg2)}
.ill{width:300px;max-width:100%;height:auto}
@container win (max-width:900px){.hgrid{grid-template-columns:1fr}.cmp{grid-template-columns:1fr}.cmp .eqv{justify-self:center}.acts3{grid-template-columns:1fr}.hc .acts .btn,.ph3 .acts .btn{height:38px}.hc .acts{justify-content:flex-start}}
"""

def top(icon_html, label, right=""):
    return f'<div class="sh-top"><button class="ibtn cb" aria-label="Apri l’albero">{ic("panel-left")}</button><div class="kn">{icon_html}{label}</div><span class="sp"></span>{right}</div>'

def win(state, crumb, rows, sheet, health=7, health_sel=False, trash_sel=False, empty=False, health_on=False):
    return (f'<div class="win" data-st="{state}">{titlebar(crumb, health=health, health_on=health_on)}<div class="body">{RAIL}'
            f'<main class="main vt" style="padding:0;overflow:hidden;container-type:normal">{tree(rows, health_sel=health_sel, trash_sel=trash_sel, empty=empty)}{sheet}</main></div></div>')

def hcard(cls, color, icon, label, ago, inner, acts, full=False):
    return (f'<article class="hc{" full" if full else ""}" style="--hc:{color}"><div class="hd">{icon}<span class="lab">{label}</span><span class="ago">{ago}</span></div>{inner}<div class="acts">{acts}</div></article>')

B = lambda txt, cls="": f'<button class="btn sm {cls}">{txt}</button>'
refs = lambda *xs: '<div class="refs">' + "".join(f'<span class="chip">{kic(k)}{t}</span>' for k, t in xs) + "</div>"
G = lambda i: ic(i, "i sm")

math2 = '<i>y</i> = <i>x</i> tan<i>θ</i> − ' + frac("<i>g x</i>²", "2 <i>v</i><sub>0</sub>²") + '(1 + tan²<i>θ</i>)'
cards = [
 hcard("", "var(--r-applica)", kic("eq", "i"), "Formula doppia", "rilevata oggi",
  f'<h4>La stessa formula compare in due posti</h4><div class="cmp"><div class="bx"><small>{kic("nota")}Nel testo di «Moto parabolico»</small><span class="math">{MATH_TRAIETTORIA}</span></div><span class="eqv">≡</span><div class="bx"><small>{kic("eq")}Oggetto «Equazione della traiettoria»</small><span class="math">{math2}</span></div></div>'
  f'<div class="proofl">{ic("shield-check")}<span>Equivalenza verificata dal CAS · chiave canonica coincidente <code>y − x·tanθ + g x²(1+tan²θ)/(2v₀²)</code></span></div>',
  B("Ignora") + B(f'{G("git-merge")}Sostituisci con incorporamento <b class="mono" style="font-weight:600">![[…]]</b>', "pri"), full=True),
 hcard("", "var(--k-fantasma)", kic("fantasma", "i"), "Nodo fantasma", "citato in 3 oggetti",
  '<h4><span class="wl gh">[[Resistenza dell’aria]]</span> non esiste ancora</h4>' + refs(("nota", "Moto parabolico"), ("nota", "Caduta dei gravi"), ("esercizio", "Es. 4.2 Cannone")),
  B(f'{G("link")}Collega a un oggetto…') + B(f'{G("plus")}Crea nota in Fisica 1 › Dinamica', "soft")),
 hcard("", "var(--k-fantasma)", kic("fantasma", "i"), "Nodo fantasma", "citato in 2 oggetti",
  '<h4><span class="wl gh">[[Momento d’inerzia]]</span> non esiste ancora</h4>' + refs(("nota", "Corpo rigido"), ("svolti", "Esercizi svolti: rotazioni")),
  B(f'{G("link")}Collega a un oggetto…') + B(f'{G("plus")}Crea nota in Fisica 1', "soft")),
 hcard("", "var(--fg3)", kic("grafico", "i"), "Oggetto orfano", "creato 5 giorni fa",
  f'<h4>Oscillazione smorzata</h4><p>Nessun collegamento in entrata né in uscita. Il tutor suggerisce un legame con prova: stesso modello fisico del <b>Pendolo semplice</b>.</p>',
  B(f'{G("folder")}Sposta in Oscillazioni') + B(f'{G("link")}Collega a «Pendolo semplice» · caso-di', "soft")),
 hcard("", "var(--warn)", kic("nota", "i"), "Blocchi sbiaditi", "non ripassati da 24 giorni",
  '<h4>2 dimostrazioni in «Teorema di Gauss»</h4><div class="fb"><span>Freschezza</span><span class="bar"><i style="width:32%"></i></span><b>32%</b></div>',
  B(f'{G("graduation-cap")}Ripassa ora · 3 min', "soft")),
 hcard("", "var(--warn)", kic("nota", "i"), "Blocchi sbiaditi", "non ripassati da 22 giorni",
  '<h4>1 dimostrazione in «Limiti notevoli»</h4><div class="fb"><span>Freschezza</span><span class="bar"><i style="width:41%"></i></span><b>41%</b></div>',
  B(f'{G("graduation-cap")}Ripassa ora · 1 min', "soft")),
 hcard("", "var(--r-contraddice)", kic("errori", "i"), "Disaccordo aperto", "da 3 giorni",
  '<h4>Segno del lavoro dell’attrito</h4><div class="vs"><b>Appunti di lezione</b><span class="math"><i>W</i> = +<i>μ</i><sub>d</sub> <i>m g d</i></span></div><div class="vs"><b>Mazzoldi, p. 112</b><span class="math"><i>W</i> = −<i>μ</i><sub>d</sub> <i>m g d</i></span></div><span class="rl" style="--rc:var(--r-contraddice);align-self:flex-start">contraddice</span>',
  B(f'{G("scale")}Risolvi confronto', "soft"), full=False),
]

def seg(items, on=0):
    return '<div class="seg">' + "".join(f'<button aria-pressed="{"true" if i == on else "false"}">{t}</button>' for i, t in enumerate(items)) + "</div>"

salute = (f'<section class="sheet">{top(ic("heart-pulse", "i sm") , "Da sistemare · Salute del vault", f"<button class=\"btn sm\">{ic(chr(114)+chr(101)+chr(102)+chr(114)+chr(101)+chr(115)+chr(104)+chr(45)+chr(99)+chr(119))}Ricontrolla</button>")}'
  f'<div class="scroll"><div class="hh"><div class="ring s52" style="--c:var(--ok);--p:94"><svg viewBox="0 0 52 52"><circle class="bg" cx="26" cy="26" r="21"/><circle class="fg" cx="26" cy="26" r="21"/></svg><b>94%</b></div>'
  '<div class="tx"><h2>Il quaderno è in ottima salute</h2><p>Athena propone, tu decidi: nessuna modifica parte senza il tuo clic. 304 oggetti controllati stamattina.</p></div>'
  '<div class="kpis"><div class="kpi"><b>2</b><span>Fantasmi</span></div><div class="kpi"><b>1</b><span>Doppie</span></div><div class="kpi"><b>1</b><span>Orfani</span></div><div class="kpi"><b>2</b><span>Sbiaditi</span></div><div class="kpi"><b>1</b><span>Disaccordi</span></div></div></div>'
  + seg(["Tutte 7", "Fantasmi 2", "Doppie 1", "Orfani 1", "Sbiaditi 2", "Disaccordi 1"]) + '<div class="hgrid">' + "".join(cards) + '</div></div></section>')

pend_embed = lambda bad, locked: f"""<div class="embed k-sim{' err' if bad else ''}" style="--c:var(--k-sim)"><header>{kic("sim")}<b>Pendolo semplice</b>{'<span class="chip warn">'+ic("lock")+'Sola lettura</span>' if locked else ''}<span class="sp"></span>{ic("external-link")}</header><div class="bd2"><div class="pars"><span class="chip{' err' if bad else ''}">{'L = −0,5 m' if bad else 'L = 1,2 m'}</span><span class="chip">θ₀ = 12°</span><span class="chip">g = 9,81 m/s²</span>{"<span class=\"chip\">T = —</span>" if bad else "<span class=\"chip gold\">T = 2,20 s</span>"}</div>{pendolo_svg('L = −0,5 m' if bad else 'L = 1,2 m', bad) if not bad else ''}</div></div>"""

daagg = (f'<section class="sheet">{top(kic("sim") , "Simulazione · Fisica 1 › Oscillazioni", f"<span class=\"chip warn\">{ic("lock")}Sola lettura protetta</span>")}'
  f'<div class="scroll"><div class="cal" style="--cc:var(--warn)">{ic("triangle-alert")}<div><h4>Sincronizzato da un’installazione più recente di Athena (schema v4)</h4><p>Questo oggetto contiene un blocco «Dati sensori» che questa versione non sa ancora leggere. I dati originali sono intatti e protetti: le modifiche sono bloccate finché non aggiorni l’app.</p><div class="acts">{B("Aggiorna Athena…", "pri")}{B("Perché?")}</div></div></div>'
  '<h1>Pendolo semplice</h1><p>Per piccole oscillazioni il periodo non dipende dall’ampiezza: <span class="math"><i>T</i> = 2<i>π</i>√(<i>L</i>/<i>g</i>)</span>. Qui sotto la simulazione con <span class="math"><i>L</i> = 1,2 m</span>.</p>'
  + pend_embed(False, True) +
  f'<div class="unk">{ic("lock")}<div><b>Blocco «Dati sensori» · schema v4</b><br>Athena non sa ancora leggerlo: resta conservato così com’è e tornerà utilizzabile dopo l’aggiornamento.</div></div></div></section>')

segn = (f'<section class="sheet">{top(kic("nota"), "Nota · Fisica 1 › Cinematica")}<div class="scroll"><h1>Moto parabolico</h1>'
  '<p>Tre incorporamenti di questa nota non si possono mostrare: Athena li segnala con una cornice tratteggiata e dice cosa fare.</p>'
  f'<div class="ph3">{ic("ban")}<div><h4>Ciclo di incorporamento bloccato</h4><p>«Cinematica 2D» incorpora a sua volta questa nota: mostrarla per intero non finirebbe mai.</p><div class="chain"><span class="chip">{kic("nota")}Moto parabolico</span>{ic("arrow-right")}<span class="chip">{kic("nota")}Cinematica 2D</span>{ic("arrow-right")}<span class="chip">{kic("nota")}Moto parabolico</span></div><div class="acts">{B(ic("x", "i sm") + "Rimuovi questo incorporamento", "soft")}{B("Apri «Cinematica 2D»")}</div></div></div>'
  '<p>Il grafico della traiettoria, con <span class="math"><i>v</i><sub>0</sub> = 20 m/s</span>:</p>'
  f'<div class="ph3 w">{ic("trash-2")}<div><h4>«Traiettoria del proiettile (prova 2)» è nel cestino</h4><p>Il grafico è stato spostato nel cestino 1 giorno fa e non è più mostrato qui. Non è andato perso.</p><div class="acts">{B(G("rotate-ccw") + "Ripristina dal cestino", "soft")}{B(G("link") + "Scegli un altro oggetto")}</div></div></div>'
  '<p>Per il periodo uso il pendolo, con la lunghezza che ho misurato in laboratorio:</p>'
  + pend_embed(True, False).replace('</div></div></div>', f'</div><div class="bd2" style="padding-top:0"><div class="proofl" style="color:var(--err)">{ic("triangle-alert")}<span>Parametro <b>L = −0,5 m</b> non valido: la lunghezza del pendolo deve essere maggiore di 0 (intervallo 0,1–10,0 m).</span></div><div style="display:flex;justify-content:flex-end;margin-top:10px">{B(G("rotate-ccw") + "Ripristina L = 1,2 m", "soft")}</div></div></div>', 1) +
  '</div></section>')

def trow2(kind, t, path, when, hv=False):
    return f'<div class="trow{" hv" if hv else ""}">{tile(kind, "sm") if False else kic(kind, "i")}<div class="tx"><div class="t">{t}</div><div class="s">{path}</div></div><span class="when">{when}</span>{B(G("eye") + "Anteprima", "ghost")}{B(G("rotate-ccw") + "Ripristina", "soft")}</div>'

cest = (f'<section class="sheet">{top(ic("trash-2", "i sm"), "Cestino · 3 oggetti")}<div class="scroll">'
  f'<div class="cal" style="--cc:var(--accent)">{ic("info")}<div><h4>Nulla viene cancellato in modo definitivo</h4><p>Gli oggetti nel cestino sono esclusi dal grafo e dalle viste, ma conservano blocchi e collegamenti: ripristinandoli tornano nella cartella d’origine e riattivano i loro collegamenti.</p></div></div>'
  '<div class="tools">' + seg(["Tutti", "Note", "Grafici", "Equazioni"]) + f'<span class="chip">{G("folder")}Tutte le materie{G("chevron-down")}</span></div>'
  '<div class="tlist">' + trow2("nota", "Appunti provvisori sugli urti", "Fisica 1 › Dinamica", "Eliminato 2 ore fa") + trow2("grafico", "Traiettoria del proiettile (prova 2)", "Fisica 1 › Cinematica", "Eliminato ieri", hv=True) + trow2("eq", "Formula inversa (bozza)", "Analisi 1 › Limiti", "Eliminato il 18 nov") + '</div></div></section>')

def ill():
    def t(x, kind, ico):
        return f'<rect x="{x}" y="19" width="52" height="52" rx="16" fill="var(--k-{kind}-soft)" stroke="var(--k-{kind})" stroke-opacity=".35"/><use href="#i-{ico}" x="{x + 13}" y="32" width="26" height="26" style="color:var(--k-{kind})" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>'
    return ('<svg class="ill" viewBox="0 0 300 90" aria-hidden="true">'
            '<path d="M66 45 Q 95 8 122 45" fill="none" stroke="var(--gold)" stroke-width="1.6" stroke-dasharray="5 4" stroke-linecap="round"/>'
            '<path d="M178 45 Q 207 8 234 45" fill="none" stroke="var(--gold)" stroke-width="1.6" stroke-dasharray="5 4" stroke-linecap="round"/>'
            '<path d="M264 36 Q 282 6 300 36" display="none"/>'
            + t(12, "nota", "file-text") + t(124, "eq", "sigma") + t(236, "grafico", "line-chart") + '</svg>')

at = lambda pri, ico, kind, t, d: f'<div class="at{" pri" if pri else ""}"><div class="tile md k-{kind}" style="--c:var(--k-{kind});background:var(--k-{kind}-soft)">{ic(ico)}</div><b>{t}</b><span>{d}</span></div>'
vuoto = (f'<section class="sheet">{top(ic("notebook", "i sm"), "Quaderno")}<div class="empty">{ill()}<h2>Il tuo Quaderno è pronto</h2>'
  '<p>Organizza note, grafici, simulazioni e formule in cartelle collegate fra loro: il grafo si costruisce da solo mentre scrivi.</p>'
  '<div class="acts3">' + at(True, "plus", "nota", "Crea la prima nota o equazione", "Parti da una pagina bianca o da una formula.") +
  at(False, "download", "formulario", "Importa un vault Obsidian", "File .md, [[wikilink]] e lavagne .canvas.") +
  at(False, "sparkles", "mappa", "Genera dalle tue fonti", "Athena legge gli appunti dello Studio e propone note.") + '</div></div></section>')

STATI = [("salute", "Da sistemare · salute"), ("da-aggiornare", "Oggetto da aggiornare"), ("segnaposti", "Incorporamenti rotti"), ("cestino", "Cestino"), ("vuoto", "Primo avvio vuoto")]
strip = '<div class="dev"><b>Tavola 8</b>' + "".join(f'<a href="#{k}">{v}</a>' for k, v in STATI) + '<span class="sp"></span><span>chiaro · scuro · fermo · cassetto</span></div>'
body = ('<div class="page">' + strip +
  win("salute", ["Quaderno", "Da sistemare"], vault_rows(), salute, health_sel=True, health_on=True) +
  win("da-aggiornare", ["Quaderno", "Fisica 1", "Oscillazioni", "Pendolo semplice"], vault_rows(sel="Pendolo semplice", flag_obj="Pendolo semplice"), daagg) +
  win("segnaposti", ["Quaderno", "Fisica 1", "Cinematica", "Moto parabolico"], vault_rows(sel="Moto parabolico"), segn) +
  win("cestino", ["Quaderno", "Cestino"], vault_rows(), cest, trash_sel=True) +
  win("vuoto", ["Quaderno"], vault_rows(empty=True), vuoto, health=0, empty=True) + '</div>')

COMMENT = """Tavola 8 (V-03): stati del vault. Generata da gen/t78_salute.py (token da athena-v2/studio-v3.html).
Ancore (si combinano con virgola): #salute (default) #da-aggiornare #segnaposti #cestino #vuoto · #chiaro #scuro #fermo #cassetto
Traduzione in GPUI: HealthTray = Card + ProgressRing + Segmented + HealthProposalCard (nuovo, Athena: barra sinistra tinta, testata, azioni;
regola 4: Athena propone, lo studente accetta con un clic); Callout (warning/info); EmbedPlaceholder = cornice tratteggiata --err/--warn;
TrashView = ListRow 56 px con Ripristina; EmptyVaultState = EmptyState con IconTile::Lg e archi tratteggiati oro. Nessun «Elimina definitivamente»."""
out = pathlib.Path(__file__).resolve().parent.parent / "stati-salute.html"
out.write_text(page("Athena · Vault · Tavola 8 · Stati e salute", body, CSS, COMMENT, [k for k, _ in STATI], "salute", "if(tok.includes('fine'))$$('.scroll').forEach(e=>e.scrollTop=e.scrollHeight);"))
print("scritto", out, out.stat().st_size)
