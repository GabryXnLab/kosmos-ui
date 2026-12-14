"""Grafici SVG calcolati davvero (traiettoria del proiettile e pendolo) per quaderno.html e atomici.html."""
import math

G = 9.81


def traj(v0, th_deg):
    t = math.radians(th_deg)
    return lambda x: x * math.tan(t) - G * x * x / (2 * v0 * v0 * math.cos(t) ** 2)


def gittata(v0, th_deg):
    return v0 * v0 * math.sin(2 * math.radians(th_deg)) / G


def quota(v0, th_deg):
    return v0 * v0 * math.sin(math.radians(th_deg)) ** 2 / (2 * G)


class Plot:
    def __init__(self, w, h, xd, yd, m=(40, 14, 12, 28)):
        self.w, self.h, self.xd, self.yd = w, h, xd, yd
        self.l, self.r, self.t, self.b = m

    def X(self, x): return self.l + (x - self.xd[0]) / (self.xd[1] - self.xd[0]) * (self.w - self.l - self.r)
    def Y(self, y): return self.h - self.b - (y - self.yd[0]) / (self.yd[1] - self.yd[0]) * (self.h - self.t - self.b)

    def path(self, f, x0, x1, n=120):
        pts = [(x0 + (x1 - x0) * i / n) for i in range(n + 1)]
        return "M" + "L".join(f"{self.X(x):.1f} {self.Y(f(x)):.1f}" for x in pts)

    def frame(self, xt, yt, xlab="x [m]", ylab="y [m]"):
        o = [f'<svg viewBox="0 0 {self.w} {self.h}" width="100%" role="img" style="display:block">']
        for x in xt:
            o.append(f'<line x1="{self.X(x):.1f}" x2="{self.X(x):.1f}" y1="{self.t}" y2="{self.h-self.b}" stroke="var(--line)"/>')
        for y in yt:
            o.append(f'<line y1="{self.Y(y):.1f}" y2="{self.Y(y):.1f}" x1="{self.l}" x2="{self.w-self.r}" stroke="var(--line)"/>')
        ax0, ay0 = self.X(0), self.Y(0)
        o.append(f'<line x1="{self.l}" x2="{self.w-self.r}" y1="{ay0:.1f}" y2="{ay0:.1f}" stroke="var(--fg2)" stroke-width="1.2"/>')
        o.append(f'<line x1="{ax0:.1f}" x2="{ax0:.1f}" y1="{self.t}" y2="{self.h-self.b}" stroke="var(--fg2)" stroke-width="1.2"/>')
        tx = 'font-family="Geist Mono,monospace" font-size="10.5" fill="var(--fg2)"'
        for x in xt:
            if x: o.append(f'<text x="{self.X(x):.1f}" y="{ay0+14:.1f}" text-anchor="middle" {tx}>{x}</text>')
        for y in yt:
            if y: o.append(f'<text x="{ax0-6:.1f}" y="{self.Y(y)+3.5:.1f}" text-anchor="end" {tx}>{y}</text>')
        o.append(f'<text x="{self.w-self.r}" y="{ay0-6:.1f}" text-anchor="end" {tx}>{xlab}</text>')
        o.append(f'<text x="{ax0+6:.1f}" y="{self.t+8}" {tx}>{ylab}</text>')
        return o


def arrow(x1, y1, x2, y2, col, w=2, head=7):
    a = math.atan2(y2 - y1, x2 - x1)
    p1 = (x2 - head * math.cos(a - .42), y2 - head * math.sin(a - .42))
    p2 = (x2 - head * math.cos(a + .42), y2 - head * math.sin(a + .42))
    return (f'<line x1="{x1:.1f}" y1="{y1:.1f}" x2="{x2-math.cos(a)*head*.6:.1f}" y2="{y2-math.sin(a)*head*.6:.1f}" stroke="{col}" stroke-width="{w}" stroke-linecap="round"/>'
            f'<polygon points="{x2:.1f},{y2:.1f} {p1[0]:.1f},{p1[1]:.1f} {p2[0]:.1f},{p2[1]:.1f}" fill="{col}"/>')


