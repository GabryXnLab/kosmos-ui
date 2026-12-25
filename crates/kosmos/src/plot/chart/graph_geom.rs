//! Geometria pura di `GraphMap` (nessun GPUI): rango dei nodi, ordine nel livello e curve degli archi.
//! Stessi input, stesse posizioni; un ciclo non manda in loop (l'arco all'indietro si disegna comunque).

/// Altezza di un nodo.
pub const NODE_H: f32 = 44.;
/// Passo verticale fra due nodi dello stesso livello (altezza del nodo più il respiro).
pub const ROW: f32 = 62.;
/// Larghezza massima e minima di un nodo; fra un livello e il successivo restano almeno `GAP_MIN` px.
pub const NODE_W_MAX: f32 = 132.;
pub const NODE_W_MIN: f32 = 108.;
pub const GAP_MIN: f32 = 16.;
/// Tetto della larghezza di un nodo quando l'etichetta più lunga ne chiede di più; stima del testo: `CHAR_W` px per carattere
/// più il respiro orizzontale del nodo (padding e bordo).
pub const NODE_W_CAP: f32 = 200.;
const CHAR_W: f32 = 6.8;
/// Altezza di una riga d'etichetta; una seconda riga alza nodo e passo verticale di tanto.
pub const LINE_H: f32 = 15.;
/// Righe al più per l'etichetta: oltre la seconda c'è l'ellissi.
pub const MAX_LABEL_LINES: usize = 2;
const NODE_PAD_X: f32 = 24.;
/// Larghezza sotto la quale il grafo non si stringe oltre e scorre in orizzontale.
pub const MIN_WIDTH: f32 = 620.;
/// Respiro attorno al disegno, per non tagliare i bordi dei nodi e le punte.
pub const PAD: f32 = 2.;
/// Punta di freccia: lunghezza e semilarghezza.
const HEAD_LEN: f32 = 7.;
const HEAD_HALF: f32 = 3.6;
/// Quanto si alza l'ansa di un arco all'indietro (px).
const BACK_BOW: f32 = 80.;
/// Segmenti con cui si spezzetta una curva.
const STEPS: usize = 14;
/// Passate di baricentro (una discendente e una ascendente ciascuna).
const SWEEPS: usize = 2;

/// Rango, posto nel livello e archi normalizzati.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Layout {
    /// Livello di ogni nodo (cammino più lungo dai nodi senza predecessori, ignorando gli archi all'indietro).
    pub rank: Vec<usize>,
    /// Posizione del nodo nel suo livello, dall'alto.
    pub slot: Vec<usize>,
    /// Posti per livello, nodi virtuali compresi.
    pub per_rank: Vec<usize>,
    /// Archi `(da, a)` senza cappi, duplicati né indici fuori intervallo, in ordine.
    pub edges: Vec<(usize, usize)>,
    /// Per arco: `(livello, posto)` dei nodi virtuali che attraversa (vuoto se non salta livelli o va all'indietro).
    pub via: Vec<Vec<(usize, usize)>>,
}

impl Layout {
    pub fn ranks(&self) -> usize {
        self.per_rank.len()
    }

    /// Altezza del disegno: il livello più popoloso decide.
    pub fn height(&self) -> f32 {
        self.per_rank.iter().copied().max().unwrap_or(0) as f32 * ROW - (ROW - NODE_H) + 2. * PAD
    }

    /// Larghezza sotto la quale il grafo scorre: quella data, ma non meno di quanto servono i livelli.
    pub fn min_width(&self, floor: f32) -> f32 {
        let r = self.ranks() as f32;
        floor.max(r * NODE_W_MIN + (r - 1.).max(0.) * GAP_MIN)
    }
}

/// Posizione normalizzata (0..1) del nodo nel suo livello.
fn frac(slot: usize, count: usize) -> f32 {
    (slot as f32 + 0.5) / count as f32
}

