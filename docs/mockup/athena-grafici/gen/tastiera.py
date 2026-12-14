import re, math, html as H
SRC='~/repos/kosmos/docs/mockup/athena-v2/studio-v3.html'
OUT='~/repos/kosmos/docs/mockup/athena-grafici/tastiera.html'
L=open(SRC,encoding='utf8').read().split('\n')
css='\n'.join(L[7:373])            # righe 8..373 (dentro <style>)
sprite='\n'.join(L[375:430])       # <svg ...><defs> ... fino all ultimo symbol
rail=re.search(r'<nav class="rail".*?</nav>',L[437]).group(0)
# la rail a icone di Studio vale solo con .ic (Banco ha la rail a 204 px)
css=css.replace('.rail{width:64px}.rail .nav{font-size:0;gap:0;justify-content:center;padding:0;position:relative}.rail .nav .n,.rail .nav .rbd{display:none}',
 '.ic .rail{width:64px}.ic .rail .nav{font-size:0;gap:0;justify-content:center;padding:0;position:relative}.ic .rail .nav .n,.ic .rail .nav .rbd{display:none}')
css=css.replace('.rail .nav[href="ripasso.html"]::after','.ic .rail .nav[href="ripasso.html"]::after')
css=css.replace('.win{height:calc(100vh - 32px);min-height:640px}\n.main.nbm','.main.nbm')
extra_sym='''
<symbol id="i-keyboard" viewBox="0 0 24 24"><path d="M10 8h.01"/><path d="M12 12h.01"/><path d="M14 8h.01"/><path d="M16 12h.01"/><path d="M18 8h.01"/><path d="M6 8h.01"/><path d="M7 16h10"/><path d="M8 12h.01"/><rect width="20" height="16" x="2" y="4" rx="2"/></symbol>
<symbol id="i-delete" viewBox="0 0 24 24"><path d="M20 5H9l-7 7 7 7h11a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2Z"/><line x1="18" x2="12" y1="9" y2="15"/><line x1="12" x2="18" y1="9" y2="15"/></symbol>
<symbol id="i-corner-down-left" viewBox="0 0 24 24"><polyline points="9 10 4 15 9 20"/><path d="M20 4v7a4 4 0 0 1-4 4H4"/></symbol>
<symbol id="i-arrow-right-to-line" viewBox="0 0 24 24"><path d="M17 12H3"/><path d="m11 18 6-6-6-6"/><path d="M21 5v14"/></symbol>
<symbol id="i-info" viewBox="0 0 24 24"><circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><path d="M12 8h.01"/></symbol>
<symbol id="i-undo" viewBox="0 0 24 24"><path d="M9 14 4 9l5-5"/><path d="M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5a5.5 5.5 0 0 1-5.5 5.5H11"/></symbol>
<symbol id="i-redo" viewBox="0 0 24 24"><path d="m15 14 5-5-5-5"/><path d="M20 9H9.5A5.5 5.5 0 0 0 4 14.5A5.5 5.5 0 0 0 9.5 20H13"/></symbol>
<symbol id="i-mouse-pointer" viewBox="0 0 24 24"><path d="M4.037 4.688a.495.495 0 0 1 .651-.651l16 6.5a.5.5 0 0 1-.063.947l-6.124 1.58a2 2 0 0 0-1.438 1.435l-1.579 6.126a.5.5 0 0 1-.947.063z"/></symbol>
<symbol id="i-function" viewBox="0 0 24 24"><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 17c2 0 2.8-1 2.8-2.8V10c0-2 1-3.3 3.2-3"/><path d="M9 11.2h5.7"/></symbol>
<symbol id="i-move" viewBox="0 0 24 24"><path d="M12 2v20"/><path d="m15 19-3 3-3-3"/><path d="m19 9 3 3-3 3"/><path d="M2 12h20"/><path d="m5 9-3 3 3 3"/><path d="m9 5 3-3 3 3"/></symbol>
<symbol id="i-ruler" viewBox="0 0 24 24"><path d="M21.3 15.3a2.4 2.4 0 0 1 0 3.4l-2.6 2.6a2.4 2.4 0 0 1-3.4 0L2.7 8.7a2.41 2.41 0 0 1 0-3.4l2.6-2.6a2.41 2.41 0 0 1 3.4 0Z"/><path d="m14.5 12.5 2-2"/><path d="m11.5 9.5 2-2"/><path d="m8.5 6.5 2-2"/><path d="m17.5 15.5 2-2"/></symbol>
<symbol id="i-shapes" viewBox="0 0 24 24"><path d="M8.3 10a.7.7 0 0 1-.626-1.079L11.4 3a.7.7 0 0 1 1.198-.043L16.3 8.9a.7.7 0 0 1-.572 1.1Z"/><rect x="3" y="14" width="7" height="7" rx="1"/><circle cx="17.5" cy="17.5" r="3.5"/></symbol>
<symbol id="i-dot" viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/></symbol>
<symbol id="i-grid-3x3" viewBox="0 0 24 24"><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M3 9h18"/><path d="M3 15h18"/><path d="M9 3v18"/><path d="M15 3v18"/></symbol>
<symbol id="i-maximize-2" viewBox="0 0 24 24"><polyline points="15 3 21 3 21 9"/><polyline points="9 21 3 21 3 15"/><line x1="21" x2="14" y1="3" y2="10"/><line x1="3" x2="10" y1="21" y2="14"/></symbol>
<symbol id="i-download" viewBox="0 0 24 24"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" x2="12" y1="15" y2="3"/></symbol>
<symbol id="i-play" viewBox="0 0 24 24"><polygon points="6 3 20 12 6 21 6 3"/></symbol>
<symbol id="i-settings-2" viewBox="0 0 24 24"><path d="M20 7h-9"/><path d="M14 17H5"/><circle cx="17" cy="17" r="3"/><circle cx="7" cy="7" r="3"/></symbol>
<symbol id="i-check-circle" viewBox="0 0 24 24"><circle cx="12" cy="12" r="10"/><path d="m9 12 2 2 4-4"/></symbol>
'''
sprite=sprite+extra_sym+'</defs></svg>'
def ic(n,c='i'): return f'<svg class="{c}" aria-hidden="true"><use href="#i-{n}"/></svg>'

# ---------- tipografia matematica ----------
V=lambda s:f'<i class="m-var">{s}</i>'
SL=lambda c='':f'<b class="m-slot s{" "+c if c else ""}"></b>'
SLB=lambda c='':f'<b class="m-slot{" "+c if c else ""}"></b>'
sup=lambda s:f'<span class="m-sup">{s}</span>'
sub=lambda s:f'<span class="m-sub">{s}</span>'
def frac(n,d): return f'<span class="m-frac"><span>{n}</span><span>{d}</span></span>'
RAD='<svg class="rad" viewBox="0 0 9 16" preserveAspectRatio="none" aria-hidden="true"><path d="M.6 9.6 2.6 8.6 5 14.8 8.6 .7" vector-effect="non-scaling-stroke"/></svg>'
def sqrt(b,n=''): return f'<span class="m-sqrt">{f"<span class=m-idx>{n}</span>" if n else ""}{RAD}<span class="rb">{b}</span></span>'
def delim(o,b,c): return f'<span class="m-delim">{o}</span>{b}<span class="m-delim">{c}</span>'
def integ(lo,hi): return f'<span class="m-int"><span class="sym">∫</span><span class="lim"><span>{hi}</span><span>{lo}</span></span></span>'
def big(sym,lo,hi): return f'<span class="m-big"><span>{hi}</span><span class="sym">{sym}</span><span>{lo}</span></span>'
def limit(u): return f'<span class="m-lim"><span>lim</span><span class="u">{u}</span></span>'
def mat(r,c):
    cells=''.join('<b class="md"></b>' for _ in range(r*c))
    return f'<span class="m-mat ico" style="--mc:{c}"><span class="mb l"></span><span class="mg">{cells}</span><span class="mb r"></span></span>'
def vec(n): return f'<span class="m-mat ico" style="--mc:1"><span class="mb l"></span><span class="mg">{"".join('<b class="md"></b>' for _ in range(n))}</span><span class="mb r"></span></span>'
CARET='<u class="m-caret"></u>'

