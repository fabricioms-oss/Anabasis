//! Batalha sem gráfico. Passo fixo, semente, resultado igual com qualquer número de núcleos.
//!
//! Regra do determinismo: cada homem calcula o próprio estado novo lendo só o estado do passo
//! anterior (nunca o novo de um vizinho), e os vizinhos são percorridos sempre na mesma ordem.
//! Assim a divisão do trabalho entre núcleos não muda nenhuma soma.
//!
//! 1a: o movimento é provisório (andar até o inimigo e afastar quem se sobrepõe).
//! O corpo e o empurrão de verdade entram na 1b.

use ficha::Homem;
use rayon::prelude::*;

/// Passos por segundo da simulação. Provisório: a 1b decide pelos passos internos do empurrão.
pub const HZ: u32 = 30;
pub const DT: f32 = 1.0 / HZ as f32;

/// Lado da célula da grade de vizinhos, em metros.
const CELULA: f32 = 1.0;

pub struct Batalha {
    pub passo: u64,
    pub fichas: Vec<Homem>,
    // Estado de batalha, um vetor por grandeza (SoA).
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    pub lado: Vec<u8>,
    raio: Vec<f32>,
    grade: Grade,
    novo: Vec<[f32; 4]>,
}

impl Batalha {
    /// Dois blocos iguais frente a frente, 20 m entre as linhas (se encontram em cerca de 8 s).
    pub fn nova(homens: usize, semente: u64) -> Self {
        let por_lado = homens / 2;
        let largura = ((por_lado as f32).sqrt() * 2.0).ceil() as usize; // bloco mais largo que fundo
        let espaco = 0.9;
        let mut b = Batalha {
            passo: 0,
            fichas: Vec::with_capacity(homens),
            x: Vec::with_capacity(homens),
            y: Vec::with_capacity(homens),
            vx: vec![0.0; homens],
            vy: vec![0.0; homens],
            lado: Vec::with_capacity(homens),
            raio: Vec::with_capacity(homens),
            grade: Grade::default(),
            novo: Vec::new(),
        };
        for i in 0..homens {
            let f = Homem::gerar(i as u64, semente);
            let lado = if i < por_lado { 0 } else { 1 };
            let k = if lado == 0 { i } else { i - por_lado };
            let col = (k % largura) as f32;
            let fila = (k / largura) as f32;
            let x = (col - largura as f32 / 2.0) * espaco;
            let y = if lado == 0 { -10.0 - fila * espaco } else { 10.0 + fila * espaco };
            b.raio.push(f.corpo.ombros_m * 0.5);
            b.fichas.push(f);
            b.x.push(x);
            b.y.push(y);
            b.lado.push(lado);
        }
        b
    }

    pub fn homens(&self) -> usize {
        self.x.len()
    }

    /// Avança um passo. Usa o conjunto de núcleos ativo do rayon (ver `bancada` e os testes).
    pub fn passo(&mut self) {
        self.grade.montar(&self.x, &self.y);
        let n = self.homens();
        let (x, y, vx, vy, lado, raio, grade) =
            (&self.x, &self.y, &self.vx, &self.vy, &self.lado, &self.raio, &self.grade);
        (0..n)
            .into_par_iter()
            .map(|i| calcular(i, x, y, vx, vy, lado, raio, grade))
            .collect_into_vec(&mut self.novo);
        for (i, s) in self.novo.iter().enumerate() {
            self.x[i] = s[0];
            self.y[i] = s[1];
            self.vx[i] = s[2];
            self.vy[i] = s[3];
        }
        self.passo += 1;
    }

    /// Impressão digital do estado: muda se qualquer bit de posição ou velocidade mudar.
    pub fn digital(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for v in [&self.x, &self.y, &self.vx, &self.vy] {
            for f in v.iter() {
                for b in f.to_bits().to_le_bytes() {
                    h ^= b as u64;
                    h = h.wrapping_mul(0x0100_0000_01b3);
                }
            }
        }
        h
    }
}

