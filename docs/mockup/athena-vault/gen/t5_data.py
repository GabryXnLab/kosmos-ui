"""Dati della Tavola 5: formulario «Cinematica» (formule verificate a mano) e oggetti della Vista."""
import math

G = 9.81
V0, TH = 20.0, math.radians(45)
RANGE = V0 ** 2 * math.sin(2 * TH) / G          # gittata 40,77 m
HMAX = (V0 * math.sin(TH)) ** 2 / (2 * G)       # quota massima 10,19 m
LPEND = 1.2
TPEND = 2 * math.pi * math.sqrt(LPEND / G)       # periodo 2,198 s

# nome, formula, variabili [(simboli, unità)], validità, (note, esercizi, padronanza), oggetto .eq autonomo, forme inverse [(incognita, espressione, condizione|None)]
FORMULE = [
 ("Legge oraria del moto uniformemente accelerato", "x = x_0 + v_0 t + F(1;2) a t^2",
  [("x, x_0", "m"), ("v_0", "m/s"), ("a", "m/s²"), ("t", "s")], "a = cost. · moto rettilineo", (3, 5, 86), False,
  [("a", "F(2(x - x_0 - v_0 t);t^2)", "t ≠ 0"), ("v_0", "F(x - x_0;t) - F(1;2) a t", "t ≠ 0"),
   ("x_0", "x - v_0 t - F(1;2) a t^2", None),
   ("t", "F(-v_0 +- R(v_0^2 + 2a(x - x_0));a)", "a ≠ 0 · v₀² + 2a(x − x₀) ≥ 0")]),
 ("Relazione senza tempo", "v^2 = v_0^2 + 2a(x - x_0)",
  [("v, v_0", "m/s"), ("a", "m/s²"), ("x, x_0", "m")], "a = cost. · moto rettilineo", (2, 4, 82), False,
  [("a", "F(v^2 - v_0^2;2(x - x_0))", "x ≠ x₀"), ("x", "x_0 + F(v^2 - v_0^2;2a)", "a ≠ 0"),
   ("v", "+-R(v_0^2 + 2a(x - x_0))", "v₀² + 2a(x − x₀) ≥ 0"), ("v_0", "+-R(v^2 - 2a(x - x_0))", "v² − 2a(x − x₀) ≥ 0")]),
 ("Equazione della traiettoria", "y = x tanθ - F(g x^2;2 v_0^2 cos^2θ)",
  [("x, y", "m"), ("v_0", "m/s"), ("θ", "rad"), ("g", "m/s²")], "v₀ > 0 · θ ≠ ±π/2 · attrito nullo", (2, 4, 84), True,
  [("g", "F(2 v_0^2 cos^2θ (x tanθ - y);x^2)", "x ≠ 0"), ("v_0", "F(x;cosθ) R(F(g;2(x tanθ - y)))", "x tanθ > y")]),
 ("Velocità nel moto uniformemente accelerato", "v = v_0 + a t",
  [("v, v_0", "m/s"), ("a", "m/s²"), ("t", "s")], "a = cost.", (3, 6, 90), False,
  [("v_0", "v - a t", None), ("a", "F(v - v_0;t)", "t ≠ 0"), ("t", "F(v - v_0;a)", "a ≠ 0")]),
 ("Moto rettilineo uniforme", "x = x_0 + v t",
  [("x, x_0", "m"), ("v", "m/s"), ("t", "s")], "v = cost.", (4, 7, 95), False,
  [("x_0", "x - v t", None), ("v", "F(x - x_0;t)", "t ≠ 0"), ("t", "F(x - x_0;v)", "v ≠ 0")]),
 ("Velocità media", "v_m = F(Δx;Δt)",
  [("v_m", "m/s"), ("Δx", "m"), ("Δt", "s")], "Δt ≠ 0", (3, 4, 94), False,
  [("Δx", "v_m Δt", None), ("Δt", "F(Δx;v_m)", "v_m ≠ 0")]),
 ("Velocità media nel MUA", "v_m = F(v_0 + v;2)",
  [("v_m, v_0, v", "m/s")], "a = cost.", (1, 2, 88), False,
  [("v_0", "2 v_m - v", None), ("v", "2 v_m - v_0", None)]),
 ("Caduta libera", "y = y_0 + v_0 t - F(1;2) g t^2",
  [("y, y_0", "m"), ("v_0", "m/s"), ("g", "m/s²"), ("t", "s")], "asse y verso l'alto · g = 9,81 m/s²", (2, 3, 80), False,
  [("y_0", "y - v_0 t + F(1;2) g t^2", None), ("v_0", "F(y - y_0;t) + F(1;2) g t", "t ≠ 0"),
   ("g", "F(2(y_0 + v_0 t - y);t^2)", "t ≠ 0"), ("t", "F(v_0 +- R(v_0^2 - 2g(y - y_0));g)", "g ≠ 0 · radicando ≥ 0")]),
 ("Gittata", "R = F(v_0^2 sin 2θ;g)",
  [("R", "m"), ("v_0", "m/s"), ("θ", "rad"), ("g", "m/s²")], "stessa quota di lancio · θ ∈ [0, π/2]", (2, 3, 76), False,
  [("v_0", "R(F(R g;sin 2θ))", "sin 2θ ≠ 0"), ("g", "F(v_0^2 sin 2θ;R)", "R ≠ 0"),
   ("θ", "F(1;2) arcsin F(R g;v_0^2)", "|R g| ≤ v₀² · due soluzioni: θ e π/2 − θ")]),
 ("Quota massima", "H = F(v_0^2 sin^2θ;2g)",
  [("H", "m"), ("v_0", "m/s"), ("θ", "rad"), ("g", "m/s²")], "stessa quota di lancio", (2, 3, 81), False,
  [("v_0", "F(R(2g H);sinθ)", "sinθ ≠ 0"), ("g", "F(v_0^2 sin^2θ;2H)", "H ≠ 0")]),
 ("Tempo di volo", "T = F(2 v_0 sinθ;g)",
  [("T", "s"), ("v_0", "m/s"), ("θ", "rad"), ("g", "m/s²")], "stessa quota di lancio", (2, 2, 79), False,
  [("v_0", "F(g T;2 sinθ)", "sinθ ≠ 0"), ("g", "F(2 v_0 sinθ;T)", "T ≠ 0"), ("θ", "arcsin F(g T;2 v_0)", "|g T| ≤ 2 v₀")]),
 ("Accelerazione centripeta", "a_c = F(v^2;r)",
  [("a_c", "m/s²"), ("v", "m/s"), ("r", "m")], "moto circolare uniforme · r > 0", (1, 3, 72), False,
  [("v", "R(a_c r)", "a_c r ≥ 0"), ("r", "F(v^2;a_c)", "a_c ≠ 0")]),
]
N_INV = sum(len(f[6]) for f in FORMULE)

