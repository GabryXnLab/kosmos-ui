import re,sys
import os;HERE=os.path.dirname(os.path.abspath(__file__));sys.path.insert(0,HERE)
from geom import fm,f2
import scene3d,sim
SRC=HERE+'/../../../athena-v2/studio-v3.html'
L=open(SRC,encoding='utf8').read().split('\n')
css=L[7:18]+L[20:161]        # token + base + guscio (righe 8-18, 21-161)
defs='\n'.join(L[375:431])   # sprite icone
extra='''
<symbol id="i-mouse-pointer-2" viewBox="0 0 24 24"><path d="M4.037 4.688a.495.495 0 0 1 .651-.651l16 6.5a.5.5 0 0 1-.063.947l-6.124 1.58a2 2 0 0 0-1.438 1.435l-1.579 6.126a.5.5 0 0 1-.947.063z"/></symbol>
<symbol id="i-undo-2" viewBox="0 0 24 24"><path d="M9 14 4 9l5-5"/><path d="M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5a5.5 5.5 0 0 1-5.5 5.5H11"/></symbol>
<symbol id="i-redo-2" viewBox="0 0 24 24"><path d="m15 14 5-5-5-5"/><path d="M20 9H9.5A5.5 5.5 0 0 0 4 14.5A5.5 5.5 0 0 0 9.5 20H13"/></symbol>
<symbol id="i-rotate-3d" viewBox="0 0 24 24"><path d="M16.466 7.5C15.643 4.237 13.952 2 12 2 9.239 2 7 6.477 7 12s2.239 10 5 10c.342 0 .677-.069 1-.2"/><path d="m15.194 13.707 3.814 1.86-1.86 3.814"/><path d="M19 15.57c-1.804.885-4.274 1.43-7 1.43-5.523 0-10-2.239-10-5s4.477-5 10-5c4.838 0 8.873 1.718 9.8 4"/></symbol>
<symbol id="i-circle-dot" viewBox="0 0 24 24"><circle cx="12" cy="12" r="10"/><circle cx="12" cy="12" r="1"/></symbol>
<symbol id="i-spline" viewBox="0 0 24 24"><circle cx="19" cy="5" r="2"/><circle cx="5" cy="19" r="2"/><path d="M5 17A12 12 0 0 1 17 5"/></symbol>
<symbol id="i-play" viewBox="0 0 24 24"><polygon points="6 3 20 12 6 21 6 3"/></symbol>
<symbol id="i-pause" viewBox="0 0 24 24"><rect x="14" y="4" width="4" height="16" rx="1"/><rect x="6" y="4" width="4" height="16" rx="1"/></symbol>
<symbol id="i-skip-back" viewBox="0 0 24 24"><polygon points="19 20 9 12 19 4 19 20"/><line x1="5" x2="5" y1="19" y2="5"/></symbol>
<symbol id="i-rotate-ccw" viewBox="0 0 24 24"><path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/></symbol>
<symbol id="i-save" viewBox="0 0 24 24"><path d="M15.2 3a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/><path d="M17 21v-7a1 1 0 0 0-1-1H8a1 1 0 0 0-1 1v7"/><path d="M7 3v4a1 1 0 0 0 1 1h7"/></symbol>
<symbol id="i-download" viewBox="0 0 24 24"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" x2="12" y1="15" y2="3"/></symbol>
<symbol id="i-grid-3x3" viewBox="0 0 24 24"><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M3 9h18"/><path d="M3 15h18"/><path d="M9 3v18"/><path d="M15 3v18"/></symbol>
<symbol id="i-maximize-2" viewBox="0 0 24 24"><polyline points="15 3 21 3 21 9"/><polyline points="9 21 3 21 3 15"/><line x1="21" x2="14" y1="3" y2="10"/><line x1="3" x2="10" y1="21" y2="14"/></symbol>
<symbol id="i-box" viewBox="0 0 24 24"><path d="M21 8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16Z"/><path d="m3.3 7 8.7 5 8.7-5"/><path d="M12 22V12"/></symbol>
<symbol id="i-target" viewBox="0 0 24 24"><circle cx="12" cy="12" r="10"/><circle cx="12" cy="12" r="6"/><circle cx="12" cy="12" r="2"/></symbol>
<symbol id="i-ruler" viewBox="0 0 24 24"><path d="M21.3 15.3a2.4 2.4 0 0 1 0 3.4l-2.6 2.6a2.4 2.4 0 0 1-3.4 0L2.7 8.7a2.41 2.41 0 0 1 0-3.4l2.6-2.6a2.41 2.41 0 0 1 3.4 0Z"/><path d="m14.5 12.5 2-2"/><path d="m11.5 9.5 2-2"/><path d="m8.5 6.5 2-2"/><path d="m17.5 15.5 2-2"/></symbol>
<symbol id="i-timer" viewBox="0 0 24 24"><line x1="10" x2="14" y1="2" y2="2"/><line x1="12" x2="15" y1="14" y2="11"/><circle cx="12" cy="14" r="8"/></symbol>
<symbol id="i-move-up-right" viewBox="0 0 24 24"><path d="M13 5h6v6"/><path d="M19 5 5 19"/></symbol>
<symbol id="i-lock" viewBox="0 0 24 24"><rect width="18" height="11" x="3" y="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></symbol>
<symbol id="i-eye" viewBox="0 0 24 24"><path d="M2.06 12.35a1 1 0 0 1 0-.7 10.75 10.75 0 0 1 19.88 0 1 1 0 0 1 0 .7 10.75 10.75 0 0 1-19.88 0"/><circle cx="12" cy="12" r="3"/></symbol>
<symbol id="i-keyboard" viewBox="0 0 24 24"><path d="M10 8h.01"/><path d="M12 12h.01"/><path d="M14 8h.01"/><path d="M16 12h.01"/><path d="M18 8h.01"/><path d="M6 8h.01"/><path d="M7 16h10"/><path d="M8 12h.01"/><rect width="20" height="16" x="2" y="4" rx="2"/></symbol>
<symbol id="i-palette" viewBox="0 0 24 24"><circle cx="13.5" cy="6.5" r=".5"/><circle cx="17.5" cy="10.5" r=".5"/><circle cx="8.5" cy="7.5" r=".5"/><circle cx="6.5" cy="12.5" r=".5"/><path d="M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.9 0 1.7-.8 1.7-1.7 0-.4-.2-.8-.5-1.1-.3-.3-.5-.7-.5-1.1 0-.9.8-1.7 1.7-1.7H16c3.1 0 5.5-2.4 5.5-5.5C21.5 6 17.2 2 12 2z"/></symbol>
'''
defs=defs.replace('</defs></svg>','')+extra+'</defs></svg>'
defs=defs.replace('<svg width="0" height="0" style="position:absolute" aria-hidden="true"><defs>','<svg width="0" height="0" style="position:absolute" aria-hidden="true"><defs>',1)
my=open(HERE+'/style.css').read()