# ---------- tasti ----------
def K(i,h,c='',t=None): return dict(id=i,h=h,c=c,t=t)
def k(s,c=''): return K(s,H.escape(s),c)
vk=lambda s:K(s,V(s),'v')
digit=lambda s:K(s,s,'d')
op=lambda s,i=None:K(i or s,s,'op')
fn=lambda s:K(s,s,'fn')

T123A=[[vk('x'),vk('y'),K('frac',frac(SL(),SL()),'tpl','Frazione'),K('sq',V('x')+sup('2'),'tpl','Quadrato')],
 [vk('z'),vk('t'),K('pow',V('x')+sup(SL()),'tpl','Potenza'),K('sqrt',sqrt(SL()),'tpl','Radice quadrata')],
 [K('pi',V('π'),'v'),K('e',V('e'),'v'),K('nroot',sqrt(SL(),SL()),'tpl','Radice n-esima'),K('sub',V('x')+sub(SL()),'tpl','Pedice')],
 [op('(','lp'),op(')','rp'),K('abs',delim('|',SL(),'|'),'tpl','Valore assoluto'),op('!','fact')]]
T123B=[[K('i',V('i'),'v'),K('inf','∞','op')],[op('<','lt'),op('>','gt')],[op('≤','le'),op('≥','ge')],[op('≈','approx'),op('≠','ne')]]
T123C=[[digit('7'),digit('8'),digit('9'),op('÷','div')],[digit('4'),digit('5'),digit('6'),op('×','mul')],
 [digit('1'),digit('2'),digit('3'),op('−','minus')],[digit('0'),digit(','),op('=','eq'),op('+','plus')]]
FX=[[fn('sin'),fn('cos'),fn('tan'),fn('arcsin'),fn('arccos'),fn('arctan'),fn('sinh'),fn('cosh')],
 [fn('tanh'),fn('ln'),fn('log'),K('logb','log'+sub(SL()),'fn tpl','Logaritmo in base b'),K('expx',V('e')+sup(SL()),'fn tpl','Esponenziale'),K('ten','10'+sup(SL()),'fn tpl','Potenza di dieci'),fn('exp'),fn('sgn')],
 [K('abs2',delim('|',SL(),'|'),'fn tpl','Valore assoluto'),K('floor',delim('⌊',SL(),'⌋'),'fn tpl','Parte intera inferiore'),K('ceil',delim('⌈',SL(),'⌉'),'fn tpl','Parte intera superiore'),K('fact2','n!','fn'),fn('max'),fn('min'),fn('mod'),fn('gcd')],
 [op('(','lp'),op(')','rp'),op(',','cm'),vk('x'),vk('t'),vk('a'),op('^','car'),op('=','eq')]]
def rows8(s): return [[K(c,V(c) if c.isalpha() and ord(c)>0x370 and ord(c)<0x400 else c,'v') for c in r.split()] for r in s.split('|')]
GR=rows8('α β γ δ ε θ λ μ|ν ξ π ρ σ τ φ ω|Γ Δ Θ Λ Ξ Π Σ Φ|Ψ Ω ζ η κ χ ψ ϑ')
def ops8(s): return [[K(c,c,'op') for c in r.split()] for r in s.split('|')]
SETS=ops8('= ≠ ≈ ≡ < > ≤ ≥|∈ ∉ ⊂ ⊆ ∪ ∩ ∖ ∅|ℕ ℤ ℚ ℝ ℂ ∀ ∃ ¬|∧ ∨ ⇒ ⇔ → ← ↔ ↦')
dxx=V('d')+V('x')
CALC=[[K('ddx',frac(V('d'),dxx),'tpl','Derivata'),K('d2',frac(V('d')+sup('2'),V('dx')+sup('2')),'tpl','Derivata seconda'),K('pd',frac('∂','∂'+V('x')),'tpl','Derivata parziale'),K('nabla','∇','op'),
  K('int',f'<span class="m-int"><span class="sym">∫</span></span>'+SL()+V('dx'),'tpl','Integrale indefinito'),K('intab',integ(SL(),SL())+SL()+V('dx'),'tpl','Integrale definito'),K('oint','∮','op'),K('iint','∬','op')],
 [K('sum',big('Σ',SL(),SL())+SL(),'tpl','Sommatoria'),K('prod',big('Π',SL(),SL())+SL(),'tpl','Produttoria'),K('lim1',limit(V('x')+'→'+SL()),'tpl','Limite'),K('lim2',limit(V('x')+'→∞'),'tpl','Limite all’infinito'),
  K('lim3',limit(V('x')+'→'+SL()+sup('+')),'tpl','Limite destro'),K('lim4',limit(V('x')+'→'+SL()+sup('−')),'tpl','Limite sinistro'),K('fp',V('f')+'′('+V('x')+')','tpl','Derivata di f'),K('fpp',V('f')+'″('+V('x')+')','tpl','Derivata seconda di f')],
 [K('m22',mat(2,2),'tpl','Matrice 2×2'),K('m33',mat(3,3),'tpl','Matrice 3×3'),K('v2',vec(2),'tpl','Vettore a 2 componenti'),K('v3',vec(3),'tpl','Vettore a 3 componenti'),
  K('vv','<span class="m-vec">'+V('v')+'</span>','tpl','Vettore'),K('nv','‖<span class="m-vec">'+V('v')+'</span>‖','tpl','Norma'),op('·','dot'),op('×','cross')],
 [K('xn',V('x')+sub(SL()),'tpl','Pedice'),K('xp',V('x')+sup(SL()),'tpl','Apice'),K('xnm',V('x')+f'<span class="m-scripts"><span class="m-sup">{SL()}</span><span class="m-sub">{SL()}</span></span>','tpl','Apice e pedice'),K('part','∂','op'),K('dlt','Δ'+V('x'),'tpl'),K('dx',V('dx'),'v'),K('dt',V('dt'),'v'),K('inf2','∞','op')]]
def un(s,c='fn'): return K(s,s,c)
def pref(s,cap): return K('p'+s,s+f'<small>{cap}</small>','op pref','Prefisso '+cap)
UN=[[un('m'),un('s'),un('kg'),un('N'),un('J'),un('W'),un('Pa'),un('Hz')],
 [un('C'),un('V'),un('Ω'),un('A'),un('K'),un('mol'),un('cd'),un('rad')],
 [un('°'),un('°C'),pref('μ','micro'),pref('m','milli'),pref('c','centi'),pref('k','kilo'),pref('M','mega'),pref('G','giga')],
 [K('ms','m/s','fn'),K('ms2','m/s'+sup('2'),'fn'),K('m2','m'+sup('2'),'fn'),K('m3','m'+sup('3'),'fn'),K('nm','N·m','fn'),K('kgm3','kg/m'+sup('3'),'fn'),K('wm2','W/m'+sup('2'),'fn'),K('e10','×10'+sup(SL()),'fn tpl','Notazione scientifica')]]
def cmdk(name,*args,sig=''): return K(name,f'<span class="cn1">{name}</span>(<span class="ca">{", ".join(args)}</span>)','cmd',sig)
S=SL
CMD=[[cmdk('interseca_vicino',S(),S(),S(),sig='interseca_vicino(f, g, x0): l’intersezione dei grafici più vicina a x0'),cmdk('zero',S(),S(),sig='zero(f, x0): lo zero più vicino a x0'),cmdk('estremo',S(),S(),sig='estremo(f, x0): l’estremo più vicino a x0'),cmdk('punto_su',S(),S(),sig='punto_su(f, x): il punto (x, f(x))')],
 [cmdk('tangente',S(),S(),sig='tangente(f, x0) oppure tangente(f, P)'),cmdk('derivata',S(),sig='derivata(f): il grafico di f′'),cmdk('slider',S(),S(),S(),sig='slider(min, max, passo): un cursore'),cmdk('punto',S(),S(),sig='punto(x, y)')],
 [cmdk('retta',S(),S(),sig='retta(A, B): per due punti'),cmdk('cerchio',S(),S(),sig='cerchio(centro, raggio)'),cmdk('segmento',S(),S(),sig='segmento(A, B)'),cmdk('interseca',S(),S(),S(),sig='interseca(oggetto, oggetto, indice)')],
 [op('(','lp'),op(')','rp'),op(',','cm'),op('=','eq')]]


