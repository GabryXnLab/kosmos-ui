(()=>{
const $=(s,r=document)=>r.querySelector(s),$$=(s,r=document)=>[...r.querySelectorAll(s)];
const root=document.documentElement,H=location.hash.slice(1).split(','),flag=f=>H.includes(f);
function setTheme(t){root.dataset.theme=t;$('#ti').setAttribute('href',t==='light'?'#i-sun':'#i-moon')}
$('#theme').onclick=()=>setTheme(root.dataset.theme==='light'?'dark':'light');
if(flag('fermo'))root.classList.add('still');
if(flag('chiaro'))setTheme('light');if(flag('scuro'))setTheme('dark');
const win=$('#win'),g=$('#g'),cv=$('#cv');
const I=(n,c='')=>`<svg class="i ${c}" aria-hidden="true"><use href="#i-${n}"/></svg>`;
const CHEV=I('chevron-right','sm');
const crumb=(...p)=>$('#crumb').innerHTML=p.map((x,i)=>i<p.length-1?`<a href="#">${x}</a>${CHEV}`:`<b>${x}</b>`).join('');
const owl=`<div class="who"><span class="owl">${I('sparkles')}</span>Athena</div>`;

/* ---------- verifica: contenuti (numeri dal motore, vedi gen/albero_gen.py) ---------- */
const LV=['Richiamo','Richiamo','Applicazione','Applicazione','Trasferimento'];
const prog=cls=>`<div class="prog">${LV.map((l,i)=>`<div class="${cls[i]}"><i></i>${i+1} · ${l}</div>`).join('')}</div>`;
const vhd=(sub,extra='')=>`<div class="vhd"><span class="tile sm m-fisica" style="--c:var(--m)">${I('shield-check')}</span><div class="tt"><b>Verifica conoscenza · Forze: peso, attrito, molla</b><span>${sub}</span></div>${extra}<button class="ibtn" aria-label="Chiudi">${I('x')}</button></div>`;
const Q=`${vhd('5 domande: 2 di richiamo, 2 di applicazione, 1 di trasferimento · senza tempo limite','<span class="chip">'+I('history')+'Iniziata alle 18:42</span>')}
 ${prog(['dn','dn','cu','',''])}
 <div class="qcard"><div class="qm"><span class="lbl">Domanda 3 di 5 · Applicazione</span><span class="sp"></span><span class="chip">${I('book-open')}Dalla fonte: Mazzoldi, es. 2.14</span><span class="chip acc">${I('cpu')}Risultato valutato dal motore</span></div>
  <p>Una cassa di <span class="math">12 kg</span> è tirata su un pavimento orizzontale da una forza orizzontale <span class="math"><i>F</i> = 50 N</span>. Il coefficiente di attrito dinamico è <span class="math"><i>μ</i><sub>d</sub> = 0,30</span>. Quanto vale l'accelerazione della cassa? (<span class="math"><i>g</i> = 9,81 m/s²</span>)</p>
  <div class="ans"><label class="fld">Risultato<span class="in foc">1,22<span class="u">m/s²</span></span></label><label class="fld w">Svolgimento (il metodo lo legge il valutatore)<span class="ta">F − μ m g = m a → a = (50 − 0,30·12·9,81)/12 = 14,68/12</span></label></div></div>
 <div class="vfoot"><span class="note">Le domande 1 e 2 sono registrate; crediti e verdetto alla fine, calcolati dal codice. <b style="color:var(--warn);font-weight:600">Chiedere all'assistente (Ctrl J) conta come aiuto.</b></span><button class="btn sm ghost">Salta</button><button class="btn sm pri">${I('check')}Conferma risposta</button></div>`;
const rows=(r5,cr5,by5,tot,q3='<td class="mono">1,22 m/s²</td><td><span class="by eng">'+I('cpu')+'motore · chiave 1,224</span></td><td class="n">1,0</td>',c5='')=>`<table class="atbl"><thead><tr><th>#</th><th>Livello</th><th>Risposta</th><th>Valutata da</th><th style="text-align:right">Credito</th></tr></thead><tbody>
 <tr><td>1</td><td>Richiamo</td><td>Legge di Hooke, <span class="math"><i>F</i> = −<i>k x</i></span></td><td><span class="by">${I('sparkles')}valutatore · 0,92</span></td><td class="n">1,0</td></tr>
 <tr><td>2</td><td>Richiamo</td><td>Attrito statico ≤ <span class="math"><i>μ</i><sub>s</sub><i>N</i></span></td><td><span class="by">${I('sparkles')}valutatore · 0,88</span></td><td class="n">1,0</td></tr>
 <tr><td>3</td><td>Applicazione</td>${q3}</tr>
 <tr><td>4</td><td>Applicazione</td><td class="mono">2,45 cm</td><td><span class="by eng">${I('cpu')}motore · chiave 2,453</span></td><td class="n">1,0</td></tr>
 <tr${c5}><td>5</td><td>Trasferimento</td><td>${r5}</td><td><span class="by">${by5}</span></td><td class="n">${cr5}</td></tr>
 </tbody></table><div class="note">Credito pesato ${tot} · pesi: richiamo 1, applicazione 1,5, trasferimento 2</div>`;
const crit=list=>`<div class="crit">${list.map(([k,t,c])=>`<div class="${k}">${I(k==='y'?'check-circle':k==='x'?'circle-x':'circle-help')}<span>${t}</span><code>${c||''}</code></div>`).join('')}</div>`;
const CODE=`<span class="by">${I('cpu')}Deciso dal codice · check_verdict</span>`;
const foot=`<div class="vfoot"><span class="note">«Non sono d'accordo» apre la correzione del profilo; la verifica resta nella storia.</span><button class="btn sm ghost">${I('flag')}Non sono d'accordo</button><button class="btn sm pri">${I('arrow-right')}Continua sul cammino</button></div>`;
const r5ok='<span class="math"><i>v</i> = √(<i>μ</i><sub>s</sub><i>g r</i>)</span>, 15,3 m/s';
const VERD=`${vhd('Conclusa alle 18:57 · 5 risposte su 5 · nessun aiuto')}
 ${prog(['ok','ok','ok','ok','pt'])}
 <div class="vd c-ok">${'<span class="tile">'+I('shield-check')+'</span>'}<div><b>Superato</b><span>Forze: peso, attrito, molla passa a «superato» · verificato il 26 nov</span></div>${CODE}</div>
 ${crit([['y','Tutte le 5 domande hanno risposta e nessuna è aiutata','0 aiuti'],['y','Credito pesato ≥ 0,80','0,89'],['y','Almeno un\'applicazione corretta valutata dal motore','2 su 2'],['y','Modello dopo l\'aggiornamento: padronanza','0,71 → 0,84']])}
 ${rows(r5ok+' <span class="fg3">(manca km/h: 55,2)</span>','0,6',I('cpu')+'motore · 15,34 m/s','6,2 / 7 = 0,89')}
 ${foot}`;
const NOTYET=`${vhd('Conclusa alle 18:57 · 5 risposte su 5 · 1 aiutata')}
 ${prog(['ok','ok','ko','ok','ko'])}
 <div class="vd c-mid"><span class="tile">${I('rotate-ccw')}</span><div><b>Non ancora</b><span>Livelli deboli: <b style="display:inline;font:inherit;color:var(--fg)">applicazione</b> e <b style="display:inline;font:inherit;color:var(--fg)">trasferimento</b> · il nodo resta «quasi» (0,71 → 0,69)</span></div>${CODE}</div>
 ${crit([['x','Una risposta è aiutata: hai chiesto all\'assistente alla domanda 5','1 aiuto'],['x','Credito pesato ≥ 0,80','0,56'],['x','Almeno un\'applicazione corretta valutata dal motore','1 su 2'],['q','Modello dopo l\'aggiornamento','0,71 → 0,69']])}
 ${rows('<span class="math"><i>v</i> = <i>μ g r</i></span>, 235 m/s <span class="chip warn" style="height:18px;font-size:11px">aiutata</span>','<span class="bad">0,2</span>',I('cpu')+'motore · 15,34 m/s','3,9 / 7 = 0,56','<td class="mono bad">4,17 m/s²</td><td><span class="by eng">'+I('cpu')+'motore · chiave 1,224</span></td><td class="n bad">0,0</td>')}
 <div class="mdl">${I('lightbulb')}<span>Alla domanda 3 hai scritto <b class="mono" style="font-size:13px">4,17 m/s²</b>: è <span class="math"><i>F</i>/<i>m</i></span>, manca l'attrito. Proposta: 2 esercizi di applicazione dalle fonti, poi riprova fra 3 giorni.</span></div>
 <div class="vfoot"><span class="note">Il verdetto si ricalcola dalle sole righe delle risposte.</span><button class="btn sm ghost">${I('flag')}Non sono d'accordo</button><button class="btn sm pri">${I('square-check')}Esercizi di applicazione</button></div>`;
const INC=`${vhd('Conclusa alle 18:57 · 3 risposte in foto')}
 ${prog(['ok','uk','uk','ok','uk'])}
 <div class="vd" style="--c:var(--warn)"><span class="tile">${I('circle-help')}</span><div><b>Non conclusivo</b><span>Tre risposte non si sono potute valutare con sicurezza: lo stato del nodo non cambia</span></div>${CODE}</div>
 ${crit([['q','Più di due risposte con fiducia della valutazione < 0,6','3 su 5'],['q','Domande 2, 3, 5: foto con trascrizione incerta (OCR)','0,41 · 0,52 · 0,38']])}
 <div class="vfoot"><span class="note">Nessun credito è stato inventato: le risposte restano salvate e puoi confermare le trascrizioni.</span><button class="btn sm ghost">Ripeti più tardi</button><button class="btn sm pri">${I('pencil')}Conferma le trascrizioni</button></div>`;
const OPT=`${vhd('Caso: verifica superata, ma il modello resta sotto soglia (0,71 → 0,78 &lt; 0,80)')}
 <div class="optnote" style="border-color:var(--s5)">${I('scale')}<span><b>Domanda B per il proprietario (README §9).</b> Stesse risposte, stesso credito (0,89, nessun aiuto, motore 2 su 2); cambia solo l'ultima condizione di <span class="mono">Passed</span>. Non è la UI finale: dopo la scelta resta uno solo dei due pannelli.</span></div>
 <div class="optwrap">
  <div class="opt rec"><div class="oh">B1 · Il nodo resta «quasi»<span class="chip acc">raccomandata</span></div>
   <div class="vd c-mid" style="padding:10px 12px"><span class="tile" style="width:36px;height:36px">${I('rotate-ccw')}</span><div><b style="font-size:17px">Quasi: serve altra evidenza</b><span>Verifica registrata come superata</span></div></div>
   ${crit([['y','Risposte, credito, motore','0,89'],['x','Stato di padronanza dopo l\'aggiornamento','0,78']])}
   <div class="mini"><svg width="34" height="34" viewBox="-17 -17 34 34"><circle r="12" fill="none" stroke="var(--line2)" stroke-width="3"/><circle r="12" fill="none" stroke="var(--gold)" stroke-width="3" stroke-linecap="round" transform="rotate(-90)" stroke-dasharray="58.8 75.4"/><circle r="8" fill="color-mix(in srgb,var(--s1) 22%,var(--bg))" stroke="var(--s1)"/></svg><div><b>Nell'albero: anello oro 0,78</b><br><span>«verifica superata il 26 nov» nella storia, nessun sigillo verde</span></div></div>
   <div class="ob">Athena chiede ancora 2 esercizi di applicazione o un ripasso fra 3 giorni. Lo stato resta quello di <span class="mono">concept_state</span>: un'unica fonte di verità (regole 4 e 6).</div></div>
  <div class="opt"><div class="oh">B2 · «Superato» d'ufficio<span class="chip">alternativa</span></div>
   <div class="vd c-ok" style="padding:10px 12px"><span class="tile" style="width:36px;height:36px">${I('shield-check')}</span><div><b style="font-size:17px">Superato</b><span>Per verifica, senza aiuti</span></div></div>
   ${crit([['y','Risposte, credito, motore','0,89'],['q','Stato del modello (non conta per il verdetto)','0,78']])}
   <div class="mini"><svg width="34" height="34" viewBox="-17 -17 34 34"><circle r="12" fill="none" stroke="var(--line2)" stroke-width="3"/><circle r="12" fill="none" stroke="var(--ok)" stroke-width="3" stroke-linecap="round" transform="rotate(-90)" stroke-dasharray="58.8 75.4"/><circle r="8" fill="color-mix(in srgb,var(--s1) 22%,var(--bg))" stroke="var(--s1)"/><g transform="translate(9 9)"><circle r="5.5" fill="var(--ok)" stroke="var(--desk)" stroke-width="1.5"/><path d="M-2.6 0.2l1.8 1.8 3.4-3.6" fill="none" stroke="var(--desk)" stroke-width="1.5" stroke-linecap="round"/></g></svg><div><b>Nell'albero: verde con sigillo, valore 0,78</b><br><span>lo stato del nodo diverge dalla stima del modello</span></div></div>
   <div class="ob">Più gratificante, ma il nodo dice «superato» con una padronanza stimata sotto soglia: il ripasso e la frontiera lo trattano come solido.</div></div>
 </div>`;

/* ---------- chat del dock ---------- */
const CH={
 base:{sess:'· Chat',ctx:`${I('sparkles')}Sta guardando: <b>Forze: peso, attrito, molla</b> · albero`,
  msgs:`<div class="msg-u">Cosa mi manca per arrivare all'oscillatore armonico?</div><div class="msg-a">${owl}<span>Dal cammino: 8 passi. I più vicini sono <b>Forze</b> (0,71) e <b>Moto circolare</b> (0,66), già sulla frontiera. Il passo più lungo è in Analisi: EDO del primo e del secondo ordine.</span></div>`,
  comp:`<div class="cw"><span>Chiedi su questo concetto…</span><button class="go" aria-label="Invia">${I('arrow-up')}</button></div>`},
 ver:{sess:'· Chat',ctx:`${I('shield-check')}Sta guardando: <b>Verifica · Forze</b> (domanda 3 di 5)`,
  msgs:`<div class="msg-a">${owl}<span>Sto seguendo la verifica in corso. Posso aiutarti, ma la domanda su cui chiedi conterà come aiutata.</span></div>`,
  comp:`<div class="aid">${I('triangle-alert')}<span><b>Chiedere qui vale come aiuto.</b> La domanda 3 conterà come aiutata e la verifica non potrà risultare «superata».</span></div><div class="cw"><span>Chiedi un aiuto…</span><button class="go" aria-label="Invia">${I('arrow-up')}</button></div>`},
 spi:{sess:'· Spiegamelo: Oscillatore armonico',ctx:`${I('sparkles')}Sta guardando: <b>Oscillatore armonico</b> · albero`,
  msgs:`<div class="msg-u">Spiegamelo</div><div class="msg-a">${owl}<span>Preparo un vault temporaneo su <b>Oscillatore armonico</b>. Lo scheletro lo decide il codice: nota, equazioni, grafico, simulazione, formulario, esercizi, indice.</span>
  <div class="steps"><div class="sh"><span>Passo 3 di 6</span><span>non salvato</span></div><div class="pbar"><i style="width:42%"></i></div>
   <div class="s done">${I('check-circle')}Scheda del concetto e 4 brani delle fonti</div>
   <div class="s done">${I('check-circle')}Prerequisiti: 3 non superati, li cito nella nota</div>
   <div class="s now">${I('loader')}Scrivo la nota «Oscillatore armonico da zero»</div>
   <div class="s todo">${I('circle-dashed')}Equazioni, grafico, simulazione</div>
   <div class="s todo">${I('circle-dashed')}Formulario ed esercizi (prima dalle fonti)</div>
   <div class="s todo">${I('circle-dashed')}Controllo delle parti dello scheletro</div></div>
  <button class="btn sm" disabled style="align-self:flex-start">${I('external-link')}Apri il vault temporaneo</button></div>`,
  comp:`<div class="cw"><span>Intanto chiedi pure…</span><button class="go" aria-label="Invia">${I('arrow-up')}</button></div>`},
};
function dock(k){const c=CH[k];$('#dsess').textContent=c.sess;$('#dctx').innerHTML=c.ctx;$('#dchat').innerHTML=c.msgs;$('#dcomp').innerHTML=c.comp;win.classList.add('dock-on');$('#dockbtn').classList.add('on')}
$('#dockbtn').onclick=()=>{if(win.classList.contains('dock-on')){win.classList.remove('dock-on');$('#dockbtn').classList.remove('on')}else dock('base')};
$('#dclose').onclick=()=>{win.classList.remove('dock-on');$('#dockbtn').classList.remove('on')};
$('#qchat').innerHTML=`<div class="msg-u">Spiegamelo</div><div class="msg-a">${owl}<span>Pronto: 8 oggetti nel vault temporaneo. Una formula (<b>Energia totale</b>) è stata rifiutata dal motore e la simulazione manca: lo trovi segnato nell'albero.</span></div><div class="msg-u">Correggi l'energia totale</div><div class="msg-a">${owl}<span>Corretto: <span class="math"><i>E</i> = ½ <i>k A</i>²</span> = 0,25 J con i parametri del grafico. Ti propongo di sostituirla nel pacchetto.</span></div>`;

/* ---------- posizioni nell'albero ---------- */
function nodeBox(id){const n=$(`.n[data-id="${id}"] .core`),r=n.getBoundingClientRect(),c=cv.getBoundingClientRect();return{x:r.left-c.left+r.width/2,y:r.top-c.top+r.height/2,r:r.width/2}}
/* a 760 la tela scorre in orizzontale a scala piena (niente corsia nascosta); si parte dal cammino in Fisica 1 */
const scr=document.createElement('div');scr.className='scr';cv.prepend(scr);scr.appendChild(g);
function fit(){if(innerWidth<=900)scr.scrollLeft=Math.max(0,scr.scrollWidth*0.47)}
fit();$$('.abar .mc').forEach(b=>b.onclick=()=>{if(innerWidth<=900)scr.scrollLeft=b.classList.contains('m-analisi')?0:scr.scrollWidth*0.47});
$$('.n').forEach(n=>n.onclick=()=>{if(innerWidth<=900)det.classList.add('open')});
function menuAt(id){const m=$('#cmenu');m.style.display='flex';const b=nodeBox(id),cw=cv.clientWidth,ch=cv.clientHeight;
 let x=b.x+b.r+14+(+(m.dataset.dx||0)),y=b.y-30;if(m.dataset.left||x+m.offsetWidth>cw-8)x=b.x-b.r-14-m.offsetWidth;x=Math.max(8,x);y=Math.max(8,Math.min(y,ch-m.offsetHeight-8));m.style.left=x+'px';m.style.top=y+'px'}

/* ---------- stati ---------- */
const S=H.find(h=>!['chiaro','scuro','fermo'].includes(h))||'pieno';
win.classList.add('st-'+S);
crumb('Profilo','Albero delle conoscenze');$('#nav-p').setAttribute('aria-current','page');
const det=$('#det'),sheet=$('#sheet'),vc=$('#vcard'),bn=$('#bn');
const banner=(cls,html,btn)=>{bn.style.display='flex';bn.className='banner '+cls;$('#bnt').innerHTML=html;if(btn===null)$('#bnb').style.display='none';else if(btn)$('#bnb').innerHTML=btn};
const sheetOn=h=>{sheet.style.display='flex';vc.innerHTML=h;det.style.display='none'};
if(S==='menu'){$('#cmenu').dataset.left=1;menuAt(32);$$('.n[data-id="32"]').forEach(n=>n.classList.add('sel'));$('.n.sel[data-id="27"]').classList.remove('sel')}
if(S==='cerca'){g.classList.add('srch-on');$('#sf').classList.add('on');$('#sft').innerHTML='<b>osc</b>';$('#sf').insertAdjacentHTML('beforeend','<span class="cnt">3</span>');$$('.n').forEach(n=>{if(/oscill|pendolo/i.test(n.dataset.n))n.classList.add('hit')});
 $('#fltt').textContent='Stato: tutti · 3 trovati'}
if(S==='verifica'){sheetOn(Q);if(innerWidth>900||flag('dock'))dock('ver')}
if(S==='verdetto')sheetOn(VERD);
if(S==='non-ancora')sheetOn(NOTYET);
if(S==='non-conclusivo')sheetOn(INC);
if(S==='opzioni-b'){sheetOn(OPT);vc.style.width='min(860px,100%)'}
if(S==='spiegamelo'){dock('spi');det.style.display='none';$$('.n.sel').forEach(n=>n.classList.remove('sel'));$('.n[data-id="32"]').classList.add('sel')}
if(S==='vuoto'){$('#empty').style.display='flex';det.style.display='none';$$('.mc').forEach(m=>m.setAttribute('aria-pressed','false'));$('.abar').insertAdjacentHTML('afterbegin','<button class="mc m-geometria" aria-pressed="true"><i></i>Geometria<b>0</b></button>');$('#leg').style.display='none';$('.goalsel').style.display='none';$('.layers').style.display='none'}
if(S==='errore'){banner('',`<b>Non ho potuto leggere il modello dello studente</b>Il database ha risposto con un errore. I prerequisiti si vedono, la padronanza no: nessun nodo è mostrato come «non visto».`);
 $('#leg').innerHTML=`<span><svg width="14" height="14" viewBox="-7 -7 14 14"><circle r="5.5" fill="none" stroke="var(--fg3)" stroke-width="2.4" stroke-dasharray="1.5 3"/></svg>padronanza non letta <b>37</b></span>`;
 det.querySelector('.dh').innerHTML=`<div class="dt"><span class="tile sm m-fisica" style="--c:var(--m)">${I('compass')}</span><div style="flex:1"><h3>Forze: peso, attrito, molla</h3><div class="sub">Fisica 1 · livello 7</div></div></div><div class="mrow"><span class="stb c-nv">non letto</span><span class="unc-t">padronanza non disponibile</span></div><div class="note">Non mostro un valore finché la lettura non riesce: un errore non vale «zero».</div>`;
 det.querySelectorAll('.prl div').forEach(r=>{r.className='c-nv';r.querySelector('b').textContent='—'});$$('.ds h5 span',det).forEach(x=>{if(/superati/.test(x.textContent))x.textContent='stato non letto'});
 $('#dv').disabled=true}
if(S==='non-disponibile'){banner('warn',`<b>Motore di calcolo non disponibile</b>La verifica e «Spiegamelo» hanno bisogno del motore per le chiavi e i conti. L'albero resta consultabile.`,`${I('refresh-cw')}Riavvia il motore`);
 menuAt(27);$('#mwarn').style.display='none';$('#mnm').textContent='Forze: peso, attrito, molla';$('.cmenu .mh .stb').className='stb c-mid';$('.cmenu .mh .stb').textContent='quasi 0,71';
 ['#mi-ver','#mi-spi'].forEach(s=>{$(s).classList.add('dis');$(s).classList.remove('hov');$(s).querySelector('kbd').outerHTML='<span class="why">motore spento</span>'});$('#dv').disabled=true;$('#dspi').disabled=true;$('#dspi').title='Motore non disponibile'}
if(S==='in-corso'){$('#busy').style.display='block';det.style.display='none';$('#leg').style.display='none';
 let sk='';for(let r=0;r<9;r++)for(let c=0;c<(r%3)+3;c++){const x=60+c*190+(r%2)*60,y=40+r*74;sk+=`<circle class="sk" cx="${x}" cy="${y}" r="13"/><rect class="skl" x="${x+22}" y="${y-5}" width="${80+((r*7+c*13)%50)}" height="10" rx="5"/>`}$('#skel').innerHTML=sk}
if(S==='temporaneo'||S==='salva'){$('#r-albero').style.display='none';$('#r-quaderno').style.display='flex';$('#nav-p').removeAttribute('aria-current');$('#nav-q').setAttribute('aria-current','page');crumb('Quaderno','Spiegamelo: Oscillatore armonico','Oscillatore armonico da zero');$('#dockbtn').style.display='none';
 if(S==='salva')$('#pop').style.display='flex'}
if(S==='rotte'){$('#r-albero').style.display='none';$('#r-rotte').style.display='flex';$('#nav-p').removeAttribute('aria-current');crumb('Tavola','Assistente sulle tre rotte')}
if(innerWidth<=900&&['pieno','cerca'].includes(S)){}
if(flag('dettaglio'))det.classList.add('open');
$('#detbtn').onclick=()=>det.classList.toggle('open');$('#detx').onclick=()=>det.classList.remove('open');
})();
