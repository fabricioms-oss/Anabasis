//! Grade de vizinhos montada por contagem: a ordem dentro de cada célula é sempre a do índice.

/// Lado da célula, em metros. Precisa passar do dobro do alcance de um corpo (cerca de 0,26 m)
/// mais o quanto um homem anda num passo de 30 Hz.
pub const CELULA: f32 = 1.0;

#[derive(Default)]
pub struct Grade {
    x0: f32,
    y0: f32,
    pub larg: usize,
    pub alt: usize,
    pub inicio: Vec<u32>,
    pub ordem: Vec<u32>,
    cel: Vec<u32>,
}

impl Grade {
    pub fn celula(&self, x: f32, y: f32) -> (usize, usize) {
        let gx = (((x - self.x0) / CELULA) as usize).min(self.larg - 1);
        let gy = (((y - self.y0) / CELULA) as usize).min(self.alt - 1);
        (gx, gy)
    }

    pub fn montar(&mut self, x: &[f32], y: &[f32]) {
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for i in 0..x.len() {
            x0 = x0.min(x[i]);
            y0 = y0.min(y[i]);
            x1 = x1.max(x[i]);
            y1 = y1.max(y[i]);
        }
        self.x0 = x0;
        self.y0 = y0;
        self.larg = ((x1 - x0) / CELULA) as usize + 1;
        self.alt = ((y1 - y0) / CELULA) as usize + 1;
        let nc = self.larg * self.alt;
        self.inicio.clear();
        self.inicio.resize(nc + 1, 0);
        self.cel.clear();
        for i in 0..x.len() {
            let (gx, gy) = self.celula(x[i], y[i]);
            let c = (gy * self.larg + gx) as u32;
            self.cel.push(c);
            self.inicio[c as usize + 1] += 1;
        }
        for c in 0..nc {
            self.inicio[c + 1] += self.inicio[c];
        }
        let mut pos = self.inicio.clone();
        self.ordem.clear();
        self.ordem.resize(x.len(), 0);
        for (i, &c) in self.cel.iter().enumerate() {
            self.ordem[pos[c as usize] as usize] = i as u32;
            pos[c as usize] += 1;
        }
    }

    /// Índices dos homens nas células em volta de (x, y), sempre na mesma ordem.
    pub fn vizinhos(&self, x: f32, y: f32, mut f: impl FnMut(usize)) {
        let (cx, cy) = self.celula(x, y);
        for gy in cy.saturating_sub(1)..=(cy + 1).min(self.alt - 1) {
            for gx in cx.saturating_sub(1)..=(cx + 1).min(self.larg - 1) {
                let c = gy * self.larg + gx;
                for &j in &self.ordem[self.inicio[c] as usize..self.inicio[c + 1] as usize] {
                    f(j as usize);
                }
            }
        }
    }
}