# Profilo «motore» del campo Disequazioni: disabilitato ciò che il parser NON accetta (handoff/grafici/SINTASSI.md, §«Non accettato dal parser»).
# < > ≤ ≥ restano attivi: li separa lo strumento Disequazioni prima di chiamare il parser (ineq.rs); `=` ≠ ≈ no.
_NOREL='Non accettato dal parser: una relazione non è un’espressione'
_NOLEX='Non accettato dal parser (nessun ramo nel lexer)'
_NOUNIT='Unità di più lettere: il parser la legge come prodotto (kg = k·g)'
DIS_MOTORE={'inf':'∞ non è accettato dal parser','eq':'«=» non è un’espressione: in questo campo scrivi una disequazione','ne':_NOREL,'approx':_NOREL,
 'ceil':'Non esiste «ceil»: si legge e·c·i·l·x (usa −floor(−x))','mod':'«mod» non è fra i nomi di funzione del parser','gcd':'«gcd» non è fra i nomi di funzione del parser',
 'nabla':_NOLEX,'oint':_NOLEX,'iint':_NOLEX,'part':_NOLEX,'inf2':'∞ non è accettato dal parser',
 'lim1':'Il parser non ha un nodo limite: scrivi lim(...) come testo nel campo libero','lim2':'Il parser non ha un nodo limite','lim3':'Il parser non ha un nodo limite','lim4':'Il parser non ha un nodo limite',
 'fp':'«′» non è accettato: usa Derivative(f(x), x)','fpp':'«″» non è accettato: usa Derivative(f(x), x, 2)','dx':'«dx» si legge d·x, non un differenziale','dt':'«dt» si legge d·t, non un differenziale',
 'vv':'La freccia sul vettore non è accettata: usa Vector(...)','nv':'La norma ‖v‖ non è accettata',
 'kg':_NOUNIT,'Pa':_NOUNIT,'Hz':_NOUNIT,'mol':_NOUNIT,'rad':_NOUNIT,'cd':_NOUNIT,'°':'«°» è rifiutato dal parser','°C':'«°C» è rifiutato dal parser','kgm3':_NOUNIT}
for _c in '≡ ∈ ∉ ⊂ ⊆ ∪ ∩ ∖ ∅ ∀ ∃ ¬ ∧ ∨ ⇒ ⇔ → ← ↔ ↦ ='.split(): DIS_MOTORE[_c]=_NOLEX if _c!='=' else '«=» non è un’espressione'
DIS_MOTORE['≠']=_NOREL;DIS_MOTORE['≈']=_NOREL

TABS=[('123','123'),('fx','f(x)'),('gr','αβγ'),('rel','∈ ⇒'),('calc','∫ Σ'),('un','unità'),('cmd','cmd')]
def pad(rows,cols,dis,cls=''):
    out=f'<div class="pad {cls}" style="--c:{cols}">'
    for r in rows:
        for kk in r:
            d=kk['id'] in dis
            title=(kk['t'] or '')
            if d: title=dis[kk['id']] if isinstance(dis,dict) else 'Non accettato dal parser del motore'
            out+=f'<button class="kkey {kk["c"]}{" dis" if d else ""}"{" aria-disabled=true" if d else ""}{f" title=&quot;{H.escape(title)}&quot;" if title else ""}><span class="kl">{kk["h"]}</span></button>'
    return out+'</div>'
def panel(tab,dis,on):
    if tab=='123': body=f'<div class="p123">{pad(T123A,4,dis,"a")}{pad(T123B,2,dis,"b")}{pad(T123C,4,dis,"c")}</div>'
    elif tab=='fx': body=pad(FX,8,dis)
    elif tab=='gr': body=pad(GR,8,dis)
    elif tab=='rel': body=pad(SETS,8,dis)
    elif tab=='calc': body=pad(CALC,8,dis,'calc')
    elif tab=='un': body=pad(UN,8,dis)
    else: body=pad(CMD,4,dis,'cmdp')
    return f'<div class="mkb-panel{" on" if on else ""}" data-p="{tab}" role="tabpanel">{body}</div>'
ACT=f'''<div class="mkb-act"><button class="kkey act2" title="Cursore a sinistra" aria-label="Sposta il cursore a sinistra">{ic('arrow-left')}</button><button class="kkey act2" title="Cursore a destra" aria-label="Sposta il cursore a destra">{ic('arrow-right')}</button>
<button class="kkey act2 w2" title="Passa al segnaposto successivo (Tab)">{ic('arrow-right-to-line')}<span>Avanti</span></button>
<button class="kkey act2 w2" title="Cancella">{ic('delete')}<span>Cancella</span></button>
<button class="kkey act2 w2 pri" title="Invio">{ic('corner-down-left')}<span>Invio</span></button></div>'''
def dock(active='123',profile='libero',tabs=None,dis=(),prev=None,all_panels=True,extra='',note=None):
    tabs=tabs or [t for t in TABS if t[0]!='cmd']
    prevh=''
    if prev=='ok': prevh=f'<div class="mkb-prev"><span class="tag">Motore</span><span class="math pv">{V("x")+sup("2")} − 4 &gt; 0</span><span class="sp"></span><span class="st ok">{ic("check","i sm")}Sintassi valida</span></div>'
    if prev=='err': prevh=f'<div class="mkb-prev bad"><span class="tag">Motore</span><span class="math pv">{V("x")}<span class="m-sup">{SLB("err")}</span><span style="color:var(--fg3)"> − 4 &gt; 0</span></span><span class="sp"></span><span class="st err">{ic("triangle-alert","i sm")}<span>Pos. 3: atteso esponente dopo «^»</span></span></div>'
    tb=''.join(f'<button role="tab" aria-selected="{"true" if a==active else "false"}" data-t="{a}">{l}</button>' for a,l in tabs)
    ids=[a for a,_ in tabs] if all_panels else [active]
    panels=''.join(panel(a,dis,a==active) for a in ids)
    return f'''<div class="mkbw"><div class="mkb {profile} {"has-prev" if prev else ""}" role="group" aria-label="Tastiera matematica">{prevh}
<div class="mkb-tabs"><div class="seg" role="tablist">{tb}</div><span class="sp"></span><button class="ibtn nxt" title="Scheda successiva" aria-label="Scheda successiva">{ic('chevron-right')}</button><button class="btn ghost closeb">Chiudi{ic('x','i sm')}</button></div>
<div class="mkb-grid"><div class="mkb-main">{panels}</div><span class="mkb-sepv"></span>{ACT}</div></div></div>'''

# ---------- guscio ----------
def shell(cur,crumb,inner,cls='ic',idx=''):
    r=rail.replace(' aria-current="page"','')
    r=r.replace(f'title="{cur}"',f'aria-current="page" title="{cur}"',1)
    return f'''<div class="page scr" id="s-{idx}"><div class="win {cls}">
 <div class="titlebar"><div class="tb-brand"><div class="owl">{ic('sparkles')}</div><b>Athena</b></div>
  <div class="tb-nav"><button class="ibtn" aria-label="Indietro (Alt+←)">{ic('arrow-left')}</button><button class="ibtn" aria-label="Avanti (Alt+→)">{ic('arrow-right')}</button></div>
  <div class="crumb">{crumb}</div>
  <div class="tb-right"><button class="srch" aria-label="Cerca">{ic('search')}<span>Cerca o chiedi ad Athena</span><kbd>Ctrl K</kbd></button>
   <button class="ibtn theme" aria-label="Tema scuro o chiaro">{ic('moon','i ti')}</button><div class="avatar" title="Marco Rossi">MR</div></div></div>
 <div class="body">{r}{inner}</div></div></div>'''
cr=lambda *p:ic('chevron-right','i sm').join([f'<a href="#">{x}</a>' for x in p[:-1]]+[f'<b>{p[-1]}</b>'])
kbtn=lambda on=True:f'<button class="ibtn kbt{" on" if on else ""}" aria-label="Tastiera matematica" aria-pressed="{"true" if on else "false"}" title="Tastiera matematica">{ic("keyboard")}</button>'