rail=re.search(r'<nav class="rail".*?</nav>',open(SRC,encoding='utf8').read(),re.S).group(0)
def I(n,c=''): return f'<svg class="i {c}" aria-hidden="true"><use href="#i-{n}"/></svg>'

def titlebar(crumb):
    return f'''<div class="titlebar"><div class="tb-brand"><div class="owl">{I('sparkles')}</div><b>Athena</b></div>
  <div class="tb-nav"><button class="ibtn js-back" aria-label="Indietro (Alt+←)">{I('arrow-left')}</button><button class="ibtn js-fwd" aria-label="Avanti (Alt+→)">{I('arrow-right')}</button></div>
  <div class="crumb">{crumb}</div>
  <button class="btn ghost back" aria-label="Torna allo Studio">{I('arrow-left')}<span>Torna allo Studio</span></button>
  <div class="tb-right"><button class="srch" aria-label="Cerca">{I('search')}<span>Cerca o chiedi ad Athena</span><kbd>Ctrl K</kbd></button>
   <button class="ibtn js-theme" aria-label="Tema scuro o chiaro"><svg class="i" aria-hidden="true"><use class="ti" href="#i-moon"/></svg></button><div class="avatar" title="Marco Rossi">MR</div></div></div>'''
def crumb(*items):
    s=[];
    for i,t in enumerate(items):
        last=i==len(items)-1
        s.append(f'<b>{t}</b>' if last else f'<a href="#">{t}</a>'+I('chevron-right','sm'))
    return ''.join(s)

def tf(icon,label,active=False,dd=True,pop='',cid=''):
    a=' data-active="true"' if active else ''
    d=f'<button class="td" aria-label="Scegli lo strumento: {label}" aria-haspopup="menu">{I("chevron-down")}</button>' if dd else ''
    return f'<div class="tf{"" if dd else " solo"}"{a}{cid}><button class="tm" aria-label="{label}">{I(icon)}<span class="lbl">{label}</span></button>{d}{pop}</div>'
