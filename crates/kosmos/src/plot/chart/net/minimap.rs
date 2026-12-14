//! Minimappa di `NetGraph` (geometria pura): il riquadro in basso a destra, la corrispondenza fra mondo e minimappa e il
//! passo di campionamento dei punti (a 10 000 nodi se ne disegnano al più `MAX_DOTS`).

pub const W: f32 = 148.;
pub const H: f32 = 104.;
pub const MARGIN: f32 = 12.;
/// Aria fra i nodi estremi e il bordo del riquadro.
const PAD: f32 = 8.;
/// Punti al più disegnati in un fotogramma.
pub const MAX_DOTS: usize = 800;

/// Riquadro `[x0, y0, x1, y1]` in px locali: angolo in basso a destra.
pub fn rect(size: [f32; 2]) -> [f32; 4] {
    [size[0] - MARGIN - W, size[1] - MARGIN - H, size[0] - MARGIN, size[1] - MARGIN]
}

pub fn contains(r: &[f32; 4], p: [f32; 2]) -> bool {
    p[0] >= r[0] && p[0] <= r[2] && p[1] >= r[1] && p[1] <= r[3]
}

/// Corrispondenza mondo ↔ riquadro: stessa scala sui due assi, centrata.
#[derive(Clone, Copy, Debug)]
pub struct Map {
    lo: [f32; 2],
    scale: f32,
    off: [f32; 2],
}

impl Map {
    pub fn new(pos: &[[f32; 2]], r: &[f32; 4]) -> Option<Self> {
        let first = pos.first()?;
        let (mut lo, mut hi) = (*first, *first);
        for p in pos {
            lo = [lo[0].min(p[0]), lo[1].min(p[1])];
            hi = [hi[0].max(p[0]), hi[1].max(p[1])];
        }
        let (w, h) = ((hi[0] - lo[0]).max(1.), (hi[1] - lo[1]).max(1.));
        let scale = ((r[2] - r[0] - 2. * PAD) / w).min((r[3] - r[1] - 2. * PAD) / h);
        let off = [r[0] + ((r[2] - r[0]) - w * scale) * 0.5, r[1] + ((r[3] - r[1]) - h * scale) * 0.5];
        Some(Self { lo, scale, off })
    }

    pub fn to_map(&self, w: [f32; 2]) -> [f32; 2] {
        [self.off[0] + (w[0] - self.lo[0]) * self.scale, self.off[1] + (w[1] - self.lo[1]) * self.scale]
    }

    pub fn to_world(&self, m: [f32; 2]) -> [f32; 2] {
        [self.lo[0] + (m[0] - self.off[0]) / self.scale, self.lo[1] + (m[1] - self.off[1]) / self.scale]
    }
}

/// Passo con cui scorrere `n` nodi per disegnarne al più `MAX_DOTS`.
pub fn stride(n: usize) -> usize {
    n.div_ceil(MAX_DOTS).max(1)
}
