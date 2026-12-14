import math
from geom import f2
V0,TH,G,M=12.0,50.0,9.81,0.5
vx=V0*math.cos(math.radians(TH)); vy0=V0*math.sin(math.radians(TH))
T=2*vy0/G; R=vx*T; HM=vy0**2/(2*G); TA=vy0/G
TC=1.20
X=lambda t:vx*t; Y=lambda t:vy0*t-0.5*G*t*t; VY=lambda t:vy0-G*t; VM=lambda t:math.hypot(vx,VY(t))
E=0.5*M*V0**2
def stage():
    W,H=830,380;x0,gy,S=64,322,50
    sx=lambda x:x0+S*x; sy=lambda y:gy-S*y
    s=[]
    for m in range(0,16):
        s.append(f'<path class="{"gl gm" if m%2==0 else "gl"}" d="M{sx(m):.1f},{sy(5):.1f} V{gy}"/>')
    for m in range(0,6):
        s.append(f'<path class="{"gl gm" if m%2==0 else "gl"}" d="M{x0},{sy(m):.1f} H{sx(15.5):.1f}"/>')
    s.append(f'<path class="gnd" d="M{x0-30},{gy} H{W-10}"/>')
    for m in range(0,30):
        xx=x0-30+m*28
        if xx<W-30: s.append(f'<path class="hat" d="M{xx},{gy+1} l-9,11"/>')
    for m in range(0,16,2):
        s.append(f'<text class="tk" x="{sx(m):.1f}" y="{gy+26}" text-anchor="middle">{m}</text>')
    s.append(f'<text class="axt" x="{sx(15.5)+4:.1f}" y="{gy+26}" >x (m)</text>')
    for m in range(1,5):
        s.append(f'<text class="tk" x="{x0-9}" y="{sy(m)+4:.1f}" text-anchor="end">{m}</text>')
    s.append(f'<text class="axt" x="{x0+6}" y="{sy(5)-8:.1f}">y (m)</text>')
    s.append(f'<path class="axl" d="M{x0},{gy} V{sy(5.2):.1f}"/>')
    s.append(f'<path class="mk" d="M{x0},{sy(HM):.1f} H{sx(X(TA)):.1f}"/><text class="lsm" x="{x0+8}" y="{sy(HM)-7:.1f}"><tspan class="mvt">h</tspan><tspan class="lsub" dy="3">max</tspan><tspan dy="-3"> = {f2(HM)} m</tspan></text>')
    s.append(f'<path class="mk" d="M{sx(R):.1f},{gy} V{sy(0.9):.1f}"/><text class="lsm" x="{sx(R):.1f}" y="{sy(0.9)-6:.1f}" text-anchor="middle">gittata {f2(R)} m</text>')
    pts=lambda a,b,n:[(sx(X(a+(b-a)*i/n)),sy(Y(a+(b-a)*i/n))) for i in range(n+1)]
    d=lambda p:'M'+' L'.join(f'{a:.1f},{b:.1f}' for a,b in p)
    s.append(f'<path class="trf" d="{d(pts(TC,T,40))}"/><path class="trp" d="{d(pts(0,TC,60))}"/>')
    k=0
    while 0.2*k<=T+1e-9:
        t=0.2*k;cl='stb' if t<=TC+1e-9 else 'stb fut'
        s.append(f'<circle class="{cl}" cx="{sx(X(t)):.1f}" cy="{sy(Y(t)):.1f}" r="3.2"/>');k+=1
    ang=math.radians(TH);r=38
    s.append(f'<path class="v0" d="M{x0},{gy} L{x0+S*vx*0.42:.1f},{gy-S*vy0*0.42:.1f}"/>')
    s.append(f'<path class="arc" d="M{x0+r},{gy} A{r},{r} 0 0 0 {x0+r*math.cos(ang):.1f},{gy-r*math.sin(ang):.1f}"/>')
    s.append(f'<text class="lsm" x="{x0+r+8}" y="{gy-9}" ><tspan class="mvt">θ</tspan> = {f2(TH,0)}°</text>')
    bx,by=sx(X(TC)),sy(Y(TC))
    kv=7.0
    def arrow(x1,y1,x2,y2,cls,hs=8):
        a=math.atan2(y2-y1,x2-x1)
        return (f'<path class="{cls}" d="M{x1:.1f},{y1:.1f} L{x2:.1f},{y2:.1f}"/><path class="{cls} ah" d="M{x2:.1f},{y2:.1f} L{x2-hs*math.cos(a-.42):.1f},{y2-hs*math.sin(a-.42):.1f} L{x2-hs*math.cos(a+.42):.1f},{y2-hs*math.sin(a+.42):.1f}Z"/>')
    s.append(f'<path class="cmp" d="M{bx:.1f},{by:.1f} H{bx+kv*vx:.1f}"/><path class="cmp" d="M{bx+kv*vx:.1f},{by:.1f} V{by-kv*VY(TC):.1f}"/>')
    s.append(arrow(bx,by,bx+kv*vx,by-kv*VY(TC),'vec v'))
    s.append(arrow(bx,by,bx,by+3.2*G,'vec a'))
    s.append(f'<circle class="ball" cx="{bx:.1f}" cy="{by:.1f}" r="8"/>')
    s.append(f'<text class="lsm vl" x="{bx+kv*vx+8:.1f}" y="{by-kv*VY(TC)-2:.1f}"><tspan class="mvt">v⃗</tspan></text>')
    s.append(f'<text class="lsm al" x="{bx+9:.1f}" y="{by+3.2*G+4:.1f}"><tspan class="mvt">a⃗</tspan> = <tspan class="mvt">g⃗</tspan></text>')
    s.append(f'<text class="lsm" x="{bx+kv*vx*0.5:.1f}" y="{by+16:.1f}" text-anchor="middle"><tspan class="mvt">v</tspan><tspan class="lsub" dy="3">x</tspan></text>')
    return f'<svg class="cvs" viewBox="0 0 {W} {H}" preserveAspectRatio="xMidYMid meet" role="img" aria-label="Moto parabolico: traiettoria, vettori velocità e accelerazione, posizione a t = 1,20 s">'+''.join(s)+'</svg>'