/// Archi validi e unici; l'ordine è quello lessicografico, quindi indipendente da come il chiamante li ha elencati.
fn normalize(n: usize, edges: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut v: Vec<_> = edges.iter().copied().filter(|&(a, b)| a != b && a < n && b < n).collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// Visita in profondità (iterativa, nodi e vicini in ordine d'indice): restituisce l'ordine di fine visita e marca gli archi
/// all'indietro (verso un nodo ancora sulla pila), che il ranking ignora.
fn dfs(n: usize, out: &[Vec<usize>]) -> (Vec<usize>, Vec<Vec<usize>>) {
    let (mut state, mut post) = (vec![0u8; n], Vec::with_capacity(n));
    let mut dag = vec![Vec::new(); n];
    for root in 0..n {
        if state[root] != 0 {
            continue;
        }
        state[root] = 1;
        let mut stack = vec![(root, 0usize)];
        while let Some(&mut (v, ref mut i)) = stack.last_mut() {
            if let Some(&w) = out[v].get(*i) {
                *i += 1;
                match state[w] {
                    0 => {
                        dag[v].push(w);
                        state[w] = 1;
                        stack.push((w, 0));
                    }
                    2 => dag[v].push(w),
                    _ => {} // all'indietro
                }
            } else {
                state[v] = 2;
                post.push(v);
                stack.pop();
            }
        }
    }
    (post, dag)
}

/// Disposizione di `n` nodi con gli archi `(da, a)` (un indice per nodo).
///
/// Un arco che salta dei livelli passa per un nodo virtuale in ognuno: partecipa all'ordine come un nodo vero (così non
/// attraversa i nodi veri) e `Layout::via` ne ricorda il posto.
pub fn layout(n: usize, edges: &[(usize, usize)]) -> Layout {
    let edges = normalize(n, edges);
    let mut out = vec![Vec::new(); n];
    for &(a, b) in &edges {
        out[a].push(b);
    }
    let (post, dag) = dfs(n, &out);
    let mut rank = vec![0usize; n];
    for &v in post.iter().rev() {
        for &w in &dag[v] {
            rank[w] = rank[w].max(rank[v] + 1);
        }
    }
    let ranks = rank.iter().copied().max().map_or(0, |m| m + 1);
    // Grafo esteso: i nodi veri `0..n`, poi i virtuali; `chain[(a, b)]` = virtuali dell'arco lungo a→b.
    let (mut rank_x, mut succ, mut chains) = (rank.clone(), vec![Vec::new(); n], Vec::new());
    for a in 0..n {
        for &b in &dag[a] {
            let mut prev = a;
            let mut chain = Vec::new();
            for r in rank[a] + 1..rank[b] {
                let v = rank_x.len();
                rank_x.push(r);
                succ.push(Vec::new());
                succ[prev].push(v);
                chain.push(v);
                prev = v;
            }
            succ[prev].push(b);
            chains.push(((a, b), chain));
        }
    }
    let m = rank_x.len();
    let mut levels: Vec<Vec<usize>> = vec![Vec::new(); ranks];
    for v in 0..m {
        levels[rank_x[v]].push(v);
    }
    let mut pred = vec![Vec::new(); m];
    for (a, outs) in succ.iter().enumerate() {
        for &b in outs {
            pred[b].push(a);
        }
    }
    let mut pos: Vec<f32> = vec![0.; m];
    let settle = |l: &[usize], pos: &mut [f32]| {
        for (s, &v) in l.iter().enumerate() {
            pos[v] = frac(s, l.len());
        }
    };
    levels.iter().for_each(|l| settle(l, &mut pos));
    // Baricentro: ogni nodo va alla media delle posizioni dei vicini sul lato già ordinato; chi non ne ha resta dov'è.
    let reorder = |r: usize, nb: &[Vec<usize>], levels: &mut [Vec<usize>], pos: &mut [f32]| {
        let key = |v: usize| if nb[v].is_empty() { pos[v] } else { nb[v].iter().map(|&u| pos[u]).sum::<f32>() / nb[v].len() as f32 };
        let mut keyed: Vec<(f32, usize, usize)> = levels[r].iter().enumerate().map(|(s, &v)| (key(v), s, v)).collect();
        keyed.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        levels[r] = keyed.into_iter().map(|(_, _, v)| v).collect();
        settle(&levels[r], pos);
    };
    for _ in 0..SWEEPS {
        for r in 1..ranks {
            reorder(r, &pred, &mut levels, &mut pos);
        }
        for r in (0..ranks.saturating_sub(1)).rev() {
            reorder(r, &succ, &mut levels, &mut pos);
        }
    }
    let mut slot = vec![0usize; m];
    for l in &levels {
        for (s, &v) in l.iter().enumerate() {
            slot[v] = s;
        }
    }
    let chains: std::collections::HashMap<(usize, usize), Vec<usize>> = chains.into_iter().collect();
    let via = edges
        .iter()
        .map(|e| chains.get(e).map_or_else(Vec::new, |c| c.iter().map(|&v| (rank_x[v], slot[v])).collect()))
        .collect();
    slot.truncate(n);
    Layout { rank, slot, per_rank: levels.iter().map(Vec::len).collect(), edges, via }
}

/// Incroci fra archi di livelli consecutivi (indicatore di qualità dell'ordine; nei test).
pub fn crossings(l: &Layout) -> usize {
    let span: Vec<_> = l.edges.iter().filter(|&&(a, b)| l.rank[b] == l.rank[a] + 1).collect();
    let mut n = 0;
    for (i, &&(a, b)) in span.iter().enumerate() {
        for &&(c, d) in &span[i + 1..] {
            let (da, db) = (l.slot[a] as isize - l.slot[c] as isize, l.slot[b] as isize - l.slot[d] as isize);
            if l.rank[a] == l.rank[c] && da * db < 0 {
                n += 1;
            }
        }
    }
    n
}

/// Rettangolo di un nodo, relativo all'angolo in alto a sinistra del disegno.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Arco già in pixel: spezzata del corpo e triangolo della punta.
#[derive(Clone, Debug, PartialEq)]
pub struct Curve {
    pub from: usize,
    pub to: usize,
    pub pts: Vec<(f32, f32)>,
    pub head: [(f32, f32); 3],
}

/// Posizioni in pixel per una data larghezza.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Frame {
    /// Altezza del disegno con i nodi alti `label_lines` righe.
    pub height: f32,
    /// Righe dell'etichetta (1 o 2), uguali per tutti i nodi: decide l'etichetta più lunga.
    pub label_lines: usize,
    pub nodes: Vec<Rect>,
    pub curves: Vec<Curve>,
}