def pop(items):
    r=['<div class="pop" role="menu">']
    for ic,t,sub,k,chk in items:
        r.append(f'<button role="menuitemradio" aria-checked="{"true" if chk else "false"}">{I(ic)}<span><b>{t}</b><small>{sub}</small></span><kbd>{k}</kbd></button>')
    r.append('</div>');return ''.join(r)

def right(extra_view,dirty):
    sv=('<span class="dirty">Non salvate</span><button class="btn pri sm" aria-label="Salva">Salva</button>' if dirty else
        f'<button class="btn ghost sm" disabled>{I("check")}Salvato</button>')
    return f'''<div class="ws-r">{extra_view}<button class="xp hide-n">{I('download')}Esporta{I('chevron-down')}</button>
  <button class="tbtn ovf" aria-label="Altri strumenti">{I('ellipsis')}</button>{sv}</div>'''

# ---------------- 3D ----------------
svg3d,cam=scene3d.build3d()
gz=scene3d.gizmo()
def row(c,formula,val='',dsl='',kind='',vis=True,extra='',eye=True):
    cls='alg-row'+(' dep' if kind=='dep' else '')+(' ro' if kind=='ro' else '')
    d=f'<span class="dsl">{dsl}</span>' if dsl else ''
    v=f'<div class="val">{val}</div>' if val else ''
    return f'''<div class="{cls}" style="--c:var(--{c})"><button class="vis{'' if vis else ' off'}" aria-label="{'Nascondi' if vis else 'Mostra'} oggetto"><i></i></button><div class="alg-b">{d}<div class="l1"><span class="fx">{formula}</span></div>{v}{extra}</div><button class="tbtn" aria-label="Altre azioni">{I('ellipsis')}</button></div>'''
sty=f'''<div class="sty"><span class="chip">{I('palette')}Quota <i class="mv">z</i></span><div class="sl" style="--c:var(--s0)"><i style="width:78%"></i><b style="left:78%"></b></div><span class="pc">78%</span><button class="tbtn sm" style="width:24px;height:24px;margin:0" aria-label="Reticolo" aria-pressed="true">{I('grid-3x3')}</button></div>'''
alg=[
 row('s0',fm('z = x^2 − y^2'),'sella iperbolica',extra=sty),
 row('s0',fm('P = (1 ; 0,5 ; 0,75)'),'punto sulla superficie',dsl='punto_su(f, 1 ; 0,5)',kind='dep'),
 row('s2',fm('π: z = 2x − y − 0,75'),'piano tangente in P',dsl='piano_tg(f, P)',kind='dep'),
 row('s5',fm('n⃗ = (−2 ; 1 ; 1)'),'normale in P · |n⃗| = 2,449',dsl='normale(f, P)',kind='dep'),
 row('s3',fm('σ: y = 1'),f'curva sezione: <b>z = x² − 1</b>',dsl='sezione(f, y = 1)',kind='dep',
     extra=f'<div><button class="btn mini on" aria-pressed="true">{I("line-chart")}<span class="hide-n">Nascondi curva 2D</span><span class="show-n">Mostra curva 2D</span></button></div>'),
 row('s4',fm('c_k: x^2 − y^2 = k'),'k ∈ {−1 ; −0,5 ; 0 ; 0,5 ; 1}',dsl='livelli(f, −1, 1, 0,5)',kind='dep'),
 row('s1',fm('L: (t ; −0,8 ; 0,36)'),'retta orizzontale',kind=''),
 row('s3',fm('Q_1 = (−1 ; −0,8 ; 0,36)'),fm('Q_2 = (1 ; −0,8 ; 0,36)'),dsl='interseca(f, L)',kind='dep'),
]
grp=f'''<div class="alg-grp"><div class="gh">{I('lock')}Punti critici · 1</div>
 <div class="alg-row ro" style="--c:var(--gold)"><button class="vis" aria-label="Nascondi oggetto"><i></i></button><div class="alg-b"><div class="l1"><span class="fx">{fm('O = (0 ; 0 ; 0)')}</span></div><div class="val">punto di sella · det <i class="mv">H</i> = −4 &lt; 0</div></div></div></div>'''