# ---------- #composer ----------
integrand=frac(V('x')+sup('2'),f'<span class="m-act">{V("x")}{sup("2")} + 1{CARET}</span>')
formula=f'<span class="math medit-f">{integ("0","1")}{integrand}<span class="dxs">{V("dx")}</span></span>'
composer_inner=f'''<main class="main nbm"><div class="nb">
 <section class="pane p-src col" aria-label="Fonti"><div class="mini"><button class="ibtn" aria-label="Apri Fonti">{ic('panel-left')}</button><hr><span class="tile sm t0 ck">{ic('file-text')}</span><span class="tile sm t1 ck">{ic('file-text')}</span><span class="tile sm t2 ck off">{ic('globe')}</span></div></section>
 <section class="pane p-chat" aria-label="Chat"><header class="ph"><h2>Analisi 1 · Integrali</h2><span class="ctx">Passo 5/8</span><span class="sp"></span><button class="ibtn" aria-label="Altro">{ic('ellipsis')}</button></header>
  <div class="doc"><div class="dw">
   <div class="ask"><p>Come trovo l’area sotto la curva <span class="math">{V('y')} = {V('x')}<sup>2</sup>/({V('x')}<sup>2</sup> + 1)</span> fra 0 e 1?</p></div>
   <article class="ans"><p class="lead">Un’area sotto una curva è un integrale definito: la somma di tante strisce sottili, da un estremo all’altro.</p>
    <div class="co ask-q"><div class="co-h">{ic('circle-help')}Domanda per te</div><p>Quali sono gli estremi e quale la funzione da integrare? Scrivi l’integrale nel campo qui sotto.</p></div></article>
  </div></div>
  <div class="foot">
   <div class="cmp"><button class="ibtn" aria-label="Opzioni della risposta">{ic('sliders')}</button>
    <div class="medit" role="textbox" aria-multiline="false" aria-label="Messaggio con formula"><span>Calcolo </span>{formula}</div>
    {kbtn(True)}<span class="nsrc">3 fonti</span><button class="btn pri send" aria-label="Invia">{ic('arrow-up')}</button></div>
   {dock('calc','libero')}
  </div></section>
 <section class="pane p-stu col" aria-label="Studio"><div class="mini"><button class="ibtn" aria-label="Apri Studio">{ic('panel-right')}</button><hr><span class="tile sm t3">{ic('notebook-pen')}</span><span class="tile sm t4">{ic('list-checks')}</span></div></section>
</div></main>'''

# ---------- #banco ----------
def banco_inner(err):
    if err:
        f1=f'''<div class="fld bad"><label>Disequazione {ic('info','i')}</label><div class="inp">{ic('function','i sm fg3')}<span class="tx">x^ − 4 &gt; 0{CARET.replace('m-caret','m-caret tx')}</span>{kbtn(True)}</div><div class="err">{ic('triangle-alert','i')}<span>Dopo «^» manca l’esponente. Scrivi per esempio <span class="code" style="color:var(--fg)">x^2 − 4 &gt; 0</span>.</span></div></div>'''
    else:
        f1=f'''<div class="fld"><label>Disequazione {ic('info','i')}</label><div class="inp foc">{ic('function','i sm fg3')}<span class="tx">x^2 − 4 &gt; 0{CARET}</span>{kbtn(True)}</div><div class="hint">Scrivi <code class="code">&gt;</code>, <code class="code">&lt;</code>, <code class="code">&gt;=</code> o <code class="code">&lt;=</code>; l’elevamento a potenza è <code class="code">^</code>.</div></div>'''
    prev='err' if err else 'ok'
    dis=DIS_MOTORE
    return f'''<main class="main"><div class="inner">
 <div class="wbar"><button class="ibtn sq" aria-label="Torna agli strumenti">{ic('arrow-left')}</button><div class="tile md t0">{ic('sigma')}</div><div class="ttl"><h1>Disequazioni</h1><span>Trova per quali valori una disuguaglianza è vera</span></div><span class="chip acc cat">Algebra</span>
  <div class="tools"><button class="ibtn sq" aria-label="Guida dello strumento" title="Guida">{ic('circle-help')}</button><button class="ibtn sq" aria-label="Impostazioni di calcolo" title="Impostazioni di calcolo">{ic('settings-2')}</button><button class="btn pri">{ic('play','i sm')}Esegui<span class="kbd">Ctrl ↵</span></button></div></div>
 <div class="card fields">{f1}
  <div class="fld"><label>Variabile {ic('info','i')}</label><div class="inp"><span class="tx">x</span></div><div class="hint">L’incognita rispetto a cui risolvere.</div></div>
  <div class="fld"><label>Intervallo del grafico {ic('info','i')}</label><div class="inp"><span class="tx">−5 ; 5</span><span class="un">x</span></div><div class="hint">Solo per il disegno: non cambia le soluzioni.</div></div>
  <div class="fld"><label>Vincolo aggiuntivo <span class="chip" style="height:20px;font-size:11px">facoltativo</span> {ic('info','i')}</label><div class="inp"><span class="tx ph">es. x &gt; 0</span></div><div class="hint">Una condizione in più da rispettare.</div></div></div>
 <div class="card res"><header><h3 class="t-title">Soluzione</h3><span class="sub">{"in attesa di una disequazione valida" if err else "calcolata dal motore · verificata numericamente"}</span></header>
  <p class="math" style="font-size:20px">{"—" if err else f"{V('x')} &lt; −2 &nbsp;∨&nbsp; {V('x')} &gt; 2"}</p></div>
 <div class="dockwrap">{dock('123','motore',dis=dis,prev=prev)}</div></div></main>'''

# ---------- #area ----------
def fcurve():
    pts=[];x=-2.42
    while x<=2.43:
        y=x**3-3*x
        if abs(y)<=5.8: pts.append((500+100*x,300-50*y))
        x+=0.02
    return 'M'+' L'.join(f'{a:.1f} {b:.1f}' for a,b in pts)
def tang():
    x0,x1=1.55,2.32; f=lambda x:2+9*(x-2)
    return f'M{500+100*x0:.1f} {300-50*f(x0):.1f} L{500+100*x1:.1f} {300-50*f(x1):.1f}'
grid=''.join(f'<line x1="{500+100*i}" y1="0" x2="{500+100*i}" y2="600"/>' for i in range(-5,6))+''.join(f'<line x1="0" y1="{300+50*j}" x2="1000" y2="{300+50*j}"/>' for j in range(-6,7))
xt=''.join(f'<text x="{500+100*i}" y="318" text-anchor="middle">{"−" if i<0 else ""}{abs(i)}</text>' for i in range(-4,5) if i)
yt=''.join(f'<text x="488" y="{300-50*j+4}" text-anchor="end">{"−" if j<0 else ""}{abs(j)}</text>' for j in range(-5,6) if j and j%1==0 and abs(j)<=5)
svg=f'''<svg class="gv" viewBox="0 0 1000 600" preserveAspectRatio="xMidYMid slice" role="img" aria-label="Grafico di f(x) = x³ − 3x con la tangente nel punto A, a = 2">
<g class="grid">{grid}</g><g class="axes"><line x1="0" y1="300" x2="1000" y2="300"/><line x1="500" y1="0" x2="500" y2="600"/></g><g class="tick">{xt}{yt}</g>
<path d="{fcurve()}" class="c0"/><path d="{tang()}" class="c1"/>
<g class="pt"><circle cx="400" cy="200" r="5" class="n"/><circle cx="600" cy="400" r="5" class="n"/><circle cx="327" cy="300" r="5" class="n"/><circle cx="500" cy="300" r="5" class="n"/><circle cx="673" cy="300" r="5" class="n"/>
<circle cx="700" cy="200" r="7" class="a"/></g>
<g class="lab"><text x="712" y="190" class="a">A = (2; 2)</text><text x="414" y="188">max (−1; 2)</text><text x="614" y="418">min (1; −2)</text><text x="262" y="520" text-anchor="end" class="s0">f(x) = x³ − 3x</text><text x="745" y="40" class="s1">t : y = 9x − 16</text></g></svg>'''
ROWS_EDIT=f'''<span class="m-var">B</span> = <span class="m-fn">estremo</span>(<span class="m-var">f</span>, <b class="m-slot on">{CARET}</b>)'''
def arow(n,sw,body,cls='',extra=''):
    return f'<div class="arow {cls}"><span class="ai">{n}</span><span class="asw" style="--c:{sw}"></span><div class="abody math">{body}</div>{extra}</div>'
