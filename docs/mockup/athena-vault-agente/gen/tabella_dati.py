"""VA-03: numeri della tavola «tabella calcolata», calcolati e verificati (SymPy come stand-in del motore Mathesis).
Stessi dati delle tavole del vault: v0 = 20 m/s, θ = 45°, g = 9,81 m/s² (athena-vault/gen/t5_data.py)."""
import math
import sympy as sp

V0, TH_DEG, G = 20.0, 45.0, 9.81
TH = math.radians(TH_DEG)
VX = V0 * math.cos(TH)
VY = V0 * math.sin(TH)
T = 2 * VY / G
R = VX * T
H = VY ** 2 / (2 * G)
KMH = V0 * 3.6
assert abs(R - V0 ** 2 * math.sin(2 * TH) / G) < 1e-9  # verifica(R = v0^2*sin(2θ)/g)

x, y, v0, th, g = sp.symbols("x y v0 theta g", positive=True)
traj = sp.Eq(y, x * sp.tan(th) - g * x ** 2 / (2 * v0 ** 2 * sp.cos(th) ** 2))

def yx(xv):
    return xv * math.tan(TH) - G * xv ** 2 / (2 * V0 ** 2 * math.cos(TH) ** 2)

TABULA = [(R * i / 6, yx(R * i / 6)) for i in range(7)]

# inverse(eq-traiettoria): isolamento simbolico, poi controllo numerico sul punto (x = R/3, y = y(R/3))
pt = {x: R / 3, y: yx(R / 3), v0: V0, th: TH, g: G}
INV = {}
for s in (g, v0, x, th):
    sols = sp.solve(traj, s)
    ok = []
    for e in sols:
        val = complex(e.subs({k: v for k, v in pt.items() if k != s}).evalf())
        good = abs(val.imag) < 1e-9 and abs(val.real - pt[s]) < 1e-6 * max(1, abs(pt[s]))
        ok.append((sp.simplify(e), good, val.real))
    INV[str(s)] = ok

# ciclo d'esempio e valori dello stato «errore»
FMT = lambda v, d=3: f"{v:.{d}f}".replace(".", ",")

if __name__ == "__main__":
    print("vx", FMT(VX), "vy", FMT(VY), "T", FMT(T), "R", FMT(R), "H", FMT(H), "km/h", FMT(KMH, 1))
    for xv, yv in TABULA:
        print("tabula", FMT(xv), FMT(yv))
    for k, v in INV.items():
        for e, ok, val in v:
            print("inv", k, "=", e, "verificata" if ok else f"diversa ({val:.4f})")
    # formulario: gittata θ = ½ arcsin(Rg/v0²) dà un solo ramo: sul punto θ = 60° il controllo fallisce
    th60 = math.radians(60); R60 = V0 ** 2 * math.sin(2 * th60) / G
    back = 0.5 * math.asin(R60 * G / V0 ** 2)
    print("gittata θ=60°: R", FMT(R60), "θ dall'inversa", FMT(math.degrees(back), 1), "°  → ramo mancante π/2 − θ")
    print("pendolo T", FMT(2 * math.pi * math.sqrt(1.2 / G)))
