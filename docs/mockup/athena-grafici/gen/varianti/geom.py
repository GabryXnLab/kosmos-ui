import math
# ---------- utilità di formule: mini-markup -> HTML ----------
FUN={'sin','cos','tan','ln','log','det','max','min'}
def fm(s):
    out=[];i=0;n=len(s)
    def grp(i):
        if i<n and s[i]=='{':
            j=s.index('}',i);return s[i+1:j],j+1
        return s[i],i+1
    while i<n:
        c=s[i]
        if c in '^_':
            g,i=grp(i+1);cls='msup' if c=='^' else 'msub'
            out.append(f'<sup class="{cls}">{fm(g)}</sup>' if c=='^' else f'<sub class="{cls}">{fm(g)}</sub>');continue
        if c.isalpha() and c.isascii() and any(s.startswith(f,i) for f in FUN):
            f=[f for f in FUN if s.startswith(f,i)][0];out.append(f'<span class="mfn">{f}</span>');i+=len(f);continue
        if c.isalpha():
            j=i+1
            while j<n and s[j] in '⃗̂': j+=1
            out.append(f'<i class="mv">{s[i:j]}</i>');i=j;continue
        if c in '=∈≈→':
            out.append(f'<span class="mrel">{c}</span>');i+=1;continue
        if c in '+−·∇':
            out.append(f'<span class="mop">{c}</span>' if c!='∇' else '<span class="mfn">∇</span>');i+=1;continue
        if c.isdigit():
            j=i
            while j<n and (s[j].isdigit() or (s[j]==',' and j+1<n and s[j+1].isdigit())): j+=1
            out.append(f'<span class="mn">{s[i:j]}</span>');i=j;continue
        out.append(c);i+=1
    return ''.join(out)

def f2(x,d=2): return f'{x:.{d}f}'.replace('.',',').replace('-','−')

# ---------- scena 3D ----------
LIM=1.5; ZL=2.5
class Cam:
    def __init__(s,az=-35,el=25,S=92,cx=420,cy=330,D=12):
        s.a=math.radians(az);s.e=math.radians(el);s.S=S;s.cx=cx;s.cy=cy;s.D=D
    def __call__(s,x,y,z):
        xr=x*math.cos(s.a)-y*math.sin(s.a); yr=x*math.sin(s.a)+y*math.cos(s.a)
        up=z*math.cos(s.e)+yr*math.sin(s.e); dep=yr*math.cos(s.e)-z*math.sin(s.e)
        k=s.D/(s.D+dep)
        return (s.cx+s.S*xr*k, s.cy-s.S*up*k, dep)
def pt(c,x,y,z):
    X,Y,_=c(x,y,z);return f'{X:.1f},{Y:.1f}'
def poly(c,pts,close=False):
    d='M'+' L'.join(pt(c,*p) for p in pts)
    return d+('Z' if close else '')
f=lambda x,y:x*x-y*y

def surface(c,N=22):
    xs=[-LIM+2*LIM*i/N for i in range(N+1)]
    faces=[]
    for i in range(N):
        for j in range(N):
            q=[(xs[i],xs[j]),(xs[i+1],xs[j]),(xs[i+1],xs[j+1]),(xs[i],xs[j+1])]
            P=[c(x,y,f(x,y)) for x,y in q]
            dep=sum(p[2] for p in P)/4
            zc=sum(f(x,y) for x,y in q)/4
            b=max(0,min(8,int((zc+2.25)/4.5*9)))
            faces.append((dep,b,' '.join(f'{p[0]:.1f},{p[1]:.1f}' for p in P)))
    faces.sort(key=lambda t:-t[0])
    return '\n'.join(f'<polygon class="q{b}" points="{pts}"/>' for _,b,pts in faces)

def level_paths(k,M=80):
    """segmenti (x,y) della curva x²−y²=k dentro il dominio"""
    segs=[]
    def run(gen):
        cur=[]
        for p in gen:
            if p is None:
                if len(cur)>1: segs.append(cur)
                cur=[]
            else: cur.append(p)
        if len(cur)>1: segs.append(cur)
    us=[-LIM+2*LIM*i/M for i in range(M+1)]
    if k>0:
        for sg in (1,-1):
            run([(sg*math.sqrt(k+u*u),u) if k+u*u<=LIM**2 else None for u in us])
    elif k<0:
        for sg in (1,-1):
            run([(u,sg*math.sqrt(-k+u*u)) if -k+u*u<=LIM**2 else None for u in us])
    else:
        segs.append([(-LIM,-LIM),(LIM,LIM)]);segs.append([(-LIM,LIM),(LIM,-LIM)])
    return segs
