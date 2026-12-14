//! Pagina «Launcher»: il modulo `ToolGrid` con 32 strumenti finti in 8 categorie (dati del mockup `strumenti.html`).
//! I preferiti li tiene la pagina (l'app, in un'app vera): la stella chiama `on_toggle_favorite` e la pagina li rimanda.

use kosmos::prelude::*;

/// Il lessico «strumento» del launcher di Athena sopra i testi neutri di `ToolGridLabels` (l'app lo mette con `set_labels`).
pub fn tool_lexicon() -> Labels {
    let mut l = Labels::italian();
    l.tool_grid = ToolGridLabels {
        search: "Cerca uno strumento".into(),
        add_more: "Aggiungi un altro strumento".into(),
        empty_category: "Nessuno strumento in questa categoria".into(),
        ..l.tool_grid
    };
    l
}

pub struct LauncherPage {
    grid: Entity<ToolGrid>,
    opened: Option<SharedString>,
    /// Catalogo con lo strumento in più: «Aggiorna catalogo» lo passa a `ToolGrid::set_tools` senza perdere ricerca e filtro.
    extra: bool,
}

const CATEGORIE: [(&str, &str, &str, &str); 8] = [
    ("calcolo", "Calcolo", "sigma", "derivate, integrali, limiti, serie"),
    ("algebra", "Algebra", "variable", "equazioni e disequazioni"),
    ("analisi", "Analisi", "chart-line", "studio di funzione, più variabili"),
    ("lineare", "Algebra lineare", "grid-3x3", "matrici, vettori, spazi"),
    ("geometria", "Geometria", "triangle", "figure, trasformazioni, curve"),
    ("fisica", "Fisica", "atom", "formule, unità, incertezze"),
    ("simulazioni", "Simulazioni", "play", "moto, circuiti, campi"),
    ("dati", "Dati", "chart-bar", "statistica e regressione"),
];

/// (id, categoria, icona, nome, descrizione, esempio)
const STRUMENTI: [(&str, &str, &str, &str, &str, &str); 32] = [
    ("derivata", "calcolo", "sigma", "Derivate", "Deriva una funzione e mostra la regola usata a ogni passo.", "d/dx (x^2 · sin x)"),
    ("integrale", "calcolo", "chart-area", "Integrali", "Calcola integrali indefiniti e definiti, con il metodo scelto.", "∫ x · e^x dx"),
    ("limite", "calcolo", "arrow-right-to-line", "Limiti", "Calcola un limite, anche per x → ∞, e dice quando non esiste.", "lim x→0 (sin x)/x"),
    ("taylor", "calcolo", "superscript", "Polinomio di Taylor", "Sviluppa fino all'ordine voluto e dà il resto di Lagrange.", "e^x, x₀ = 0, n = 4"),
    ("edo", "calcolo", "waves-horizontal", "Equazioni differenziali", "Risolve EDO e problemi di Cauchy, con la soluzione tracciata.", "y' + 2y = e^(-x)"),
    ("disequazioni", "algebra", "chevrons-left-right", "Disequazioni", "Risolve e mostra gli intervalli sull'asse.", "x^2 - 4 > 0"),
    ("equazioni", "algebra", "equal", "Equazioni", "Trova le soluzioni reali e complesse, con i passaggi.", "x^3 - 6x^2 + 11x - 6 = 0"),
    ("sistemi", "algebra", "braces", "Sistemi", "Risolve sistemi lineari e non lineari, anche di disequazioni.", "x + y = 3, x·y = 2"),
    ("semplifica", "algebra", "wand-sparkles", "Semplifica e fattorizza", "Riduce un'espressione e la scompone in fattori.", "(x^2 - 1)/(x - 1)"),
    ("studio", "analisi", "chart-line", "Studio di funzione", "Dominio, simmetrie, asintoti, estremi e grafico.", "f(x) = x·e^(-x²)"),
    ("piuvariabili", "analisi", "mountain", "Funzioni di più variabili", "Gradiente, hessiana e punti critici con la superficie 3D.", "f(x,y) = x² - y² + xy"),
    ("vincolati", "analisi", "lock", "Estremi vincolati", "Moltiplicatori di Lagrange, con le curve di livello.", "max xy su x² + y² = 1"),
    ("continuita", "analisi", "activity", "Continuità e derivabilità", "Controlla i punti di rottura di una funzione definita a tratti.", "|x| · sin(1/x)"),
    ("gauss", "lineare", "rows-3", "Sistema lineare", "Gauss e Rouché-Capelli: soluzione unica, infinite o nessuna.", "2x + y - z = 1, x - y + 3z = 4"),
    ("matrici", "lineare", "grid-3x3", "Calcolo con le matrici", "Prodotto, inversa, determinante e rango passo per passo.", "[[1,2],[3,4]]^-1"),
    ("autovalori", "lineare", "scan-line", "Autovalori e autovettori", "Diagonalizza o porta in forma di Jordan, con la verifica.", "[[2,1],[0,3]]"),
    ("vettori", "lineare", "move-up-right", "Vettori e prodotti", "Prodotto scalare, vettoriale, misto, proiezioni.", "(1,2,3) × (0,1,-1)"),
    ("coniche", "geometria", "circle", "Coniche", "Riconosce la conica, ne dà gli elementi e la disegna.", "x² + 4y² - 2x = 3"),
    ("curve", "geometria", "spline", "Curve e superfici", "Curve parametriche, lunghezza, curvatura, scena 3D.", "(cos t, sin t, t/4)"),
    ("trasformazioni", "geometria", "rotate-3d", "Trasformazioni del piano", "Rotazioni, simmetrie e omotetie su una figura.", "rotazione 60° attorno a (1,0)"),
    ("piani", "geometria", "box", "Rette e piani nello spazio", "Posizioni reciproche, distanze e intersezioni.", "piano x + y - z = 2"),
    ("formule", "fisica", "square-function", "Formule fisiche", "Inverte una formula e risolve per qualsiasi grandezza.", "v² = v₀² + 2a·Δx"),
    ("unita", "fisica", "ruler", "Unità e dimensioni", "Converte e controlla la coerenza dimensionale.", "9,81 m/s² → km/h²"),
    ("incertezze", "fisica", "diff", "Incertezze", "Propaga l'errore di misura fino al risultato.", "T = 2π√(L/g), L = 1,20 ± 0,01 m"),
    ("forze", "fisica", "move-diagonal", "Forze e dinamica", "Diagramma delle forze e risultante su piano inclinato.", "m = 3 kg, θ = 30°, μ = 0,2"),
    ("moto", "simulazioni", "play", "Moto e cinematica", "Simula un moto e traccia posizione, velocità e accelerazione.", "proiettile v₀ = 20 m/s, 45°"),
    ("oscillatore", "simulazioni", "audio-waveform", "Oscillatori e pendolo", "Oscillazioni smorzate e forzate, con lo spazio delle fasi.", "m = 0,5, k = 20, c = 0,4"),
    ("circuiti", "simulazioni", "cpu", "Circuiti", "Reti di resistori, condensatori e induttori.", "R = 100 Ω, C = 10 µF"),
    ("urti", "simulazioni", "circle-dot", "Urti", "Urti elastici e anelastici fra due corpi, prima e dopo.", "m₁ = 2 kg a 3 m/s, m₂ = 1 kg"),
    ("statistica", "dati", "chart-bar", "Statistica descrittiva", "Media, deviazione standard, quartili e istogramma.", "12, 15, 11, 18, 14, 16"),
    ("regressione", "dati", "trending-up", "Regressione", "Interpola i punti con una retta o una curva e dà il residuo.", "(1, 2,1), (2, 3,9), (3, 6,2)"),
    ("probabilita", "dati", "dices", "Distribuzioni di probabilità", "Binomiale, normale, Poisson: valori e area sotto la curva.", "P(X ≤ 3), X ~ Bin(10; 0,4)"),
];