alg=(arow(1,'var(--s0)',f'{V("f")}({V("x")}) = {V("x")}{sup("3")} − 3{V("x")}')+
     arow(2,'var(--fg3)',f'{V("a")} = 2','',f'<span class="slider"><i style="left:66%"></i></span>')+
     arow(3,'var(--s0)',f'{V("A")} = ({V("a")}, {V("f")}({V("a")}))')+
     arow(4,'var(--s1)',f'{V("t")} = <span class="m-fn">tangente</span>({V("f")}, {V("A")})')+
     arow(5,'var(--s2)',ROWS_EDIT,'active','<span class="hint-r">Campo 2/2</span>'))
def area_inner():
    tools=[('mouse-pointer','Sposta',True),('dot','Punti',False),('sigma','Analisi',False),('shapes','Costruisci',False),('ruler','Misura',False)]
    tb=''.join(f'<button class="tool{" on" if on else ""}">{ic(i)}<span class="tl">{l}</span>{ic("chevron-down","i sm cv") if l!="Sposta" else ""}</button>' for i,l,on in tools)
    return f'''<main class="main wsm"><div class="ws">
 <div class="ws-toolbar"><button class="tool algb">{ic('panel-left')}<span class="tl">Algebra</span></button><span class="vsep"></span>{tb}<span class="sp"></span><span class="vw"><button class="ibtn" aria-pressed="true" aria-label="Griglia" title="Griglia">{ic('grid-3x3')}</button><button class="ibtn" aria-pressed="true" aria-label="Assi" title="Assi">{ic('move')}</button><button class="ibtn mono11" aria-pressed="true" aria-label="Scala uguale" title="Scala uguale">1:1</button><button class="ibtn" aria-label="Adatta la vista" title="Adatta la vista">{ic('maximize-2')}</button></span><span class="vsep vw"></span><button class="ibtn" aria-label="Annulla">{ic('undo')}</button><button class="ibtn" aria-label="Ripeti">{ic('redo')}</button><button class="btn sm exp">{ic('download','i sm')}Esporta</button><button class="ibtn ov" aria-label="Altro: griglia, assi, scala, adatta, esporta">{ic('ellipsis')}</button><button class="btn pri sm">Salva</button></div>
 <div class="ws-body"><aside class="alg-pane"><header><b>Algebra</b><span class="chip">5 oggetti</span><span class="sp"></span><button class="ibtn sq28" aria-label="Aggiungi un oggetto" title="Aggiungi un oggetto (Invio)">{ic('plus')}</button></header><div class="alg-list">{alg}<button class="alg-add">{ic('plus','i sm')}Aggiungi un oggetto</button></div></aside>
  <div class="cv"><button class="algpill">{ic('panel-left','i sm')}Algebra · 5</button>{svg}
   <div class="ws-active"><span class="eyebrow">Riga 5</span><span class="math">{ROWS_EDIT}</span></div></div></div>
 <div class="ws-dock">{dock('cmd','libero',tabs=TABS,prev=None)}</div>
 <div class="ws-status"><span>Radianti</span><span class="d">·</span><span>Griglia 1:1</span><span class="d">·</span><span class="tnum">x = 1,40 &nbsp; y = −1,64</span><span class="sp"></span><span class="ok">{ic('check-circle','i sm')}Motore pronto</span></div></div></main>'''

# ---------- #schede ----------
def schede_inner():
    out='<div class="page rev scr" id="s-schede"><div class="rev-in"><header class="rev-h"><h1 class="t-heading">Tastiera matematica · tutte le schede</h1><p>Dock inferiore, profilo libero salvo dove indicato. Ogni scheda ha il suo pad e lo stesso pad azioni a destra.</p></header>'
    # stati
    demo=[('Riposo · struttura',f'<button class="kkey v">{V("x")}</button>'),('Riposo · operatore','<button class="kkey op">+</button>'),
      ('Hover','<button class="kkey hov v">'+V('y')+'</button>'),('Premuto','<button class="kkey is-act v">'+V('z')+'</button>'),
      ('Disabilitato · motore','<button class="kkey dis op" aria-disabled="true">∀</button>'),
      ('Template',f'<button class="kkey tpl">{frac(SL(),SL())}</button>'),
      ('Primario · Invio',f'<span class="mkb-act" style="width:96px;display:block"><button class="kkey act2 w2 pri" style="width:100%;height:40px">{ic("corner-down-left")}<span>Invio</span></button></span>'),
      ('Scheda attiva','<div class="seg mkbw-seg"><button role="tab" aria-selected="false">123</button><button role="tab" aria-selected="true">f(x)</button></div>')]
    out+='<section class="figk"><div class="cap"><span class="eyebrow">Stati dei tasti</span><span class="sub">riposo, hover, premuto, disabilitato (profilo «motore»), scheda attiva</span></div><div class="mkb states">'+''.join(f'<div class="st1"><div class="kw">{h}</div><span>{l}</span></div>' for l,h in demo)+'</div></section>'
    caps={'123':'Cifre, operatori, frazione, potenza, radici, parentesi, π, e, ∞, |x|','fx':'Funzioni: trigonometriche, inverse, iperboliche, logaritmi, esponenziali, valore assoluto, parti intere, n!','gr':'Lettere greche minuscole e maiuscole','rel':'Relazioni, insiemi, logica, frecce','calc':'Calcolo: derivate, integrali, sommatorie, limiti, matrici, vettori, pedici e apici','un':'Unità del SI, prefissi e unità composte','cmd':'Comandi della DSL dell’area grafici (solo lì)'}
    for a,l in TABS:
        out+=f'<section class="figk"><div class="cap"><span class="eyebrow nocase">Scheda {l}</span><span class="sub">{caps[a]}</span></div>{dock(a,"libero",tabs=TABS,all_panels=False)}</section>'
    dis=DIS_MOTORE
    out+=f'<section class="figk"><div class="cap"><span class="eyebrow">Scheda ∈ ⇒ · profilo «motore»</span><span class="sub">i tasti che il parser non accetta (SINTASSI.md) sono disabilitati, con il motivo nel tooltip; restano attivi &lt; &gt; ≤ ≥ e ℕ ℤ ℚ ℝ ℂ</span></div>{dock("rel","motore",tabs=TABS[:6],dis=dis,prev="ok",all_panels=False)}</section>'
    out+='</div></div>'
    return out

