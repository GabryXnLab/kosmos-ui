import math
from geom import *

W,H=840,660
def build3d(az=-28,el=20):
    c=Cam(az,el,S=88,cx=W*0.46,cy=H*0.52)
    out=[]
    # --- scatola: griglia di base e due pareti di fondo
    def seg(a,b,cls='gl'): return f'<path class="{cls}" d="M{pt(c,*a)} L{pt(c,*b)}"/>'
    g=[]
    step=0.5
    ts=[-LIM+i*step for i in range(int(2*LIM/step)+1)]
    for t in ts:
        cl='gl gm gf' if abs(t)<1e-9 else 'gl gf'
        g.append(seg((t,-LIM,-ZL),(t,LIM,-ZL),cl));g.append(seg((-LIM,t,-ZL),(LIM,t,-ZL),cl))
    # pareti lontane
    def dep(x,y,z): return c(x,y,z)[2]
    xf=max((-LIM,LIM),key=lambda x:dep(x,0,0)); yf=max((-LIM,LIM),key=lambda y:dep(0,y,0))
    zs=[-ZL+i for i in range(int(2*ZL)+1)]
    for t in ts:
        g.append(seg((xf,t,-ZL),(xf,t,ZL)));g.append(seg((t,yf,-ZL),(t,yf,ZL)))
    for z in zs:
        cl='gl gm' if abs(z)<1e-9 else 'gl'
        g.append(seg((xf,-LIM,z),(xf,LIM,z),cl));g.append(seg((-LIM,yf,z),(LIM,yf,z),cl))
    # cornice di base e spigoli verticali
    base=[(-LIM,-LIM,-ZL),(LIM,-LIM,-ZL),(LIM,LIM,-ZL),(-LIM,LIM,-ZL)]
    g.append(f'<path class="gb" d="{poly(c,base,True)}"/>')
    for x,y in [(xf,yf),(xf,-yf),(-xf,yf)]:
        g.append(seg((x,y,-ZL),(x,y,ZL),'gb'))
    out.append('<g class="g-box">'+''.join(g)+'</g>')
    # --- curve di livello proiettate sulla base
    ks=[-1,-0.5,0,0.5,1]
    lv=[]
    for k in ks:
        for sg in level_paths(k):
            lv.append(f'<path class="lvb" d="{poly(c,[(x,y,-ZL) for x,y in sg])}"/>')
    out.append('<g class="g-lvb">'+''.join(lv)+'</g>')
    # --- superficie
    out.append('<g class="g-surf">'+surface(c)+'</g>')
    # --- curve di livello sulla superficie
    lv=[]
    for k in ks:
        for sg in level_paths(k):
            lv.append(f'<path class="lvs" d="{poly(c,[(x,y,k) for x,y in sg])}"/>')
    out.append('<g class="g-lvs">'+''.join(lv)+'</g>')
    # --- sezione y=1: piano e curva
    ys=1.0
    quad=[(-LIM,ys,-ZL),(LIM,ys,-ZL),(LIM,ys,ZL),(-LIM,ys,ZL)]
    xsamp=[-LIM+2*LIM*i/60 for i in range(61)]
    out.append(f'<g class="g-sec"><path class="secp" d="{poly(c,quad,True)}"/>'
               f'<path class="secc" d="{poly(c,[(x,ys,f(x,ys)) for x in xsamp])}"/></g>')
    # --- retta L e intersezioni Q1,Q2 con la superficie: (t; -0,8; 0,36)
    yL,zL=-0.8,0.36
    out.append(f'<g class="g-line"><path class="lnL" d="M{pt(c,-LIM,yL,zL)} L{pt(c,LIM,yL,zL)}"/></g>')
    # --- piano tangente in P=(1; 0,5; 0,75): z = 2x - y - 0,75
    x0,y0=1.0,0.5;z0=f(x0,y0)
    pl=lambda x,y:2*x-y-0.75
    hw=0.55
    tq=[(x0-hw,y0-hw),(x0+hw,y0-hw),(x0+hw,y0+hw),(x0-hw,y0+hw)]
    tp=[(x,y,pl(x,y)) for x,y in tq]
    tg=''.join(f'<path class="tgl" d="M{pt(c,*a)} L{pt(c,*b)}"/>' for a,b in [
        ((x0-hw,y0,pl(x0-hw,y0)),(x0+hw,y0,pl(x0+hw,y0))),((x0,y0-hw,pl(x0,y0-hw)),(x0,y0+hw,pl(x0,y0+hw)))])
    out.append(f'<g class="g-tan"><path class="tgp" d="{poly(c,tp,True)}"/>{tg}</g>')
    # --- normale in P: n=(-2,1,1), lunghezza visiva 1,25
    n=(-2,1,1);L=1.25/math.sqrt(6)
    Pn=(x0+n[0]*L,y0+n[1]*L,z0+n[2]*L)
    X1,Y1,_=c(x0,y0,z0);X2,Y2,_=c(*Pn);NX,NY=X2,Y2
    ang=math.atan2(Y2-Y1,X2-X1)
    ah=[(X2,Y2),(X2-9*math.cos(ang-.45),Y2-9*math.sin(ang-.45)),(X2-9*math.cos(ang+.45),Y2-9*math.sin(ang+.45))]
    out.append(f'<g class="g-nor"><path class="nrm" d="M{X1:.1f},{Y1:.1f} L{X2:.1f},{Y2:.1f}"/><path class="nrh" d="M{ah[0][0]:.1f},{ah[0][1]:.1f} L{ah[1][0]:.1f},{ah[1][1]:.1f} L{ah[2][0]:.1f},{ah[2][1]:.1f}Z"/></g>')
    # --- assi
    ax=[]
    for nm,a,b in [('x',(-LIM,0,0),(1.9,0,0)),('y',(0,-LIM,0),(0,1.6,0)),('z',(0,0,-ZL),(0,0,2.9))]:
        X1,Y1,_=c(*a);X2,Y2,_=c(*b);ang=math.atan2(Y2-Y1,X2-X1)
        ax.append(f'<path class="axl" d="M{X1:.1f},{Y1:.1f} L{X2:.1f},{Y2:.1f}"/>')
        ax.append(f'<path class="axh" d="M{X2:.1f},{Y2:.1f} L{X2-9*math.cos(ang-.4):.1f},{Y2-9*math.sin(ang-.4):.1f} M{X2:.1f},{Y2:.1f} L{X2-9*math.cos(ang+.4):.1f},{Y2-9*math.sin(ang+.4):.1f}"/>')
        ax.append(f'<text class="axt" x="{X2+8*math.cos(ang)+3:.1f}" y="{Y2+8*math.sin(ang)+4:.1f}">{nm}</text>')
    # tacche numeriche
    for v in (-1,1):
        X,Y,_=c(v,-yf if False else (-yf),0) if False else c(v,0,0); ax.append(f'<text class="tk" x="{X:.1f}" y="{Y+14:.1f}" text-anchor="middle">{f2(v,0)}</text>')
        X,Y,_=c(0,v,0); ax.append(f'<text class="tk" x="{X+10:.1f}" y="{Y+4:.1f}">{f2(v,0)}</text>')
    for v in (-2,2):
        X,Y,_=c(0,0,v); ax.append(f'<text class="tk" x="{X-10:.1f}" y="{Y+4:.1f}" text-anchor="end">{f2(v,0)}</text>')
    out.append('<g class="g-ax">'+''.join(ax)+'</g>')
    # --- punti
    def dot(p,cls,r=5):
        X,Y,_=c(*p);return f'<circle class="{cls}" cx="{X:.1f}" cy="{Y:.1f}" r="{r}"/>',X,Y
    pts=[];lab=[]
    d,X,Y=dot((0,0,0),'pt-gold',6);pts.append(d);lab.append(f'<text class="pl gold" x="{X+4:.1f}" y="{Y+34:.1f}"><tspan class="mvt">O</tspan><tspan class="lsm" dx="6">punto di sella</tspan></text>')
    d,X,Y=dot((x0,y0,z0),'pt-s0',6);pts.append(d);lab.append(f'<text class="pl" x="{X+10:.1f}" y="{Y+18:.1f}"><tspan class="mvt">P</tspan></text>')
    for sg,nm in ((-1,'Q'),(1,'Q')):
        d,X,Y=dot((sg,yL,zL),'pt-s3',5);pts.append(d)
    X,Y,_=c(-1,yL,zL);lab.append(f'<text class="pl s3" x="{X-4:.1f}" y="{Y-12:.1f}" text-anchor="end"><tspan class="mvt">Q</tspan><tspan class="lsub" dy="4">1</tspan></text>')
    X,Y,_=c(1,yL,zL);lab.append(f'<text class="pl s3" x="{X+8:.1f}" y="{Y-12:.1f}"><tspan class="mvt">Q</tspan><tspan class="lsub" dy="4">2</tspan></text>')
    X,Y,_=c(*[ (tq[2][0],tq[2][1],pl(*tq[2])) ][0]);lab.append(f'<text class="pl s2" x="{X+8:.1f}" y="{Y+4:.1f}"><tspan class="mvt">π</tspan></text>')
    lab.append(f'<text class="pl s5" x="{NX+8:.1f}" y="{NY-6:.1f}"><tspan class="mvt">n</tspan><tspan class="mvt">⃗</tspan></text>')
    X,Y,_=c(LIM,ys,ZL);lab.append(f'<text class="pl s3" x="{X+6:.1f}" y="{Y-6:.1f}" text-anchor="end"><tspan class="mvt">y</tspan> = 1</text>')
    out.append('<g class="g-pts">'+''.join(pts)+'</g><g class="g-lab">'+''.join(lab)+'</g>')
    return f'<svg class="cv3" viewBox="0 0 {W} {H}" preserveAspectRatio="xMidYMid meet" role="img" aria-label="Superficie z = x² − y² con piano tangente, normale, sezione y = 1, curve di livello e intersezioni">'+''.join(out)+'</svg>', c