/// Rettangoli e curve per un disegno largo `width` px. I nodi occupano la larghezza `NODE_W_MIN..=NODE_W_MAX` che i livelli
/// permettono; lo spazio che avanza allarga i vuoti fra un livello e l'altro. Dentro un livello i nodi si distribuiscono su
/// tutta l'altezza.
pub fn frame(l: &Layout, width: f32) -> Frame {
    frame_with(l, width, NODE_W_MAX, 0)
}

/// Larghezza che chiede il nodo con l'etichetta più lunga di `longest_chars` caratteri: `NODE_W_MAX..=NODE_W_CAP`.
pub fn preferred_node_w(longest_chars: usize) -> f32 {
    (longest_chars as f32 * CHAR_W + NODE_PAD_X).clamp(NODE_W_MAX, NODE_W_CAP)
}

/// Righe che servono a un'etichetta di `chars` caratteri in un nodo largo `node_w` (stima per carattere come `preferred_node_w`):
/// una se ci sta, altrimenti due (`MAX_LABEL_LINES`; oltre, ellissi).
pub fn label_lines(chars: usize, node_w: f32) -> usize {
    let per_line = ((node_w - NODE_PAD_X) / CHAR_W).floor().max(1.) as usize;
    chars.div_ceil(per_line).clamp(1, MAX_LABEL_LINES)
}

/// Altezza del disegno con `lines` righe d'etichetta: ogni riga oltre la prima alza nodo e passo di `LINE_H`.
pub fn height_for(l: &Layout, lines: usize) -> f32 {
    l.height() + (lines.max(1) - 1) as f32 * LINE_H * l.per_rank.iter().copied().max().unwrap_or(0) as f32
}