# ---------- CSS proprio ----------
MY=r'''
/* ===== tastiera matematica (T-03) ===== */
.m-var{font-family:"STIX Two Math","Cambria Math","Latin Modern Math",Georgia,"Times New Roman",serif;font-style:italic;font-size:1.12em;letter-spacing:.01em}
.m-fn{font-style:normal;font-weight:500;font-size:.98em;margin-right:2px;font-family:var(--font)}
.math{font-family:"STIX Two Math","Cambria Math","Latin Modern Math",Georgia,"Times New Roman",serif}
.m-sup{font-size:.74em;line-height:1;vertical-align:.52em;margin-left:1px;font-style:normal}
.m-sub{font-size:.72em;line-height:1;vertical-align:-.24em;margin-left:1px;font-style:normal}
.m-frac{display:inline-flex;flex-direction:column;align-items:center;vertical-align:middle;margin:0 3px;font-style:normal}
.m-frac>span{font-size:.86em;line-height:1.15;padding:0 4px;display:inline-flex;align-items:center;gap:1px;white-space:nowrap}
.m-frac>span:first-child{border-bottom:1.25px solid currentColor;padding-bottom:2px;margin-bottom:1px;align-self:stretch;justify-content:center}
.m-frac>span:last-child{padding-top:1px;justify-content:center}
.m-sqrt{display:inline-flex;align-items:stretch;vertical-align:middle;margin:0 2px;position:relative}
.m-sqrt .rad{width:9px;flex:none;fill:none;stroke:currentColor;stroke-width:1.3;stroke-linecap:round;stroke-linejoin:round;min-height:1.1em}
.m-sqrt .rb{border-top:1.25px solid currentColor;padding:1px 3px 0 2px;display:inline-flex;align-items:center}
.m-sqrt .m-idx{position:absolute;left:-4px;top:-5px;font-size:.6em}
.m-delim{font-size:1.15em;font-weight:300;color:var(--fg2);display:inline-flex;align-items:center;margin:0 1px}
.m-int{display:inline-flex;align-items:center;vertical-align:middle}
.m-int .sym{font-size:2.1em;font-weight:300;line-height:1;transform:scaleY(1.12);display:inline-block}
.m-int .lim{display:flex;flex-direction:column;justify-content:space-between;align-self:stretch;font-size:.7em;margin-left:-.12em;padding:.15em 0;line-height:1}.m-int .lim>span:first-child{margin-left:.38em}
.m-big{display:inline-flex;flex-direction:column;align-items:center;vertical-align:middle;line-height:1;margin:0 2px}
.m-big>span:not(.sym){font-size:.62em;display:inline-flex}
.m-big .sym{font-size:1.45em;font-weight:300}
.m-lim{display:inline-flex;flex-direction:column;align-items:center;vertical-align:middle;line-height:1.05;margin:0 2px;font-style:normal}
.m-lim .u{font-size:.66em;display:inline-flex;align-items:center;gap:1px}
.m-mat{display:inline-flex;align-items:stretch;vertical-align:middle;margin:0 2px}
.m-mat .mg{display:grid;grid-template-columns:repeat(var(--mc),auto);gap:3px 4px;padding:2px 3px}
.m-mat .mb{width:5px;border:1.4px solid currentColor;border-right:0;border-radius:2px 0 0 2px}.m-mat .mb.r{border:1.4px solid currentColor;border-left:0;border-radius:0 2px 2px 0}
.m-vec{position:relative;display:inline-block}.m-vec::before{content:"→";position:absolute;left:50%;top:-.62em;transform:translateX(-50%) scale(.8);font-size:.8em;font-style:normal}
.m-slot{display:inline-block;width:14px;height:17px;border-radius:4px;border:1.5px dashed var(--fg3);background:color-mix(in srgb,var(--raised) 80%,transparent);vertical-align:middle;position:relative}
.m-slot.s{width:7px;height:10px;border-radius:2px;border-width:1.2px;border-color:var(--accent);background:transparent;margin:0 1px;vertical-align:-1px}
.m-slot.on{border-color:var(--accent);border-style:solid;background:var(--accent-soft)}
.m-slot.err{display:inline-block;gap:0;border-color:var(--err);border-style:solid;background:color-mix(in srgb,var(--err) 14%,transparent)}
.m-caret{display:inline-block;width:2px;height:1.15em;background:var(--accent);border-radius:1px;box-shadow:0 0 6px var(--accent);vertical-align:-.2em;margin-left:1px;text-decoration:none;animation:none}
.m-act{background:color-mix(in srgb,var(--accent) 12%,transparent);border-radius:4px;padding:0 3px}
.kbt{width:28px;height:28px;border-radius:7px;flex:none}.kbt.on{color:var(--accent);background:var(--accent-soft)}

/* barra del banco (copia di .bar di banco.html; qui .wbar perché .bar è già la barra di avanzamento) */
.wbar{display:flex;align-items:center;gap:12px;min-height:56px;padding:8px 10px 8px 12px;background:var(--card-bg);border:1px solid var(--line);border-radius:var(--r-xl);box-shadow:inset 0 1px 0 var(--hl),var(--sh-card)}
.wbar .ibtn.sq{width:34px;height:34px;border-radius:var(--r-sm)}
.wbar .ttl{display:flex;flex-direction:column;gap:2px;min-width:0}.wbar .ttl h1{font:var(--title);letter-spacing:var(--title-ls);white-space:nowrap}
.wbar .ttl span{font:var(--small);color:var(--fg3);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.wbar .cat{margin-left:4px}.wbar .tools{margin-left:auto;display:flex;align-items:center;gap:6px}
.wbar .kbd{font:500 11px/1 var(--mono);opacity:.75;border:1px solid color-mix(in srgb,var(--onacc) 35%,transparent);border-radius:6px;padding:3px 5px;margin-left:2px}
@media (max-width:860px){.wbar .ttl span,.wbar .cat,.wbar .kbd{display:none}}
/* dock */
.mkbw{container-type:inline-size;container-name:mkb;width:100%;--kh:40px;--kg:6px}
.mkb{max-width:960px;margin:0 auto;background:var(--float);border:1px solid var(--line2);border-radius:var(--r-xl);box-shadow:inset 0 1px 0 var(--hl),var(--sh-float);padding:10px 12px 12px;display:flex;flex-direction:column}
.mkb-prev{display:flex;align-items:center;gap:12px;height:36px;margin-bottom:8px;padding:0 12px;background:var(--bg);border:1px solid var(--line);border-radius:var(--r-xs);flex:none}
.mkb-prev .tag{font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3);flex:none}
.mkb-prev .pv{font-size:16px;color:var(--fg);white-space:nowrap;overflow:hidden}
.mkb-prev .sp{flex:1}
.mkb-prev .st{display:inline-flex;align-items:center;gap:6px;font:500 11.5px/1 var(--font);white-space:nowrap}.mkb-prev .st.ok{color:var(--ok)}.mkb-prev .st.err{font-size:12px;color:var(--err)}
.mkb-prev .st .i{width:14px;height:14px}
.mkb-prev.bad{border-color:color-mix(in srgb,var(--err) 50%,transparent)}
.mkb-tabs{display:flex;align-items:center;gap:8px;height:34px;margin-bottom:8px;flex:none}
.mkb-tabs .seg{overflow-x:auto;scrollbar-width:none;min-width:0;max-width:100%}.mkb-tabs .seg::-webkit-scrollbar{display:none}
.mkb-tabs .seg button,.mkbw-seg button{padding:5px 14px;border-radius:999px;color:var(--fg2);font:500 12.5px/1.2 var(--font);white-space:nowrap;flex:none}
.mkb-tabs .seg button:hover{color:var(--fg)}
.mkb-tabs .seg button[aria-selected=true],.mkbw-seg button[aria-selected=true]{background:var(--surface);color:var(--accent);box-shadow:inset 0 1px 0 var(--hl),0 0 0 1px var(--line2)}
.mkb-tabs .sp{flex:1}
.mkb-tabs .nxt{width:30px;height:30px;border-radius:999px;flex:none}
@container mkb (min-width:721px){.mkb-tabs .nxt{display:none}}
.mkb-tabs .closeb{height:30px;padding:0 10px;border-radius:999px;color:var(--fg2);font-size:13px;gap:6px;flex:none}
.mkb-grid{display:flex;align-items:stretch;gap:0}
.mkb-main{flex:1;min-width:0}
.mkb-sepv{width:1px;background:var(--line);margin:0 6px;flex:none}
.mkb-panel{display:none}.mkb-panel.on{display:block}
.pad{display:grid;grid-template-columns:repeat(var(--c),minmax(0,1fr));grid-auto-rows:var(--kh);gap:var(--kg)}
.p123{display:flex;gap:10px}.p123 .pad.a,.p123 .pad.c{flex:4}.p123 .pad.b{flex:2}
.kkey{display:flex;align-items:center;justify-content:center;gap:5px;min-width:0;height:100%;padding:0 2px;border-radius:var(--r-xs);background:var(--raised);border:1px solid var(--line2);color:var(--fg);
  font:500 15.5px/1 var(--font);font-variant-numeric:tabular-nums;white-space:nowrap;box-shadow:inset 0 1px 0 var(--hl),0 1px 2px #00000033;transition:background var(--d-fast),border-color var(--d-fast)}
.kkey.op{background:var(--surface);border-color:var(--line);color:var(--fg2);box-shadow:inset 0 1px 0 var(--hl)}
.kkey.fn{background:var(--surface);border-color:var(--line);color:var(--fg);font-size:13.5px;box-shadow:inset 0 1px 0 var(--hl)}
.kkey.v{font-size:16.5px}
.kl{display:inline-flex;align-items:center;justify-content:center;min-width:0}.kkey.tpl{font-size:14px;line-height:1}
.kkey.tpl .m-frac{margin:0}
.kkey.cmd{background:var(--surface);border-color:var(--line);font:500 12.5px/1 var(--mono);color:var(--fg);box-shadow:inset 0 1px 0 var(--hl);justify-content:flex-start;padding:0 10px;letter-spacing:-.01em}
.kkey.cmd .cn1{color:var(--accent)}.kkey.cmd .ca{color:var(--fg2)}
.kkey.pref .kl{flex-direction:column;gap:2px;font-size:15px}.kkey.pref small{font:500 8.5px/1 var(--font);color:var(--fg3);letter-spacing:.02em}
.kkey:hover,.kkey.hov{background:var(--hover);border-color:var(--line2);color:var(--fg);box-shadow:inset 0 1px 0 var(--hl)}
.kkey:active,.kkey.is-act{background:var(--press);border-color:var(--accent);color:var(--fg);box-shadow:inset 0 2px 4px #00000066}
.kkey.dis,.kkey[aria-disabled=true]{background:color-mix(in srgb,var(--raised) 60%,transparent);border:1px solid var(--line);color:var(--fg3);opacity:.4;box-shadow:none;cursor:not-allowed}
.mkb-act{width:118px;flex:none;display:grid;grid-template-columns:1fr 1fr;grid-template-rows:repeat(4,var(--kh));gap:var(--kg)}
.kkey.act2{background:var(--surface);border-color:var(--line);color:var(--fg2);font:500 12.5px/1 var(--font)}
.kkey.act2 .i{width:16px;height:16px}.kkey.act2.w2{grid-column:span 2}
.kkey.act2:hover{background:var(--hover);color:var(--fg)}
.kkey.act2.pri{background:var(--accent);color:var(--onacc);border-color:transparent;box-shadow:inset 0 1px 0 rgba(255,255,255,.28),var(--sh-glow);font-weight:600}
.kkey.act2.pri:hover{background:color-mix(in srgb,var(--accent) 90%,#fff)}
.cmdp{--c:4!important}
/* reduced (container < 640) */
@container mkb (max-width:720px){
 .mkbw{--kh:44px;--kg:5px}
 .mkb{padding:8px 8px 10px}.mkb-sepv{margin:0 5px}.mkb-act{width:98px}
 .kkey{font-size:15px}.kkey.act2 span{display:none}.kkey.act2.w2 span{display:inline;font-size:11.5px}
 .p123{gap:6px}.p123 .pad.b{--c:2}.kkey{padding:0}
 .pad.cmdp{--c:2!important;grid-template-rows:none;grid-auto-rows:var(--kh)}
 .mkb-panel[data-p=cmd] .cmdp{max-height:calc(4*var(--kh) + 3*var(--kg));overflow-y:auto;scrollbar-width:thin}
 .kkey.cmd{font-size:11.5px;padding:0 6px}.kkey.fn{font-size:12.5px}
 .mkb-tabs .closeb{padding:0 8px}
}
.m-scripts{display:inline-flex;flex-direction:column;vertical-align:middle;line-height:.9;margin-left:1px}.m-scripts .m-sup,.m-scripts .m-sub{vertical-align:baseline;margin:0;font-size:.74em}
.m-mat.ico .mg{gap:3px}.m-mat .md{width:4px;height:4px;border-radius:1px;background:var(--fg2)}
.kkey .m-scripts .m-slot.s{vertical-align:baseline}
.m-sup .m-slot{width:10px;height:12px;vertical-align:baseline;border-radius:3px}
/* composer: editor strutturato */
.medit{flex:1;min-width:0;font:var(--body);color:var(--fg);display:flex;align-items:center;gap:4px;white-space:nowrap;overflow:hidden;padding:6px 0}
.cmp:has(.medit-f){min-height:68px}
.foot .cmp,.foot .mkb{max-width:720px;margin-left:auto;margin-right:auto;width:100%}
.medit-f{font-size:1.35em;display:inline-flex;align-items:center;gap:4px;padding:2px 6px;border-radius:8px;background:color-mix(in srgb,var(--surface) 70%,transparent);box-shadow:inset 0 0 0 1px var(--line)}
.medit-f .dxs{margin-left:2px}
.cmp{--kbt:1}
.m-int .lim{padding:.2em 0;gap:.35em}
.foot .mkbw{margin-top:0}
/* banco */
.main:has(.dockwrap){padding-bottom:0}
.dockwrap{margin-top:auto;position:sticky;bottom:0;z-index:25;padding:4px 0 12px;background:linear-gradient(180deg,transparent,var(--bg) 14px)}
.fld .inp{position:relative}.fld .inp .tx{flex:1;min-width:0;font:500 14px/1 var(--mono);color:var(--fg);white-space:nowrap}
.fld .inp .tx.ph{color:var(--fg3)}
.fld .inp.foc{border-color:var(--accent);box-shadow:0 0 0 3px var(--accent-soft)}
.fld .inp .m-caret{height:15px;vertical-align:-3px}
.fld .inp .kbt{margin-right:-6px}
.fld .inp .un{font:500 12px/1 var(--mono);color:var(--fg3)}
.fld .hint{font:var(--small);color:var(--fg2)}
.code{font:500 12.5px/1.4 var(--mono);color:var(--fg);background:var(--raised);padding:2px 6px;border-radius:6px}
.fld.bad .inp{border-color:var(--err);box-shadow:0 0 0 3px color-mix(in srgb,var(--err) 18%,transparent)}
.err{display:flex;gap:6px;align-items:flex-start;font:var(--small);color:var(--err)}.err .i{width:14px;height:14px;margin-top:2px;flex:none}
.fields{display:grid;grid-template-columns:repeat(12,minmax(0,1fr));gap:16px}
.fields .fld{grid-column:span 6}
@container main (max-width:639px){.fields .fld{grid-column:span 12}.fields{gap:10px 12px}.fields .fld:nth-child(2){grid-column:span 5}.fields .fld:nth-child(3){grid-column:span 7}.fields .fld:nth-child(n+2) .hint{display:none}}
.card.res .sub{color:var(--fg3);font:var(--small)}
.main .inner{min-height:100%}
.inp{display:flex;align-items:center;height:calc(var(--ctl-h) + 2px);padding:0 12px;border-radius:var(--r-sm);background:var(--raised);border:1px solid var(--line2);gap:8px}
.fld label{display:flex;align-items:center;gap:6px;font:500 13px/1.2 var(--font);color:var(--fg2)}
.fld label .i{width:15px;height:15px;color:var(--fg3)}
.fld{display:flex;flex-direction:column;gap:6px}
.tag{display:flex;gap:6px}
/* area grafici */
.main.wsm{padding:0;overflow:hidden;display:flex}
.ws{flex:1;min-width:0;display:flex;flex-direction:column}
.ws-toolbar{display:flex;align-items:center;gap:6px;height:48px;padding:0 12px;border-bottom:1px solid var(--line);flex:none}
.ws-toolbar .sp{flex:1}.vsep{width:1px;height:22px;background:var(--line);margin:0 6px}
.tool{display:inline-flex;align-items:center;gap:7px;height:34px;padding:0 10px;border-radius:var(--r-sm);color:var(--fg2);font:500 13px/1 var(--font);white-space:nowrap}
.tool:hover{background:var(--hover);color:var(--fg)}.tool.on{background:var(--accent-soft);color:var(--fg);box-shadow:inset 0 0 0 1px color-mix(in srgb,var(--accent) 28%,transparent)}.tool.on .i{color:var(--accent)}
.tool .cv{width:13px;height:13px}
.ws-toolbar .btn.sm{margin-left:6px}.ws-toolbar .ov{display:none}.ws-toolbar .vw{display:flex;gap:2px}.ws-toolbar .btn.exp{color:var(--fg2);font-weight:500;gap:6px}
.ibtn.mono11{font:600 11px/1 var(--mono);color:var(--fg2)}.ws-toolbar .ibtn[aria-pressed=true]{color:var(--fg)}
.ws-body{flex:1;min-height:0;display:flex}
.alg-pane{width:320px;flex:none;border-right:1px solid var(--line);display:flex;flex-direction:column;min-height:0;background:var(--surface)}
.alg-pane header{display:flex;align-items:center;justify-content:space-between;height:44px;padding:0 14px;border-bottom:1px solid var(--line);font:600 13.5px/1 var(--font)}
.alg-list{overflow:auto;flex:1}
.arow{display:flex;align-items:center;gap:10px;min-height:48px;padding:6px 12px;border-bottom:1px solid var(--line);position:relative}
.arow .ai{width:16px;font:500 11px/1 var(--mono);color:var(--fg3);text-align:right;flex:none}
.arow .asw{width:12px;height:12px;border-radius:50%;background:var(--c);flex:none;box-shadow:0 0 0 3px color-mix(in srgb,var(--c) 22%,transparent)}
.arow .abody{flex:1;min-width:0;font-size:16px;white-space:nowrap;overflow:hidden}
.arow .slider{position:absolute;left:78px;right:16px;bottom:7px;height:3px;border-radius:2px;background:var(--line2)}.arow .slider i{position:absolute;top:-4px;width:11px;height:11px;border-radius:50%;background:var(--fg3);margin-left:-5px}
.arow.active{background:var(--accent-soft);box-shadow:inset 2px 0 0 var(--accent)}
.arow .hint-r{color:var(--fg3);font:500 11px/1 var(--mono);flex:none}
.alg-pane header .sp{flex:1}.alg-pane header .chip{margin-left:8px}.ibtn.sq28{width:28px;height:28px;border-radius:var(--r-xs)}
.alg-add{display:flex;align-items:center;justify-content:center;gap:6px;height:38px;margin:8px;width:calc(100% - 16px);border:1px dashed var(--line2);border-radius:var(--r-md);color:var(--fg2);font:var(--small)}
.alg-add:hover{background:var(--hover);color:var(--fg)}
.cv{flex:1;min-width:0;position:relative;background:var(--bg);overflow:hidden}
.cv .gv{position:absolute;inset:0;width:100%;height:100%}
.gv .grid line{stroke:var(--line);stroke-width:1}
.gv .axes line{stroke:var(--fg3);stroke-width:1.4}
.gv .tick text{fill:var(--fg2);font:500 13px var(--mono)}
.gv .c0{fill:none;stroke:var(--s0);stroke-width:3;stroke-linecap:round}.gv .c1{fill:none;stroke:var(--s1);stroke-width:2.5;stroke-linecap:round}
.gv .pt .n{fill:var(--bg);stroke:var(--s0);stroke-width:2.5}.gv .pt .a{fill:var(--s0);stroke:var(--bg);stroke-width:3}
.gv .lab text{fill:var(--fg2);font:500 14px var(--font)}.gv .lab .a{fill:var(--fg);font-weight:600}.gv .lab .s0{fill:var(--s0);font:italic 600 16px "STIX Two Math",Georgia,serif}.gv .lab .s1{fill:var(--s1);font:italic 600 16px "STIX Two Math",Georgia,serif}
.algpill{display:none;position:absolute;left:10px;top:10px;z-index:3;align-items:center;gap:6px;height:30px;padding:0 12px;border-radius:999px;background:var(--float);border:1px solid var(--line2);box-shadow:var(--sh-card);font:500 12.5px/1 var(--font);color:var(--fg2)}
.ws-active{display:none;position:absolute;left:10px;right:10px;bottom:10px;z-index:3;align-items:center;gap:10px;height:44px;padding:0 14px;border-radius:var(--r-md);background:var(--float);border:1px solid color-mix(in srgb,var(--accent) 50%,transparent);box-shadow:var(--sh-card);font-size:16px}
.ws-active .eyebrow{font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--fg3)}
.ws-dock{flex:none;padding:10px 16px 8px;border-top:1px solid var(--line);background:var(--surface)}
.ws-status{display:flex;align-items:center;gap:8px;height:28px;padding:0 14px;border-top:1px solid var(--line);font:500 12px/1 var(--font);color:var(--fg2);flex:none}
.ws-status .sp{flex:1}.ws-status .d{color:var(--fg3)}.ws-status .ok{display:inline-flex;align-items:center;gap:5px;color:var(--ok)}.ws-status .i{width:14px;height:14px}
@media (max-width:860px){
 .alg-pane{display:none}.algpill{display:inline-flex}.ws-active{display:flex}
 .tool .tl,.tool .cv{display:none}.tool{padding:0 9px}.tool.on .tl,.tool.on .cv{display:inline}.tool.algb{display:none}
 .ws-toolbar .ibtn,.ws-toolbar .vw,.ws-toolbar .vsep.vw,.ws-toolbar .btn.exp{display:none}.ws-toolbar .ov{display:grid}.ws-toolbar{gap:2px;overflow:hidden}
 .ws-status span:nth-child(n+3):not(.sp):not(.ok){display:none}
}
/* pagina schede */
.rev{max-width:1100px}.rev-in{display:flex;flex-direction:column;gap:22px;padding:8px 0 40px}
.rev-h p{color:var(--fg2);margin-top:6px;font:var(--lead);max-width:70ch}
.figk .cap{display:flex;align-items:baseline;gap:14px;margin:0 6px 8px;flex-wrap:wrap}.figk .cap .eyebrow{font:var(--eyebrow);letter-spacing:var(--eyebrow-ls);text-transform:uppercase;color:var(--accent)}.figk .cap .sub{color:var(--fg2);font:var(--small)}
.mkb.states{flex-direction:row;flex-wrap:wrap;gap:20px 14px;padding:18px 16px 16px;justify-content:space-between}
.st1{display:flex;flex-direction:column;align-items:center;gap:8px;min-width:80px}.st1 .kw{display:flex;align-items:center;justify-content:center;height:44px;min-width:64px}
.st1 .kw .kkey{width:64px;height:40px}.st1>span{font:var(--small);font-size:12px;color:var(--fg2);text-align:center}
.page.rev{padding-top:24px}.figk .cap .eyebrow.nocase{text-transform:none;font-size:13px;letter-spacing:0}
.scr{display:none}.scr.on{display:block}
@media (max-width:900px){.page{padding:8px}}
'''
# scheda stati: pannelli di una riga non servono la classe flex del dock
body=''.join([
 shell('Studio',cr('Materie','Analisi 1','Studio'),composer_inner,'ic','composer'),
 shell('Strumenti',cr('Strumenti','Algebra','Disequazioni'),banco_inner(False),'','banco'),
 shell('Strumenti',cr('Strumenti','Algebra','Disequazioni'),banco_inner(True),'','errore'),
 shell('Studio',cr('Materie','Analisi 1','Grafico di f(x)'),area_inner(),'ic','area'),
 schede_inner()])
