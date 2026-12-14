//! Vista del mondo: zoom e traslazione. Schermo = centro + pan + mondo × zoom, in px locali al componente.

pub const ZOOM_MIN: f32 = 0.02;
pub const ZOOM_MAX: f32 = 8.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub zoom: f32,
    pub pan: [f32; 2],
}

impl Default for Camera {
    fn default() -> Self {
        Self { zoom: 1., pan: [0.; 2] }
    }
}

impl Camera {
    pub fn to_screen(&self, size: [f32; 2], w: [f32; 2]) -> [f32; 2] {
        [size[0] * 0.5 + self.pan[0] + w[0] * self.zoom, size[1] * 0.5 + self.pan[1] + w[1] * self.zoom]
    }

    pub fn to_world(&self, size: [f32; 2], s: [f32; 2]) -> [f32; 2] {
        [(s[0] - size[0] * 0.5 - self.pan[0]) / self.zoom, (s[1] - size[1] * 0.5 - self.pan[1]) / self.zoom]
    }

    /// Zoom di `factor` tenendo fermo il punto del mondo sotto `at` (px locali).
    pub fn zoom_at(&mut self, size: [f32; 2], at: [f32; 2], factor: f32) {
        let w = self.to_world(size, at);
        self.zoom = (self.zoom * factor).clamp(ZOOM_MIN, ZOOM_MAX);
        self.pan = [at[0] - size[0] * 0.5 - w[0] * self.zoom, at[1] - size[1] * 0.5 - w[1] * self.zoom];
    }

    /// Rettangolo del mondo visibile `(lo, hi)`.
    pub fn world_rect(&self, size: [f32; 2]) -> ([f32; 2], [f32; 2]) {
        (self.to_world(size, [0., 0.]), self.to_world(size, size))
    }

    /// Inquadra tutti i punti con un margine di `margin` px; senza punti, la vista di partenza.
    pub fn fit(pos: &[[f32; 2]], size: [f32; 2], margin: f32) -> Self {
        Self::fit_xy(pos, size, [margin, margin])
    }

    /// Come `fit` con margini diversi per asse: i nodi tengono l'etichetta a lato, che non deve uscire dal riquadro.
    pub fn fit_xy(pos: &[[f32; 2]], size: [f32; 2], margin: [f32; 2]) -> Self {
        let Some(first) = pos.first() else { return Self::default() };
        let (mut lo, mut hi) = (*first, *first);
        for p in pos {
            lo = [lo[0].min(p[0]), lo[1].min(p[1])];
            hi = [hi[0].max(p[0]), hi[1].max(p[1])];
        }
        let (w, h) = ((hi[0] - lo[0]).max(1.), (hi[1] - lo[1]).max(1.));
        let zoom = ((size[0] - 2. * margin[0]).max(1.) / w).min((size[1] - 2. * margin[1]).max(1.) / h).clamp(ZOOM_MIN, ZOOM_MAX);
        Self { zoom, pan: [-(lo[0] + hi[0]) * 0.5 * zoom, -(lo[1] + hi[1]) * 0.5 * zoom] }
    }
}