def vectors_at(p, f, x, v0, th, scale=5.0, label=True):
    """Vettori v, vx, vy sul punto x della traiettoria (v in fg, componenti in --s2)."""
    t = math.radians(th)
    vx = v0 * math.cos(t)
    vy = vx * (math.tan(t) - G * x / (v0 * v0 * math.cos(t) ** 2))
    px, py = p.X(x), p.Y(f(x))
    o = [arrow(px, py, px + vx * scale, py, "var(--s2)", 1.8), arrow(px, py, px, py - vy * scale, "var(--s2)", 1.8),
         arrow(px, py, px + vx * scale, py - vy * scale, "var(--fg)", 2.2)]
    if label:
        tx = 'font-family="STIX Two Math,Georgia,serif" font-style="italic" font-size="13"'
        o.append(f'<text x="{px+vx*scale/2:.1f}" y="{py+14:.1f}" text-anchor="middle" fill="var(--s2)" {tx}>v<tspan font-size="9" dy="3">x</tspan></text>')
        o.append(f'<text x="{px-8:.1f}" y="{py-vy*scale/2+4:.1f}" text-anchor="end" fill="var(--s2)" {tx}>v<tspan font-size="9" dy="3">y</tspan></text>')
        o.append(f'<text x="{px+vx*scale+6:.1f}" y="{py-vy*scale+3:.1f}" fill="var(--fg)" {tx}>v</text>')
    return "".join(o)


def embed_graph():
    v0, th = 20, 45
    p = Plot(640, 236, (0, 46), (-1.5, 17), (36, 14, 10, 26))
    o = p.frame([10, 20, 30, 40], [5, 10, 15])
    f45, f60 = traj(v0, 45), traj(v0, 60)
    o.append(f'<path d="{p.path(f60, 0, gittata(v0, 60))}" fill="none" stroke="var(--s1)" stroke-width="2" stroke-dasharray="6 4"/>')
    o.append(f'<path d="{p.path(f45, 0, gittata(v0, 45))}" fill="none" stroke="var(--s0)" stroke-width="2.5" stroke-linecap="round"/>')
    o.append(vectors_at(p, f45, 28, v0, th, 4.6))
    H, G_ = quota(v0, 45), gittata(v0, 45)
    pts = [(0, 0, "O", "start", -8, 16), (G_ / 2, H, "H (20,4; 10,2)", "middle", 0, -9), (G_, 0, "G (40,8; 0)", "end", -8, -9)]
    tx = 'font-family="Geist Mono,monospace" font-size="10.5" fill="var(--fg)"'
    for x, y, lab, an, dx, dy in pts:
        o.append(f'<circle cx="{p.X(x):.1f}" cy="{p.Y(y):.1f}" r="3.8" fill="var(--bg)" stroke="var(--s0)" stroke-width="2"/>')
        o.append(f'<text x="{p.X(x)+dx:.1f}" y="{p.Y(y)+dy:.1f}" text-anchor="{an}" {tx}>{lab}</text>')
    lx, ly = p.X(30), p.Y(13.6)
    o.append(f'<g font-family="Geist,sans-serif" font-size="11" fill="var(--fg2)"><line x1="{lx}" x2="{lx+22}" y1="{ly}" y2="{ly}" stroke="var(--s0)" stroke-width="2.5"/><text x="{lx+28}" y="{ly+4}">θ = 45°</text>'
             f'<line x1="{lx}" x2="{lx+22}" y1="{ly+17}" y2="{ly+17}" stroke="var(--s1)" stroke-width="2" stroke-dasharray="6 4"/><text x="{lx+28}" y="{ly+21}">θ = 60° (confronto)</text></g>')
    o.append("</svg>")
    return "".join(o)