tools3=(tf('rotate-3d','Orbita',dd=False)
 +tf('circle-dot','Punto',pop=pop([('circle-dot','Punto su superficie','Vincola un punto a z = f(x, y)','P',False),('crosshair','Punto nello spazio','Inserisci le coordinate (x ; y ; z)','',False)]))
 +tf('spline','Piano tangente',True,pop=pop([('spline','Piano tangente','Clicca un punto della superficie','T',True),('move-up-right','Retta normale','Normale alla superficie in un punto','N',False),('sigma','Gradiente ∇f','Vettore ∇f(x₀, y₀) sul piano xy','G',False)]),cid=' id="fam-tan"')
 +tf('layers','Sezioni',pop=pop([('layers','Sezione con un piano','x = c, y = c o piano libero','S',False),('line-chart','Curve di livello','f(x, y) = k, anche sul piano di base','K',False),('crosshair','Intersezione','Superficie con retta o piano','I',False)]))
 +tf('target','Analisi',pop=pop([('target','Estremi e punti critici','∇f = 0, classificati con l’Hessiana','E',False)])))
view3=f'<button class="tbtn hide-n" aria-pressed="true" aria-label="Griglia">{I("grid-3x3")}</button><button class="tbtn hide-n" aria-pressed="true" aria-label="Riquadro 3D">{I("box")}</button><button class="tbtn hide-n" aria-label="Adatta alla vista">{I("maximize-2")}</button><span class="vsep hide-n"></span>'
win3=f'''<div class="win" id="win3">
 {titlebar(crumb('Materie','Analisi 1','Area grafica · <i class="mv">z</i> = <i class="mv">x</i>² − <i class="mv">y</i>²'))}
 <div class="body">{rail}
 <main class="main ws">
  <div class="ws-toolbar" role="toolbar" aria-label="Strumenti 3D">
   <button class="tbtn tgl js-drawer" aria-pressed="true" aria-label="Vista algebra" title="Vista algebra">{I('panel-left')}</button>
   <button class="tbtn" aria-label="Annulla (Ctrl+Z)" title="Annulla">{I('undo-2')}</button><button class="tbtn dim" aria-label="Ripeti (Ctrl+Maiusc+Z)" title="Ripeti">{I('redo-2')}</button>
   <span class="vsep"></span>{tools3}
   {right(view3,True)}
  </div>
  <div class="row">
   <aside class="alg-pane" aria-label="Vista algebra"><div class="alg-h"><h2>Algebra 3D</h2><span class="chip">9</span><span class="sp"></span><button class="tbtn" aria-label="Tastiera matematica" title="Tastiera">{I('keyboard')}</button><button class="tbtn" aria-label="Aggiungi riga">{I('plus')}</button></div>
    <div class="alg-list">{''.join(alg)}{grp}</div>
    <button class="alg-add">{I('plus')}Aggiungi…</button></aside>
   <div class="cv">
        {svg3d}
    <div class="gz" aria-label="Camera"><div class="tri">{gz}</div><div class="ang">θ 28° · φ 20°</div>
     <div class="vb"><button aria-pressed="false">Alto</button><button aria-pressed="false">Fronte</button><button aria-pressed="false">Lato</button><button aria-label="Reimposta la vista" title="Reimposta">{I('rotate-ccw')}</button></div></div>
    <div class="sec2d"><div class="sh"><span><i class="mv">y</i> = 1 · <i class="mv">z</i> = <i class="mv">x</i>² − 1</span><span class="sp"></span><button class="tbtn" aria-label="Chiudi">{I('x')}</button></div>{scene3d.sec2d()}</div>
    <div class="hint">{I('rotate-3d','sm')}Trascina per ruotare · Maiusc+trascina per spostare · rotella per lo zoom</div>
   </div>
  </div>
  <div class="ws-status"><span class="tl"><span class="tile xs t2">{I('spline')}</span><span class="nm">Piano tangente</span></span><span class="sg">Clicca un punto sulla superficie · Esc per tornare a Orbita</span>
   <div class="r"><span class="snap">Aggancio: sella O (0 ; 0 ; 0)</span><span class="co">x = 1,000 &nbsp;y = 0,500 &nbsp;z = 0,750</span><span class="sc">dominio [−1,5 ; 1,5]²</span></div></div>
 </main></div></div>'''

