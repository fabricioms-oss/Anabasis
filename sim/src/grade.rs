//! Grade de vizinhos montada por contagem: a ordem dentro de cada célula é sempre a do índice.

/// Lado da célula da grade principal, em metros. Precisa passar do dobro do alcance de um corpo em pé
/// (cerca de 0,26 m) mais o quanto um homem anda num passo de 30 Hz.
pub const CELULA: f32 = 1.0;

#[derive(Default)]
pub struct Grade {
    celula: f32,
    x0: f32,
    y0: f32,
    /// Comprimento em y quando o campo é periódico (0 = não é).
    periodo: f32,
    larg: usize,
    alt: usize,
    inicio: Vec<u32>,
    ordem: Vec<u32>,
    cel: Vec<u32>,
}

impl Grade {
    fn celula_de(&self, x: f32, y: f32) -> (usize, usize) {
        let gx = (((x - self.x0) / self.celula) as usize).min(self.larg - 1);
        let gy = (((y - self.y0) / self.celula) as usize).min(self.alt - 1);
        (gx, gy)
    }

    /// Monta com as posições dadas. `lista[k]` é o índice do homem k (vazio = 0..n).
    pub fn montar(&mut self, x: &[f32], y: &[f32], lista: &[u32], celula: f32, periodo: f32) {
        let n = if lista.is_empty() { x.len() } else { lista.len() };
        let idx = |k: usize| if lista.is_empty() { k } else { lista[k] as usize };
        self.celula = celula;
        self.periodo = periodo;
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for k in 0..n {
            let i = idx(k);
            x0 = x0.min(x[i]);
            y0 = y0.min(y[i]);
            x1 = x1.max(x[i]);
            y1 = y1.max(y[i]);
        }
        if n == 0 {
            (x0, y0, x1, y1) = (0.0, 0.0, 0.0, 0.0);
        }
        self.x0 = x0;
        self.larg = ((x1 - x0) / celula) as usize + 1;
        if periodo > 0.0 {
            self.y0 = 0.0;
            self.alt = (periodo / celula).ceil() as usize;
        } else {
            self.y0 = y0;
            self.alt = ((y1 - y0) / celula) as usize + 1;
        }
        let nc = self.larg * self.alt;
        self.inicio.clear();
        self.inicio.resize(nc + 1, 0);
        self.cel.clear();
        for k in 0..n {
            let i = idx(k);
            let (gx, gy) = self.celula_de(x[i], y[i]);
            let c = (gy * self.larg + gx) as u32;
            self.cel.push(c);
            self.inicio[c as usize + 1] += 1;
        }
        for c in 0..nc {
            self.inicio[c + 1] += self.inicio[c];
        }
        let mut pos = self.inicio.clone();
        self.ordem.clear();
        self.ordem.resize(n, 0);
        for (k, &c) in self.cel.iter().enumerate() {
            self.ordem[pos[c as usize] as usize] = idx(k) as u32;
            pos[c as usize] += 1;
        }
    }

    /// Índices dos homens nas células até `raio` células em volta de (x, y), sempre na mesma ordem.
    pub fn vizinhos(&self, x: f32, y: f32, raio: usize, mut f: impl FnMut(usize)) {
        if self.ordem.is_empty() {
            return;
        }
        let (cx, cy) = self.celula_de(x, y);
        let a = self.alt as isize;
        let (r0, r1) = if self.periodo > 0.0 {
            let r = (raio as isize).min((a - 1) / 2);
            (cy as isize - r, cy as isize + r)
        } else {
            (cy.saturating_sub(raio) as isize, (cy + raio).min(self.alt - 1) as isize)
        };
        for gyi in r0..=r1 {
            let gy = gyi.rem_euclid(a) as usize;
            for gx in cx.saturating_sub(raio)..=(cx + raio).min(self.larg - 1) {
                let c = gy * self.larg + gx;
                for &j in &self.ordem[self.inicio[c] as usize..self.inicio[c + 1] as usize] {
                    f(j as usize);
                }
            }
        }
    }
}