def big_graph():
    v0, th = 20, 45
    p = Plot(640, 340, (-3, 46), (-2, 22.5), (42, 16, 14, 28))
    o = p.frame([10, 20, 30, 40], [5, 10, 15, 20])
    f45 = traj(v0, 45)
    env = lambda x: v0 * v0 / (2 * G) - G * x * x / (2 * v0 * v0)
    xe = v0 * v0 / G
    o.append(f'<path d="{p.path(env, 0, xe)}" fill="none" stroke="var(--s4)" stroke-width="1.8" stroke-dasharray="7 5"/>')
    o.append(f'<path d="{p.path(f45, 0, gittata(v0, 45))}" fill="none" stroke="var(--s0)" stroke-width="2.5" stroke-linecap="round"/>')
    o.append(vectors_at(p, f45, 30, v0, th, 5.2))
    H, G_ = quota(v0, 45), gittata(v0, 45)
    tx = 'font-family="Geist Mono,monospace" font-size="11" fill="var(--fg)"'
    for x, y, lab, an, dx, dy in [(0, 0, "O (0; 0)", "start", 8, 18), (G_ / 2, H, "H (20,4; 10,2)", "middle", 0, -11), (G_, 0, "G (40,8; 0)", "end", -8, -9)]:
        o.append(f'<circle cx="{p.X(x):.1f}" cy="{p.Y(y):.1f}" r="4.2" fill="var(--bg)" stroke="var(--s0)" stroke-width="2.2"/>')
        o.append(f'<text x="{p.X(x)+dx:.1f}" y="{p.Y(y)+dy:.1f}" text-anchor="{an}" {tx}>{lab}</text>')
    o.append(f'<line x1="{p.X(G_/2):.1f}" x2="{p.X(G_/2):.1f}" y1="{p.Y(H):.1f}" y2="{p.Y(0):.1f}" stroke="var(--fg3)" stroke-dasharray="2 4"/>')
    lx, ly = p.X(30), p.Y(20.5)
    o.append(f'<g font-family="Geist,sans-serif" font-size="11.5" fill="var(--fg2)"><line x1="{lx}" x2="{lx+22}" y1="{ly}" y2="{ly}" stroke="var(--s0)" stroke-width="2.5"/><text x="{lx+28}" y="{ly+4}">traiettoria y(x)</text>'
             f'<line x1="{lx}" x2="{lx+22}" y1="{ly+18}" y2="{ly+18}" stroke="var(--s4)" stroke-width="1.8" stroke-dasharray="7 5"/><text x="{lx+28}" y="{ly+22}">parabola di sicurezza</text></g>')
    o.append("</svg>")
    return "".join(o)


def pendulum():
    L, th0, w = 1.2, math.radians(15), math.sqrt(G / 1.2)
    t = 1.25
    th = th0 * math.cos(w * t)
    W, H = 640, 300
    px, py, Lp = 250, 40, 190
    bx, by = px + Lp * math.sin(th), py + Lp * math.cos(th)
    ux, uy = (bx - px) / Lp, (by - py) / Lp
    tg = (math.cos(th), -math.sin(th))  # tangente (verso theta crescente)
    m, s_ = 0.5, 14
    mg = m * G
    o = [f'<svg viewBox="0 0 {W} {H}" width="100%" role="img" style="display:block">']
    o.append(f'<rect x="{px-60}" y="{py-14}" width="120" height="10" rx="3" fill="var(--raised)" stroke="var(--line2)"/>')
    for i in range(-5, 6):
        o.append(f'<line x1="{px+i*10}" x2="{px+i*10-6}" y1="{py-14}" y2="{py-20}" stroke="var(--fg3)"/>')
    o.append(f'<line x1="{px}" x2="{px}" y1="{py}" y2="{py+Lp+30}" stroke="var(--fg3)" stroke-dasharray="3 5"/>')
    # arco dell'angolo
    ra = 70
    a0, a1 = math.pi / 2, math.pi / 2 - th
    ax, ay = px + ra * math.cos(a0 - 0), py + ra * math.sin(a0)
    bx2, by2 = px + ra * math.sin(th), py + ra * math.cos(th)
    sweep = 0 if th < 0 else 1
    o.append(f'<path d="M{px} {py+ra} A{ra} {ra} 0 0 {sweep} {bx2:.1f} {by2:.1f}" fill="none" stroke="var(--gold)" stroke-width="1.6"/>')
    o.append(f'<text x="{px+(12 if th<0 else -62)}" y="{py+ra+22}" fill="var(--gold)" font-family="STIX Two Math,Georgia,serif" font-style="italic" font-size="14">θ = {th*180/math.pi:.1f}°</text>'.replace(".", ","))
    o.append(f'<line x1="{px}" y1="{py}" x2="{bx:.1f}" y2="{by:.1f}" stroke="var(--fg2)" stroke-width="2"/>')
    # vettori sulla sfera: u = filo (dal perno), t = tangente per theta crescente
    tx_, ty_ = math.cos(th), -math.sin(th)
    sc = lambda f: f * s_
    rad, tang = mg * math.cos(th), -mg * math.sin(th)
    o.append(arrow(bx, by, bx, by + sc(mg), "var(--s6)", 2.4))
    o.append(arrow(bx, by, bx + ux * sc(rad), by + uy * sc(rad), "var(--s6)", 1.5).replace('stroke-width="1.5"', 'stroke-width="1.5" stroke-dasharray="4 3"'))
    o.append(arrow(bx, by, bx + tx_ * sc(tang), by + ty_ * sc(tang), "var(--s6)", 1.5).replace('stroke-width="1.5"', 'stroke-width="1.5" stroke-dasharray="4 3"'))
    v = -th0 * w * math.sin(w * t) * L
    Tm = mg * math.cos(th) + m * v * v / L
    o.append(arrow(bx, by, bx - ux * sc(Tm), by - uy * sc(Tm), "var(--s0)", 2.4))
    o.append(arrow(bx, by, bx + tx_ * v * 120, by + ty_ * v * 120, "var(--s2)", 2.2))
    o.append(f'<circle cx="{bx:.1f}" cy="{by:.1f}" r="15" fill="var(--k-sim)" stroke="var(--bg)" stroke-width="2"/>')
    o.append(f'<circle cx="{px}" cy="{py}" r="4" fill="var(--fg)"/>')
    lab = 'font-family="STIX Two Math,Georgia,serif" font-style="italic" font-size="14"'
    o.append(f'<text x="{bx+8:.1f}" y="{by+sc(mg)+4:.1f}" fill="var(--s6)" {lab}>m<tspan font-style="italic">g</tspan></text>')
    o.append(f'<text x="{(px+bx)/2-12:.1f}" y="{(py+by)/2-30:.1f}" text-anchor="end" fill="var(--fg2)" {lab}>L = 1,20 m</text>')
    o.append(f'<text x="{bx-ux*sc(Tm)-14:.1f}" y="{by-uy*sc(Tm)+14:.1f}" fill="var(--s0)" {lab}>T</text>')
    o.append(f'<text x="{bx+tx_*v*120+8:.1f}" y="{by+ty_*v*120+4:.1f}" fill="var(--s2)" {lab}>v</text>')
    o.append("</svg>")
    return "".join(o), th, v, Tm