fn ids(v: &[&str]) -> Vec<SharedString> {
    v.iter().map(|s| SharedString::from(s.to_string())).collect()
}

fn catalogo(extra: bool) -> (Vec<ToolEntry>, Vec<ToolCategory>) {
    let cats = CATEGORIE.iter().map(|&(id, nome, ico, desc)| ToolCategory::new(id, nome, IconSource::lucide(ico)).description(desc)).collect();
    let tools = STRUMENTI
        .iter()
        .map(|&(id, cat, ico, nome, sum, es)| ToolEntry::new(id, nome, cat, IconSource::lucide(ico)).summary(sum).example(es))
        .chain(extra.then(|| ToolEntry::new("serie", "Serie numeriche", "calcolo", IconSource::lucide("sigma")).summary("Convergenza e somma di una serie.").example("Σ 1/n²")))
        .collect();
    (tools, cats)
}

impl LauncherPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (tools, cats) = catalogo(false);
        let grid = cx.new(|cx| ToolGrid::new("vetrina-launcher", tools, cats, window, cx).show_empty_favorites(true).hints([("↑↓".into(), "per muoverti".into()), ("↵".into(), "per aprire".into()), ("/".into(), "per cercare".into())]));
        let (this, weak) = (cx.entity().downgrade(), grid.downgrade());
        grid.update(cx, |g, cx| {
            g.set_recents(ids(&["disequazioni", "derivata", "moto", "matrici"]), cx);
            // Nessun preferito: la sezione c'è lo stesso grazie a `show_empty_favorites(true)` (slot tratteggiato); senza, sparirebbe.
            g.set_favorites(Vec::new(), cx);
            g.on_open(move |id, _, cx| {
                let id = id.clone();
                this.update(cx, |p, cx| {
                    p.opened = Some(id);
                    cx.notify();
                })
                .ok();
            });
            g.on_toggle_favorite(move |id, _, cx| {
                let id = id.clone();
                weak.update(cx, |g, cx| {
                    let mut fav = g.favorites().to_vec();
                    match fav.iter().position(|f| *f == id) {
                        Some(i) => drop(fav.remove(i)),
                        None => fav.push(id),
                    }
                    g.set_favorites(fav, cx);
                })
                .ok();
            });
        });
        Self { grid, opened: None, extra: false }
    }
}

impl Render for LauncherPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let aggiorna = Button::new("aggiorna-catalogo", if self.extra { "Togli «Serie numeriche»" } else { "Aggiungi «Serie numeriche»" }).on_click(move |_, _, cx| {
            this.update(cx, |p, cx| {
                p.extra = !p.extra;
                let (tools, cats) = catalogo(p.extra);
                p.grid.update(cx, |g, cx| g.set_tools(tools, cats, cx));
                cx.notify();
            })
        });
        let aperto = self.opened.as_ref().map_or("nessuno strumento aperto".to_string(), |id| format!("aperto: {id}"));
        Page::new("Strumenti")
            .eyebrow("Modulo")
            .subtitle(format!("Launcher con ricerca sfocata, filtri, Recenti e Preferiti, frecce e Invio · {aperto}"))
            .action(aggiorna)
            .child(self.grid.clone())
    }
}