def gizmo(az=-28,el=20):
    c=Cam(az,el,S=27,cx=42,cy=50,D=1e6)
    s=[]
    for nm,v,col in (('x',(1,0,0),'s1'),('y',(0,1,0),'s2'),('z',(0,0,1),'s0')):
        X0,Y0,_=c(0,0,0);X,Y,_=c(*v)
        s.append(f'<path d="M{X0:.1f},{Y0:.1f} L{X:.1f},{Y:.1f}" class="gz-{col}"/>')
        dx,dy=X-X0,Y-Y0;l=math.hypot(dx,dy) or 1
        s.append(f'<circle cx="{X:.1f}" cy="{Y:.1f}" r="3.4" class="gzf-{col}"/><text class="gzt" x="{X+dx/l*9:.1f}" y="{Y+dy/l*9+4:.1f}" text-anchor="middle">{nm}</text>')
    return '<svg viewBox="0 0 88 92" width="88" height="92" aria-hidden="true">'+''.join(s)+'</svg>'

def sec2d():
    w,h=220,150;pl,pr,pt_,pb=30,12,12,24
    xs=lambda x:pl+(x+1.5)/3*(w-pl-pr); ys=lambda z:pt_+(1.5-z)/2.5*(h-pt_-pb)
    s=[]
    for z in (-1,0,1):
        s.append(f'<path class="g2" d="M{pl},{ys(z):.1f} H{w-pr}"/><text class="tk" x="{pl-6}" y="{ys(z)+4:.1f}" text-anchor="end">{f2(z,0)}</text>')
    for x in (-1,0,1):
        s.append(f'<path class="g2" d="M{xs(x):.1f},{pt_} V{h-pb}"/><text class="tk" x="{xs(x):.1f}" y="{h-pb+14}" text-anchor="middle">{f2(x,0)}</text>')
    s.append(f'<path class="ax2" d="M{pl},{ys(0):.1f} H{w-pr} M{xs(0):.1f},{pt_} V{h-pb}"/>')
    pts=[(xs(x),ys(x*x-1)) for x in [-1.5+3*i/48 for i in range(49)]]
    s.append('<path class="secc2" d="M'+' L'.join(f'{a:.1f},{b:.1f}' for a,b in pts)+'"/>')
    s.append(f'<circle class="pt-s3" cx="{xs(-1):.1f}" cy="{ys(0):.1f}" r="3.6"/><circle class="pt-s3" cx="{xs(1):.1f}" cy="{ys(0):.1f}" r="3.6"/><circle class="pt-gold" cx="{xs(0):.1f}" cy="{ys(-1):.1f}" r="3.6"/>')
    s.append(f'<text class="lsm" x="{w-pr-2}" y="{pt_+10}" text-anchor="end">z</text><text class="lsm" x="{w-pr}" y="{ys(0)-5:.1f}" text-anchor="end">x</text>')
    return f'<svg viewBox="0 0 {w} {h}" width="{w}" height="{h}" role="img" aria-label="Sezione y = 1: parabola z = x² − 1">'+''.join(s)+'</svg>'