JS='''
(()=>{const $=(s,r=document)=>r.querySelector(s),$$=(s,r=document)=>[...r.querySelectorAll(s)],root=document.documentElement;
const toks=location.hash.slice(1).split(','),ids=['composer','banco','errore','area','schede'];
const sc=ids.find(i=>toks.includes(i))||'composer';$$('.scr').forEach(s=>s.classList.toggle('on',s.id==='s-'+sc));
function setTheme(t){root.dataset.theme=t;$$('.ti use').forEach(u=>u.setAttribute('href',t==='light'?'#i-sun':'#i-moon'))}
$$('.theme').forEach(b=>b.onclick=()=>setTheme(root.dataset.theme==='light'?'dark':'light'));
if(toks.includes('chiaro'))setTheme('light');if(toks.includes('fermo'))root.classList.add('still');
$$('.mkb').forEach(k=>{const tabs=$$('[role=tab]',k),pan=$$('.mkb-panel',k);
 const go=t=>{tabs.forEach(b=>b.setAttribute('aria-selected',b.dataset.t===t));pan.forEach(p=>p.classList.toggle('on',p.dataset.p===t))};
 tabs.forEach(b=>b.onclick=()=>pan.length>1&&go(b.dataset.t));
 const n=$('.nxt',k);if(n)n.onclick=()=>{if(pan.length<2)return;const i=tabs.findIndex(b=>b.getAttribute('aria-selected')==='true');go(tabs[(i+1)%tabs.length].dataset.t)}});
})();'''
head=L[0:7]
head[3]=head[3].replace('Athena v2 · Studio v3','Athena · Tastiera matematica (T-03)') if False else head[3]
head=[l.replace('<title>Athena v2 · Studio v3</title>','<title>Athena grafici · Tastiera matematica (T-03)</title>') for l in head]
doc='\n'.join(head)+'\n'+css+'\n'+MY+'\n</style></head>\n<body>\n'+sprite+'\n'+body+'\n<script>'+JS+'</script>\n</body></html>\n'
open(OUT,'w',encoding='utf8').write(doc)
print(len(doc))