# oggetti della Vista: chiave, tipo, titolo, tag, padronanza, ripasso, (stato ripasso: ok|warn|now), blocchi, miniatura
OGGETTI = {
 "eg": ("errori", "Segni dell'accelerazione g", "#cinematica", 38, "Oggi", "now", "2 errori aperti", "errori"),
 "pe": ("sim", "Pendolo semplice", "#oscillazioni", 65, "In scadenza", "warn", "", "pend"),
 "pi": ("esercizio", "Piano inclinato con attrito", "#dinamica", 42, "In scadenza", "warn", "", "inc"),
 "eqt": ("eq", "Equazione della traiettoria", "#cinematica", 84, "Domani", "ok", "", "eq"),
 "mp": ("nota", "Moto parabolico", "#cinematica", 78, "Domani", "ok", "1 blocco sbiadito", "nota"),
 "tr": ("grafico", "Traiettoria del proiettile", "#cinematica", 91, "Tra 5 giorni", "ok", "", "par"),
}
SCHEDE = ["eg", "pe", "pi", "eqt", "mp", "tr"]
BACHECA = [
 ("Fragile · da rivedere", "< 50%", "var(--err)", 3, [
   ("errori", "Segni dell'accelerazione g", "#cinematica", 38, "Oggi", "now", ""),
   ("esercizio", "Es. Piano inclinato con attrito", "#dinamica", 42, "In scadenza", "warn", ""),
   ("svolti", "Esercizi svolti: Moto rettilineo", "#cinematica", 47, "Domani", "ok", "")], 0),
 ("In consolidamento", "50–79%", "var(--gold)", 5, [
   ("nota", "Moto parabolico", "#cinematica", 78, "Domani", "ok", "1 blocco sbiadito"),
   ("sim", "Pendolo semplice", "#oscillazioni", 65, "In scadenza", "warn", ""),
   ("schema", "Schema: Cinematica del punto", "#cinematica", 71, "Tra 2 giorni", "ok", ""),
   ("svolti", "Esercizi svolti: Lancio dal tetto", "#cinematica", 58, "Tra 2 giorni", "ok", "")], 1),
 ("Solido per l'esame", "≥ 80%", "var(--ok)", 8, [
   ("eq", "Equazione della traiettoria", "#cinematica", 84, "Domani", "ok", ""),
   ("grafico", "Traiettoria del proiettile", "#cinematica", 91, "Tra 5 giorni", "ok", ""),
   ("formulario", "Formulario «Cinematica»", "#cinematica", 88, "Tra 4 giorni", "ok", ""),
   ("nota", "Scomposizione vettoriale", "#vettori", 92, "Tra 9 giorni", "ok", "")], 4),
]