/// Come `frame`, con la larghezza massima del nodo `pref` (`preferred_node_w`) invece di `NODE_W_MAX`;
/// `longest` = caratteri dell'etichetta più lunga, da cui le righe d'etichetta e l'altezza dei nodi.
pub fn frame_with(l: &Layout, width: f32, pref: f32, longest: usize) -> Frame {
    let r = l.ranks();
    if r == 0 {
        return Frame::default();
    }
    let inner = (width - 2. * PAD).max(1.);
    let node_w = ((inner - (r as f32 - 1.) * GAP_MIN) / r as f32).clamp(NODE_W_MIN, pref.clamp(NODE_W_MIN, NODE_W_CAP));
    let pitch = if r > 1 { ((inner - node_w) / (r as f32 - 1.)).max(node_w + 1.) } else { 0. };
    let x0 = if r > 1 { PAD } else { PAD + (inner - node_w) * 0.5 };
    let label_lines = label_lines(longest, node_w);
    let node_h = NODE_H + (label_lines - 1) as f32 * LINE_H;
    let height = height_for(l, label_lines);
    let span = height - 2. * PAD;
    let nodes: Vec<Rect> = (0..l.rank.len())
        .map(|v| {
            let (rk, count) = (l.rank[v], l.per_rank[l.rank[v]]);
            Rect { x: x0 + rk as f32 * pitch, y: PAD + frac(l.slot[v], count) * span - node_h * 0.5, w: node_w, h: node_h }
        })
        .collect();
    let curves = l
        .edges
        .iter()
        .zip(&l.via)
        .map(|(&(a, b), via)| {
            let mid: Vec<(f32, f32)> = via.iter().map(|&(rk, sl)| (x0 + rk as f32 * pitch, PAD + frac(sl, l.per_rank[rk]) * span)).collect();
            curve(a, b, nodes[a], nodes[b], &mid, height)
        })
        .collect();
    Frame { height, label_lines, nodes, curves }
}

/// Tratto morbido (curva di Bézier con tangenti orizzontali, come il mockup) da `a` a `b`, campionato in `pts` senza `a`.
fn s_curve(a: (f32, f32), b: (f32, f32), bow: f32, pts: &mut Vec<(f32, f32)>) {
    let dx = b.0 - a.0;
    let k = if dx >= 0. { dx * 0.5 } else { 28. + dx.abs() * 0.25 };
    let off = if dx >= 0. { 0. } else { bow };
    let (c0, c1) = ((a.0 + k, a.1 + off), (b.0 - k, b.1 + off));
    for i in 1..=STEPS {
        let t = i as f32 / STEPS as f32;
        let u = 1. - t;
        let w = [u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t];
        pts.push((w[0] * a.0 + w[1] * c0.0 + w[2] * c1.0 + w[3] * b.0, w[0] * a.1 + w[1] * c0.1 + w[2] * c1.1 + w[3] * b.1));
    }
}

/// Curva da `a` a `b`; `mid` = `(x sinistra del livello, y)` di ogni nodo virtuale attraversato: ci passa in orizzontale,
/// per tutta la larghezza di un nodo, dove nessun nodo vero può stare.
fn curve(from: usize, to: usize, a: Rect, b: Rect, mid: &[(f32, f32)], height: f32) -> Curve {
    let start = (a.x + a.w, a.y + a.h * 0.5);
    let end = (b.x - 1., b.y + b.h * 0.5);
    let mut pts = vec![start];
    let mut at = start;
    for &(xl, y) in mid {
        s_curve(at, (xl, y), 0., &mut pts);
        pts.push((xl + a.w, y));
        at = (xl + a.w, y);
    }
    // Un arco all'indietro fa un'ansa dal lato dove c'è più spazio, per non sovrapporsi a quelli in avanti.
    let bow = if (start.1 + end.1) * 0.5 < height * 0.5 { BACK_BOW } else { -BACK_BOW };
    s_curve(at, end, bow, &mut pts);
    let head = [(end.0 + 1., end.1), (end.0 + 1. - HEAD_LEN, end.1 - HEAD_HALF), (end.0 + 1. - HEAD_LEN, end.1 + HEAD_HALF)];
    Curve { from, to, pts, head }
}