def graph(kind):
    w,h=420,160;pl,pr,pt,pb=38,12,12,26
    tmax=2.0
    sx=lambda t:pl+(t/tmax)*(w-pl-pr)
    if kind=='pos':
        lo,hi,ticks=0,16,(0,4,8,12,16)
        curves=[('x',X,'c0'),('y',Y,'c3')]
    else:
        lo,hi,ticks=-12,14,(-10,-5,0,5,10)
        curves=[('v',VM,'c2'),('vy',VY,'c1')]
    sy=lambda v:pt+(hi-v)/(hi-lo)*(h-pt-pb)
    s=[]
    for v in ticks:
        lab=str(v).replace('-','−')
        s.append(f'<path class="{"gl gm" if v==0 else "gl"}" d="M{pl},{sy(v):.1f} H{w-pr}"/><text class="tk" x="{pl-7}" y="{sy(v)+4:.1f}" text-anchor="end">{lab}</text>')
    for t in (0,0.5,1.0,1.5,2.0):
        s.append(f'<path class="gl" d="M{sx(t):.1f},{pt} V{h-pb}"/><text class="tk" x="{sx(t):.1f}" y="{h-pb+15}" text-anchor="middle">{f2(t,1)}</text>')
    for nm,fn,cl in curves:
        d='M'+' L'.join(f'{sx(T*i/80):.1f},{sy(fn(T*i/80)):.1f}' for i in range(81))
        s.append(f'<path class="cu {cl}" d="{d}"/>')
    s.append(f'<path class="cur" d="M{sx(TC):.1f},{pt} V{h-pb}"/>')
    for nm,fn,cl in curves:
        s.append(f'<circle class="cdot {cl}" cx="{sx(TC):.1f}" cy="{sy(fn(TC)):.1f}" r="4"/>')
    return f'<svg viewBox="0 0 {w} {h}" preserveAspectRatio="xMidYMid meet" role="img" aria-label="Grafico sincronizzato col tempo">'+''.join(s)+'</svg>'