# ---------------- simulazione ----------------
def prm(n,val,unit,pct,lo,hi):
    return f'<div class="prm"><div class="ph2"><span class="pn">{n}</span><span class="pv">{val}<u>{unit}</u></span></div><div class="sl" style="--c:var(--accent)"><i style="width:{pct}%"></i><b style="left:{pct}%"></b></div><div class="rng"><span>{lo}</span><span>{hi}</span></div></div>'
def chk(on,c,txt,sub=''):
    s=f'<span class="sub">{sub}</span>' if sub else ''
    return f'<div class="chk" role="checkbox" aria-checked="{"true" if on else "false"}" style="--c:var(--{c})"><span class="bx">{I("check")}</span><i class="sw2"></i><span>{txt}</span>{s}</div>'
par=(f'<div class="psec">Condizioni iniziali e costanti</div>'
 +prm(fm('v_0'),'12,0','m/s',40,'0','30')+prm(fm('θ'),'50,0','°',55.6,'0°','90°')+prm(fm('m'),'0,50','kg',9,'0,1','5')
 +f'<div class="prm"><div class="ph2"><span class="pn">{fm("g")}</span><span class="pv">9,81<u>m/s²</u></span></div><div class="seg sm"><button aria-pressed="true">Terra</button><button aria-pressed="false">Luna</button><button aria-pressed="false">Marte</button></div></div>'
 +f'<div class="psec">Vettori e tracce</div>'
 +chk(True,'s2','Velocità '+fm('v⃗'),'v<sub>x</sub>, v<sub>y</sub>')+chk(True,'s1','Accelerazione '+fm('a⃗'))+chk(False,'s6','Forza '+fm('F⃗'),'4,91 N')
 +chk(True,'s0','Scia stroboscopica','Δt = 0,2 s')+chk(False,'fg3','Attrito dell’aria','c = 0,15 kg/s')
 +f'<div class="psec">Risultati del motore <span class="chip ok" style="height:20px;font-size:11px;margin-left:6px;text-transform:none;letter-spacing:0">{I("shield-check","sm")}Verificati</span></div>'
 +f'<div class="res3"><div><small>Gittata</small><b>{f2(sim.R)}<u>m</u></b></div><div><small>Quota max</small><b>{f2(sim.HM)}<u>m</u></b></div><div><small>Durata</small><b>{f2(sim.T)}<u>s</u></b></div></div>')
tc=sim.TC;pct=tc/sim.T*100
tools_s=(tf('mouse-pointer-2','Seleziona',True,dd=False)
 +tf('move-up-right','Vettori',pop=pop([('move-up-right','Velocità','Frecce e componenti vₓ, v_y','V',True),('move-up-right','Accelerazione','Vettore a⃗ = g⃗','A',True),('move-up-right','Forza','Vettore F⃗ = m g⃗','F',False)]))
 +tf('ruler','Righello',dd=False)+tf('timer','Cronometro',dd=False))