/// Spessore del bordo di un nodo: l'anello della selezione è il più marcato, poi il mouse sopra, poi il riposo.
pub fn border_width(hot: bool, picked: bool) -> f32 {
    if picked { 3. } else if hot { 2. } else { 1. }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_ring_is_the_thickest() {
        assert!(border_width(false, true) > border_width(true, false));
        assert!(border_width(true, false) > border_width(false, false));
        assert_eq!(border_width(true, true), border_width(false, true));
    }

    #[test]
    fn chain_has_one_node_per_rank() {
        let l = layout(4, &[(0, 1), (1, 2), (2, 3)]);
        assert_eq!(l.rank, vec![0, 1, 2, 3]);
        assert_eq!(l.per_rank, vec![1; 4]);
        assert!(l.slot.iter().all(|&s| s == 0));
    }

    #[test]
    fn diamond_ranks_by_longest_path_and_is_deterministic() {
        // 0 -> 1 -> 3, 0 -> 2 -> 3, 0 -> 3 (scorciatoia): 3 resta al rango 2.
        let l = layout(4, &[(0, 1), (0, 2), (1, 3), (2, 3), (0, 3)]);
        assert_eq!(l.rank, vec![0, 1, 1, 2]);
        assert_eq!(l.per_rank, vec![1, 3, 1], "i posti del livello 1 includono il nodo virtuale della scorciatoia 0→3");
        assert_eq!(l, layout(4, &[(0, 3), (2, 3), (1, 3), (0, 2), (0, 1)]), "l'ordine degli archi non conta");
        assert_eq!(crossings(&l), 0);
    }

    #[test]
    fn cycle_terminates_and_every_edge_gets_a_curve() {
        let l = layout(3, &[(0, 1), (1, 2), (2, 0)]);
        assert_eq!(l.rank, vec![0, 1, 2], "l'arco 2→0 è quello all'indietro");
        let f = frame(&l, 800.);
        assert_eq!(f.curves.len(), 3);
        let back = f.curves.iter().find(|c| (c.from, c.to) == (2, 0)).unwrap();
        assert!(back.pts.iter().chain(&back.head).all(|p| p.0.is_finite() && p.1.is_finite()));
        // Cappio e autociclo: ignorati, non mandano in loop.
        let l = layout(2, &[(0, 0), (0, 1), (1, 0), (0, 1), (5, 0)]);
        assert_eq!(l.edges, vec![(0, 1), (1, 0)]);
        assert_eq!(l.rank, vec![0, 1]);
    }

    #[test]
    fn a_long_edge_goes_around_the_nodes_of_the_levels_it_skips() {
        // 0→1→2 e 0→2: l'arco lungo ha un nodo virtuale al livello 1, accanto al nodo vero.
        let l = layout(3, &[(0, 1), (1, 2), (0, 2)]);
        assert_eq!((l.rank.clone(), l.per_rank.clone()), (vec![0, 1, 2], vec![1, 2, 1]));
        let e = l.edges.iter().position(|&e| e == (0, 2)).unwrap();
        assert_eq!(l.via[e].len(), 1);
        let f = frame(&l, 800.);
        let (n1, curve) = (f.nodes[1], &f.curves[e]);
        let inside: Vec<_> = curve.pts.iter().filter(|p| p.0 >= n1.x - 0.01 && p.0 <= n1.x + n1.w + 0.01).collect();
        assert!(inside.len() >= 2, "l'arco passa per la colonna del livello 1");
        assert!(inside.iter().all(|p| p.1 < n1.y || p.1 > n1.y + n1.h), "l'arco attraversa il nodo");
        assert!(l.via.iter().enumerate().all(|(i, v)| i == e || v.is_empty()));
    }

    #[test]
    fn isolated_node_sits_at_rank_zero() {
        let l = layout(3, &[(0, 1)]);
        assert_eq!((l.rank[2], l.per_rank.clone()), (0, vec![2, 1]));
        let f = frame(&layout(1, &[]), 700.);
        assert_eq!(f.nodes.len(), 1);
        assert!(f.nodes[0].x > 0., "un solo livello sta al centro");
        assert_eq!(layout(0, &[]), Layout::default());
        assert!(frame(&Layout::default(), 700.).nodes.is_empty());
    }

    #[test]
    fn barycenter_removes_a_crossing() {
        // livello 0: a0, a1; livello 1: b0 (da a1), b1 (da a0): ordine iniziale incrociato.
        let l = layout(4, &[(0, 3), (1, 2)]);
        assert_eq!(crossings(&l), 0);
        assert!(l.slot[3] < l.slot[2], "b1 sale sopra b0, sotto a0 che è sopra");
    }

    #[test]
    fn forty_nodes_fit_inside_the_frame_without_overlap() {
        // Quattro nodi per livello su 10 livelli, ogni nodo ha due predecessori (i vicini del livello prima).
        let edges: Vec<_> = (4..40).flat_map(|v| [(v - 4, v), (v - 3 - (v % 4 == 3) as usize * 4, v)]).collect();
        let l = layout(40, &edges);
        assert_eq!((l.ranks(), l.height()), (10, 4. * ROW - (ROW - NODE_H) + 2. * PAD));
        for width in [MIN_WIDTH, 800., 1400.] {
            let f = frame(&l, l.min_width(width));
            for (i, a) in f.nodes.iter().enumerate() {
                assert!(a.x >= 0. && a.y >= 0. && a.y + a.h <= l.height() + 0.01, "{a:?}");
                for b in &f.nodes[i + 1..] {
                    let apart = a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
                    assert!(apart, "{a:?} e {b:?} si sovrappongono");
                }
            }
        }
        assert!(l.min_width(MIN_WIDTH) > MIN_WIDTH, "dieci livelli non stanno in 620 px");
        // Ordine stabile rispetto ai ricalcoli.
        assert_eq!(l, layout(40, &edges));
    }

    #[test]
    fn nodes_widen_gaps_with_width_up_to_the_cap() {
        let l = layout(3, &[(0, 1), (1, 2)]);
        let (a, b) = (frame(&l, 620.), frame(&l, 1200.));
        assert!(b.nodes[2].x > a.nodes[2].x && b.nodes[0].w <= NODE_W_MAX);
        assert!(b.nodes[2].x + b.nodes[2].w <= 1200.);
    }

    #[test]
    fn long_labels_widen_nodes_up_to_the_cap() {
        let l = layout(3, &[(0, 1), (1, 2)]);
        assert_eq!(preferred_node_w(5), NODE_W_MAX, "etichette corte: la larghezza di sempre");
        let wide = preferred_node_w(22);
        assert!(wide > NODE_W_MAX && wide <= NODE_W_CAP);
        assert_eq!(preferred_node_w(500), NODE_W_CAP);
        let f = frame_with(&l, 1200., wide, 22);
        assert_eq!(f.nodes[0].w, wide);
        // Con poco spazio i livelli decidono, come prima.
        assert_eq!(frame_with(&l, 400., wide, 22).nodes[0].w, frame(&l, 400.).nodes[0].w);
        assert!(f.nodes[2].x + f.nodes[2].w <= 1200.);
    }

    #[test]
    fn long_label_in_a_narrow_node_takes_two_lines_and_raises_the_frame() {
        assert_eq!(label_lines(10, NODE_W_MAX), 1);
        assert_eq!(label_lines(29, 108.), 2, "«Serie numeriche e successioni» in un nodo stretto");
        assert_eq!(label_lines(500, 108.), MAX_LABEL_LINES, "oltre la seconda riga c'è l'ellissi");
        assert_eq!(label_lines(22, preferred_node_w(22)), 1, "alla larghezza preferita sta in una riga");
        let l = layout(5, &[(0, 1), (1, 2), (2, 3), (3, 4)]);
        let (one, two) = (frame_with(&l, 760., NODE_W_CAP, 8), frame_with(&l, 760., NODE_W_CAP, 30));
        assert_eq!((one.label_lines, two.label_lines), (1, 2));
        assert_eq!(one.height, l.height());
        assert_eq!(two.nodes[0].h, NODE_H + LINE_H);
        assert!(two.height >= two.nodes[0].h + 2. * PAD, "il nodo sta nel disegno");
        let f = frame_with(&layout(6, &[(0, 1), (1, 2), (2, 3), (3, 5), (0, 4), (4, 5)]), 700., NODE_W_CAP, 29);
        assert!(f.nodes.iter().all(|n| n.y >= 0. && n.y + n.h <= f.height + 0.01));
    }

    #[test]
    fn a_single_node_and_unusable_widths_stay_finite() {
        let l = layout(1, &[]);
        for width in [0., -10., f32::NAN, f32::INFINITY] {
            let f = frame(&l, width);
            let r = f.nodes[0];
            assert!(r.w > 0. && r.h > 0. && f.height > 0., "{width}: {r:?}");
            if width.is_finite() {
                assert!(r.x.is_finite() && r.y.is_finite(), "{width}: {r:?}");
            }
        }
    }
}