def theta_plot():
    L, th0, w = 1.2, 15, math.sqrt(G / 1.2)
    W, H = 220, 110
    l, r, t, b = 28, 8, 10, 18
    X = lambda s: l + s / 5.0 * (W - l - r)
    Y = lambda a: t + (H - t - b) / 2 - a / 18 * (H - t - b) / 2
    pts = "L".join(f"{X(i*0.05):.1f} {Y(th0*math.cos(w*i*0.05)):.1f}" for i in range(101))
    tx = 'font-family="Geist Mono,monospace" font-size="9.5" fill="var(--fg2)"'
    cur = 1.25
    return (f'<svg viewBox="0 0 {W} {H}" width="100%" style="display:block"><line x1="{l}" x2="{W-r}" y1="{Y(0):.1f}" y2="{Y(0):.1f}" stroke="var(--fg2)" stroke-width="1"/>'
            f'<line x1="{l}" x2="{l}" y1="{t}" y2="{H-b}" stroke="var(--fg2)" stroke-width="1"/>'
            f'<path d="M{pts}" fill="none" stroke="var(--s1)" stroke-width="2"/>'
            f'<line x1="{X(cur):.1f}" x2="{X(cur):.1f}" y1="{t}" y2="{H-b}" stroke="var(--accent)" stroke-dasharray="3 3"/>'
            f'<circle cx="{X(cur):.1f}" cy="{Y(th0*math.cos(w*cur)):.1f}" r="3.5" fill="var(--accent)"/>'
            f'<text x="{l-4}" y="{Y(15)+3:.1f}" text-anchor="end" {tx}>15°</text><text x="{l-4}" y="{Y(-15)+3:.1f}" text-anchor="end" {tx}>−15°</text>'
            f'<text x="{X(0):.1f}" y="{H-4}" {tx}>0</text><text x="{X(5):.1f}" y="{H-4}" text-anchor="end" {tx}>5 s</text>'
            f'<text x="{W-r}" y="{t+4}" text-anchor="end" {tx}>θ(t)</text></svg>')