view_s=f'<button class="tbtn hide-n" aria-pressed="true" aria-label="Griglia">{I("grid-3x3")}</button><button class="tbtn hide-n" aria-pressed="true" aria-label="Scala uguale"><span style="font:600 11px var(--mono)">1:1</span></button><button class="tbtn hide-n" aria-label="Adatta alla vista">{I("maximize-2")}</button><span class="vsep hide-n"></span>'
winS=f'''<div class="win" id="winS">
 {titlebar(crumb('Materie','Fisica 1','Simulazione · moto parabolico'))}
 <div class="body">{rail}
 <main class="main ws">
  <div class="ws-toolbar" role="toolbar" aria-label="Strumenti di simulazione">
   <button class="tbtn tgl js-drawer" aria-pressed="true" aria-label="Parametri" title="Parametri">{I('panel-left')}</button>
   <button class="tbtn" aria-label="Annulla (Ctrl+Z)" title="Annulla">{I('undo-2')}</button><button class="tbtn dim" aria-label="Ripeti (Ctrl+Maiusc+Z)" title="Ripeti">{I('redo-2')}</button>
   <span class="vsep"></span>{tools_s}
   {right(view_s,False)}
  </div>
  <div class="row">
   <aside class="alg-pane par" aria-label="Parametri"><div class="alg-h"><h2>Parametri fisici</h2><span class="sp"></span><button class="tbtn" aria-label="Ripristina i valori iniziali" title="Ripristina">{I('rotate-ccw')}</button></div>
    <div class="alg-list">{par}</div></aside>
   <div class="stage">
    <div class="cv">     <div class="hud"><span><i class="mv" style="font-size:13px">t</i> = <b>{f2(tc)}</b> s</span><span class="hx"><i class="mv" style="font-size:13px">x</i> = <b>{f2(sim.X(tc))}</b> m</span><span><i class="mv" style="font-size:13px">y</i> = <b>{f2(sim.Y(tc))}</b> m</span><span>|<i class="mv" style="font-size:13px">v</i>| = <b>{f2(sim.VM(tc))}</b> m/s</span><span class="hx"><i class="mv" style="font-size:13px">E</i> = <b>{f2(sim.E,1)}</b> J</span></div>
     {sim.stage()}</div>
    <div class="tr" role="group" aria-label="Controlli di riproduzione">
     <button class="tbtn sm" aria-label="Azzera" title="Azzera">{I('rotate-ccw')}</button><button class="tbtn sm" aria-label="Passo indietro" title="Passo −Δt">{I('skip-back')}</button>
     <button class="play" aria-label="Avvia">{I('play')}Avvia</button><button class="tbtn sm" aria-label="Passo avanti" title="Passo +Δt">{I('skip-forward')}</button>
     <div class="scr"><div class="sl"><i style="width:{pct:.1f}%"></i><b style="left:{pct:.1f}%"></b><span class="tk2" style="left:{sim.TA/sim.T*100:.1f}%" title="Apice"></span></div><span class="tt">t = {f2(tc)} <span>/ {f2(sim.T)} s</span></span></div>
     <div class="seg sm" aria-label="Velocità di riproduzione"><button aria-pressed="false">0,25×</button><button aria-pressed="false">0,5×</button><button aria-pressed="true">1×</button><button aria-pressed="false">2×</button></div></div>
     <div class="dockbar"><span class="seg sm"><button data-v="pos" aria-pressed="true">Posizione x(t)</button><button data-v="vel" aria-pressed="false">Velocità v(t)</button><button data-v="both" aria-pressed="false">Affiancati</button></span></div>
    <div class="dock" data-v="pos">
     <div class="gp pn-pos"><div class="gh2">Posizione <span class="lg"><span class="tu">asse t (s)</span><span style="--c:var(--s0)"><i></i>x (m)</span><span style="--c:var(--s3)"><i></i>y (m)</span></span></div>{sim.graph('pos')}</div>
     <div class="gp pn-vel"><div class="gh2">Velocità <span class="lg"><span class="tu">asse t (s)</span><span style="--c:var(--s2)"><i></i>|v| (m/s)</span><span style="--c:var(--s1)"><i></i>v<sub style="font-size:9px">y</sub> (m/s)</span></span></div>{sim.graph('vel')}</div>
    </div>
   </div>
  </div>
  <div class="ws-status"><span class="tl"><span class="tile xs t0">{I('mouse-pointer-2')}</span><span class="nm">Seleziona</span></span><span class="sg">Trascina il corpo o un vettore per cambiare le condizioni iniziali · Spazio avvia/pausa · ← → passo</span>
   <div class="r"><span class="co">t = {f2(tc)} s · Δt = 0,05 s</span><span class="sc">1 m = 50 px</span></div></div>
 </main></div></div>'''