#[allow(clippy::too_many_arguments)]
fn calcular(
    i: usize,
    x: &[f32],
    y: &[f32],
    vx: &[f32],
    vy: &[f32],
    lado: &[u8],
    raio: &[f32],
    grade: &Grade,
) -> [f32; 4] {
    // Vontade provisória: andar a 1,3 m/s em direção ao inimigo, com aceleração limitada.
    let rumo = if lado[i] == 0 { 1.0 } else { -1.0 };
    let (alvo_vx, alvo_vy) = (0.0, 1.3 * rumo);
    let acel_max = 2.0 * DT;
    let (mut nvx, mut nvy) = (vx[i] + (alvo_vx - vx[i]).clamp(-acel_max, acel_max),
                              vy[i] + (alvo_vy - vy[i]).clamp(-acel_max, acel_max));

    // Afastamento provisório de quem se sobrepõe.
    let (cx, cy) = grade.celula(x[i], y[i]);
    for gy in cy.saturating_sub(1)..=(cy + 1).min(grade.alt - 1) {
        for gx in cx.saturating_sub(1)..=(cx + 1).min(grade.larg - 1) {
            let c = gy * grade.larg + gx;
            for &j in &grade.ordem[grade.inicio[c] as usize..grade.inicio[c + 1] as usize] {
                let j = j as usize;
                if j == i {
                    continue;
                }
                let (dx, dy) = (x[i] - x[j], y[i] - y[j]);
                let d2 = dx * dx + dy * dy;
                let soma = raio[i] + raio[j];
                if d2 >= soma * soma {
                    continue;
                }
                let d = d2.sqrt();
                let (nx, ny) = if d > 1e-6 { (dx / d, dy / d) } else if i < j { (1.0, 0.0) } else { (-1.0, 0.0) };
                let sobra = soma - d;
                nvx += nx * sobra * 4.0;
                nvy += ny * sobra * 4.0;
            }
        }
    }
    [x[i] + nvx * DT, y[i] + nvy * DT, nvx, nvy]
}

/// Grade de vizinhos montada por contagem: a ordem dentro de cada célula é sempre a do índice.
#[derive(Default)]
struct Grade {
    x0: f32,
    y0: f32,
    larg: usize,
    alt: usize,
    inicio: Vec<u32>,
    ordem: Vec<u32>,
    cel: Vec<u32>,
}

impl Grade {
    fn celula(&self, x: f32, y: f32) -> (usize, usize) {
        let gx = (((x - self.x0) / CELULA) as usize).min(self.larg - 1);
        let gy = (((y - self.y0) / CELULA) as usize).min(self.alt - 1);
        (gx, gy)
    }

    fn montar(&mut self, x: &[f32], y: &[f32]) {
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
}

/// Roda `passos` passos com `nucleos` núcleos e devolve a impressão digital.
pub fn rodar(homens: usize, passos: u64, nucleos: usize, semente: u64) -> u64 {
    let pool = rayon::ThreadPoolBuilder::new().num_threads(nucleos).build().expect("núcleos");
    pool.install(|| {
        let mut b = Batalha::nova(homens, semente);
        for _ in 0..passos {
            b.passo();
        }
        b.digital()
    })
}

/// Como `rodar`, mas devolve também o tempo de cada passo em ms.
pub fn medir(homens: usize, passos: u64, nucleos: usize, semente: u64) -> (Vec<f64>, u64) {
    let pool = rayon::ThreadPoolBuilder::new().num_threads(nucleos).build().expect("núcleos");
    pool.install(|| {
        let mut b = Batalha::nova(homens, semente);
        let mut ms = Vec::with_capacity(passos as usize);
        for _ in 0..passos {
            let t = std::time::Instant::now();
            b.passo();
            ms.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        (ms, b.digital())
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mesmo_resultado_com_1_2_e_8_nucleos() {
        // 450 passos = 15 s: as linhas se encontram por volta de 8 s e há sobreposição para resolver.
        let um = rodar(2000, 450, 1, 1415);
        assert_eq!(um, rodar(2000, 450, 2, 1415));
        assert_eq!(um, rodar(2000, 450, 8, 1415));
    }

    #[test]
    fn semente_muda_o_resultado() {
        // Depois do contato: a semente muda a largura dos ombros e, com ela, o afastamento.
        assert_ne!(rodar(500, 300, 1, 1), rodar(500, 300, 1, 2));
    }
}