js='''<script>
(()=>{const $=(s,r=document)=>r.querySelector(s),$$=(s,r=document)=>[...r.querySelectorAll(s)];
const root=document.documentElement,h=location.hash;
function setTheme(t){root.dataset.theme=t;$$('.ti').forEach(u=>u.setAttribute('href',t==='light'?'#i-sun':'#i-moon'))}
$$('.js-theme').forEach(b=>b.onclick=()=>setTheme(root.dataset.theme==='light'?'dark':'light'));
$$('.js-back').forEach(b=>b.onclick=()=>history.back());$$('.js-fwd').forEach(b=>b.onclick=()=>history.forward());
const sim=h.includes('simulazione');
$('#spazio').classList.toggle('on',!sim);$('#simulazione').classList.toggle('on',sim);
$$('.tf .td,.tf .tm').forEach(b=>b.onclick=e=>{const f=b.closest('.tf');if(!$('.pop',f))return;e.stopPropagation();const o=f.classList.contains('open');$$('.tf.open').forEach(x=>x.classList.remove('open'));if(b.classList.contains('td')||o)f.classList.toggle('open',!o)});
document.addEventListener('click',()=>$$('.tf.open').forEach(x=>x.classList.remove('open')));
const syncTgl=()=>$$('.tbtn.tgl').forEach(b=>b.setAttribute('aria-pressed',matchMedia('(max-width:900px)').matches?b.closest('.win').classList.contains('drawer'):true));
$$('.js-drawer').forEach(b=>b.onclick=()=>{b.closest('.win').classList.toggle('drawer');syncTgl()});
$$('.dockbar button').forEach(b=>b.onclick=()=>{const s=b.closest('.stage'),d=$('.dock',s);d.dataset.v=b.dataset.v;$$('.dockbar button',s).forEach(x=>x.setAttribute('aria-pressed',x===b))});
$$('.seg button').forEach(b=>{if(b.dataset.v)return;b.onclick=()=>{$$('button',b.parentNode).forEach(x=>x.setAttribute('aria-pressed',x===b))}});
if(h.includes('menu')&&!sim)$('#fam-tan').classList.add('open');
if(h.includes('cassetto'))$$('.win').forEach(w=>w.classList.add('drawer'));
syncTgl();addEventListener('resize',syncTgl);
if(h.includes('affiancati')){$$('.dock').forEach(d=>{d.dataset.v='both'});$$('.dockbar button').forEach(x=>x.setAttribute('aria-pressed',x.dataset.v==='both'))}
if(h.includes('fermo'))root.classList.add('still');
if(h.includes('chiaro'))setTheme('light');
})();
</script>'''

doc=f'''<!doctype html>
<html lang="it" data-theme="dark">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Athena · Area di lavoro 3D e simulazione (G-01, varianti)</title>
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Geist:wght@400;500;600;700&family=Geist+Mono:wght@400;500;600&display=swap">
<style>
{chr(10).join(css)}
{my}
</style></head>
<body>
{defs}
<div class="page">
<section class="vw on" id="spazio" aria-label="Area di lavoro 3D">{win3}</section>
<section class="vw" id="simulazione" aria-label="Area di lavoro con simulazione di Fisica 1">{winS}</section>
</div>
{js}
<!--
Tavola «varianti» (G-01): Area di lavoro a tutto schermo, varianti 3D e simulazione. Stesso guscio dell'area 2D (barra in alto,
pannello a sinistra, barra di stato, Annulla/Ripeti, Salva). Ancore: #spazio (default) / #simulazione, #chiaro #scuro #fermo,
#menu (tendina «Piano tangente» aperta, solo 3D), #cassetto (pannello a sinistra aperto come cassetto, a 760 px),
#affiancati (a 760 px i due grafici del dock affiancati). Combinabili: #simulazione,chiaro,fermo.

Dati: superficie z = x² − y² (sella), dominio [−1,5; 1,5]², mesh 22×22 proiettata davvero (camera θ = 28°, φ = 20°, prospettiva lieve),
punto P(1 ; 0,5 ; 0,75), piano tangente z = 2x − y − 0,75, normale n = (−2 ; 1 ; 1), sezione y = 1 (z = x² − 1), curve di livello k ∈ [−1, 1] a passo 0,5,
retta L (t ; −0,8 ; 0,36) con intersezioni Q₁,₂ = (±1 ; −0,8 ; 0,36), punto critico O(0 ; 0 ; 0) con det H = −4 (sella).
Moto parabolico: v₀ = 12 m/s, θ = 50°, g = 9,81 m/s², m = 0,5 kg → gittata 14,46 m, quota max 4,31 m, durata 1,87 s; a t = 1,20 s:
x = 9,26 m, y = 3,97 m, |v| = 8,13 m/s, E = 36,0 J (curve x(t), y(t), |v|(t), v_y(t) calcolate dalle stesse formule).

Componenti Kosmos esistenti: AppShell/Rail, Breadcrumb, IconButton, Button (pri, ghost, sm), Chip/Pill, Segmented, Slider (ControlledSlider),
Checkbox, Popover/menu_from_entries (famiglie di strumenti), Kbd, Tooltip, IconTile, Card.
Componenti nuovi generici proposti: ToolFamily (split-pill: strumento attivo + tendina), WorkspaceShell (toolbar + pannello comprimibile/cassetto + canvas + status),
CameraGizmo (triade + viste preimpostate), Transport (azzera/passo/play/scrub/velocità), TimeSeriesDock (grafici con cursore del tempo condiviso).
-->
</body></html>'''
open(HERE+'/../../varianti.html','w',encoding='utf8').write(doc)
print(len(doc))
