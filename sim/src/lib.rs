//! Batalha sem gráfico. Passo fixo, semente, resultado igual com qualquer número de núcleos.
//!
//! Regra do determinismo: cada homem calcula o próprio estado novo lendo só o estado do subpasso
//! anterior (nunca o novo de um vizinho), e os vizinhos são percorridos sempre na mesma ordem.
//!
//! 1b.1: cada homem é um corpo de dois círculos (ombros), com massa, giro, compressão com
//! amortecimento, atrito entre corpos e pernas de força limitada. A vontade (para onde andar e com
//! quanto esforço) ainda é fixa por cenário; a mente entra na 1c.

pub mod corpo;
mod grade;

use corpo::*;
use ficha::Homem;
use grade::Grade;
use rayon::prelude::*;

/// Passos por segundo da simulação.
pub const HZ: u32 = 30;
/// Subpassos por passo, para o contato duro ficar estável (120 Hz).
pub const SUBPASSOS: u32 = 4;
pub const DT: f32 = 1.0 / HZ as f32;
const H: f32 = DT / SUBPASSOS as f32;

/// Parede reta. O lado permitido é onde (p − ponto) · normal ≥ 0.
#[derive(Clone, Copy)]
pub struct Parede {
    pub px: f32,
    pub py: f32,
    pub nx: f32,
    pub ny: f32,
    /// Se a força contra esta parede entra na medida `contra_parede`.
    pub medida: bool,
}

#[derive(Clone, Copy, Default)]
struct Novo {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    fx: f32,
    fy: f32,
    w: f32,
    pressao: f32,
    parede: f32,
    compressao: f32,
}

#[derive(Default)]
pub struct Batalha {
    pub passo: u64,
    pub fichas: Vec<Homem>,
    // Estado de batalha, um vetor por grandeza (SoA).
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    /// Para onde o homem está virado (vetor de tamanho 1).
    pub fx: Vec<f32>,
    pub fy: Vec<f32>,
    /// Velocidade de giro, rad/s.
    pub w: Vec<f32>,
    pub lado: Vec<u8>,
    /// Soma das forças de contato que o homem sofre, N (último subpasso).
    pub pressao: Vec<f32>,
    /// Força dele contra as paredes medidas, N (último subpasso).
    pub contra_parede: Vec<f32>,
    /// Maior compressão do corpo dele, m (último subpasso).
    pub compressao: Vec<f32>,
    // Vontade, provisória até a 1c: velocidade desejada e esforço de 0 a 1.
    pub alvo_vx: Vec<f32>,
    pub alvo_vy: Vec<f32>,
    pub esforco: Vec<f32>,
    // Derivados da ficha.
    massa: Vec<f32>,
    inercia: Vec<f32>,
    raio: Vec<f32>,
    ombro: Vec<f32>,
    perna: Vec<f32>,
    pub paredes: Vec<Parede>,
    grade: Grade,
    novo: Vec<Novo>,
}

impl Batalha {
    #[allow(clippy::too_many_arguments)]
    fn por(&mut self, f: Homem, x: f32, y: f32, frente: (f32, f32), lado: u8, alvo: (f32, f32), esforco: f32) {
        let m = f.massa_total_kg();
        let (a, b) = (f.corpo.ombros_m * 0.5, f.corpo.peito_m * 0.5);
        self.massa.push(m);
        self.inercia.push(m * (a * a + b * b) / 4.0);
        self.raio.push(b);
        self.ombro.push((a - b).max(0.0));
        self.perna.push(forca_perna_max(f.tracos.forca).min(ATRITO_CHAO * m * G));
        self.fichas.push(f);
        self.x.push(x);
        self.y.push(y);
        self.vx.push(0.0);
        self.vy.push(0.0);
        self.fx.push(frente.0);
        self.fy.push(frente.1);
        self.w.push(0.0);
        self.lado.push(lado);
        self.pressao.push(0.0);
        self.contra_parede.push(0.0);
        self.compressao.push(0.0);
        self.alvo_vx.push(alvo.0);
        self.alvo_vy.push(alvo.1);
        self.esforco.push(esforco);
    }

    /// Dois blocos iguais frente a frente, 20 m entre as linhas (se encontram em cerca de 8 s).
    /// Andam a 1,3 m/s com esforço 0,6.
    pub fn nova(homens: usize, semente: u64) -> Self {
        let por_lado = homens / 2;
        let largura = ((por_lado as f32).sqrt() * 2.0).ceil() as usize; // bloco mais largo que fundo
        let espaco = 0.9;
        let mut b = Batalha::default();
        for i in 0..homens {
            let f = Homem::gerar(i as u64, semente);
            let lado = if i < por_lado { 0 } else { 1 };
            let k = if lado == 0 { i } else { i - por_lado };
            let col = (k % largura) as f32;
            let fila = (k / largura) as f32;
            let x = (col - largura as f32 / 2.0) * espaco;
            let s = if lado == 0 { 1.0 } else { -1.0 };
            let y = -s * (10.0 + fila * espaco);
            b.por(f, x, y, (0.0, s), lado, (0.0, 1.3 * s), 0.6);
        }
        b
    }

    /// Corredor com `largura` homens lado a lado e `fileiras` de fundo, empurrando contra uma parede
    /// em y = 0. Paredes laterais sem atrito. Todos querem avançar com o mesmo esforço.
    pub fn coluna(fileiras: usize, largura: usize, semente: u64, esforco: f32) -> Self {
        let passo_lado = 0.50;
        let meia = largura as f32 * passo_lado * 0.5;
        let mut b = Batalha {
            paredes: vec![
                Parede { px: 0.0, py: 0.0, nx: 0.0, ny: -1.0, medida: true },
                Parede { px: -meia, py: 0.0, nx: 1.0, ny: 0.0, medida: false },
                Parede { px: meia, py: 0.0, nx: -1.0, ny: 0.0, medida: false },
            ],
            ..Default::default()
        };
        for f in 0..fileiras {
            for k in 0..largura {
                let id = (f * largura + k) as u64;
                let x = (k as f32 - (largura as f32 - 1.0) * 0.5) * passo_lado;
                let y = -(0.15 + 0.30 * f as f32);
                b.por(Homem::gerar(id, semente), x, y, (0.0, 1.0), 0, (0.0, 1.3), esforco);
            }
        }
        b
    }

    pub fn homens(&self) -> usize {
        self.x.len()
    }

    /// Avança um passo (SUBPASSOS subpassos). Usa o conjunto de núcleos ativo do rayon.
    pub fn passo(&mut self) {
        self.grade.montar(&self.x, &self.y);
        let mut novo = std::mem::take(&mut self.novo);
        for _ in 0..SUBPASSOS {
            let b = &*self;
            (0..b.homens()).into_par_iter().map(|i| b.calcular(i)).collect_into_vec(&mut novo);
            for (i, s) in novo.iter().enumerate() {
                self.x[i] = s.x;
                self.y[i] = s.y;
                self.vx[i] = s.vx;
                self.vy[i] = s.vy;
                self.fx[i] = s.fx;
                self.fy[i] = s.fy;
                self.w[i] = s.w;
                self.pressao[i] = s.pressao;
                self.contra_parede[i] = s.parede;
                self.compressao[i] = s.compressao;
            }
        }
        self.novo = novo;
        self.passo += 1;
    }

    fn circulos(&self, i: usize) -> [(f32, f32); 2] {
        // Eixo dos ombros: perpendicular à frente.
        let (sx, sy) = (self.fy[i] * self.ombro[i], -self.fx[i] * self.ombro[i]);
        [(self.x[i] + sx, self.y[i] + sy), (self.x[i] - sx, self.y[i] - sy)]
    }

    fn calcular(&self, i: usize) -> Novo {
        let (xi, yi, vxi, vyi, wi) = (self.x[i], self.y[i], self.vx[i], self.vy[i], self.w[i]);
        let (fxi, fyi) = (self.fx[i], self.fy[i]);
        let ri = self.raio[i];
        let ci = self.circulos(i);
        let alcance_i = self.ombro[i] + ri;
        let (mut gx_t, mut gy_t, mut tq) = (0.0f32, 0.0f32, 0.0f32);
        let (mut pressao, mut parede, mut compressao) = (0.0f32, 0.0f32, 0.0f32);

        // Contato com outros corpos.
        self.grade.vizinhos(xi, yi, |j| {
            if j == i {
                return;
            }
            let (dx, dy) = (xi - self.x[j], yi - self.y[j]);
            let alc = alcance_i + self.ombro[j] + self.raio[j];
            if dx * dx + dy * dy >= alc * alc {
                return;
            }
            let rj = self.raio[j];
            let soma = ri + rj;
            for a in ci {
                for b in self.circulos(j) {
                    let (ex, ey) = (a.0 - b.0, a.1 - b.1);
                    let e2 = ex * ex + ey * ey;
                    if e2 >= soma * soma {
                        continue;
                    }
                    let e = e2.sqrt();
                    let (nx, ny) = if e > 1e-6 {
                        (ex / e, ey / e)
                    } else if i < j {
                        (1.0, 0.0)
                    } else {
                        (-1.0, 0.0)
                    };
                    let delta = soma - e;
                    // Ponto de contato e braços até os centros.
                    let (pcx, pcy) = (a.0 - nx * (ri - delta * 0.5), a.1 - ny * (ri - delta * 0.5));
                    let (rix, riy) = (pcx - xi, pcy - yi);
                    let (rjx, rjy) = (pcx - self.x[j], pcy - self.y[j]);
                    let (vrx, vry) = (
                        (vxi - wi * riy) - (self.vx[j] - self.w[j] * rjy),
                        (vyi + wi * rix) - (self.vy[j] + self.w[j] * rjx),
                    );
                    // Dois corpos em série: cada um comprime metade.
                    let vn = vrx * nx + vry * ny;
                    let fnorm = (forca_compressao(delta * 0.5) - AMORTECIMENTO * 0.5 * vn).max(0.0);
                    let (tx, ty) = (-ny, nx);
                    let vt = vrx * tx + vry * ty;
                    let lim = ATRITO_CORPO * fnorm;
                    let ft = -(AMORTECIMENTO * 0.5 * vt).clamp(-lim, lim);
                    let (gx, gy) = (nx * fnorm + tx * ft, ny * fnorm + ty * ft);
                    gx_t += gx;
                    gy_t += gy;
                    tq += rix * gy - riy * gx;
                    pressao += fnorm;
                    compressao = compressao.max(delta * 0.5);
                }
            }
        });

        // Paredes, sem atrito.
        for p in &self.paredes {
            for a in ci {
                let dist = (a.0 - p.px) * p.nx + (a.1 - p.py) * p.ny;
                let delta = ri - dist;
                if delta <= 0.0 {
                    continue;
                }
                let (rix, riy) = (a.0 - p.nx * dist - xi, a.1 - p.ny * dist - yi);
                let vn = (vxi - wi * riy) * p.nx + (vyi + wi * rix) * p.ny;
                let fnorm = (forca_compressao(delta) - AMORTECIMENTO * vn).max(0.0);
                let (gx, gy) = (p.nx * fnorm, p.ny * fnorm);
                gx_t += gx;
                gy_t += gy;
                tq += rix * gy - riy * gx;
                pressao += fnorm;
                compressao = compressao.max(delta);
                if p.medida {
                    parede += fnorm;
                }
            }
        }

        // Pernas: levam à velocidade desejada, com força limitada pelo esforço, pelo músculo e pelo atrito.
        let m = self.massa[i];
        let (ax, ay) = (
            (self.alvo_vx[i] - vxi) * m / TEMPO_PERNA,
            (self.alvo_vy[i] - vyi) * m / TEMPO_PERNA,
        );
        let lim = self.esforco[i] * self.perna[i];
        let a2 = ax * ax + ay * ay;
        let (px, py) = if a2 > lim * lim {
            let k = lim / a2.sqrt();
            (ax * k, ay * k)
        } else {
            (ax, ay)
        };
        gx_t += px;
        gy_t += py;

        // Giro: virar para onde quer andar.
        let (dx, dy) = (self.alvo_vx[i], self.alvo_vy[i]);
        let d = (dx * dx + dy * dy).sqrt();
        if d > 1e-6 {
            let (dx, dy) = (dx / d, dy / d);
            let seno = fxi * dy - fyi * dx;
            let erro = if fxi * dx + fyi * dy >= 0.0 { seno } else if seno >= 0.0 { 1.0 } else { -1.0 };
            tq += (RIGIDEZ_GIRO * erro - AMORTECIMENTO_GIRO * wi).clamp(-TORQUE_MAX, TORQUE_MAX);
        }

        // Integração (Euler semi-implícito).
        let nvx = vxi + gx_t / m * H;
        let nvy = vyi + gy_t / m * H;
        let nw = wi + tq / self.inercia[i] * H;
        let (gx, gy) = (fxi - fyi * nw * H, fyi + fxi * nw * H);
        let n = (gx * gx + gy * gy).sqrt();
        Novo {
            x: xi + nvx * H,
            y: yi + nvy * H,
            vx: nvx,
            vy: nvy,
            fx: gx / n,
            fy: gy / n,
            w: nw,
            pressao,
            parede,
            compressao,
        }
    }

    /// Impressão digital do estado: muda se qualquer bit de posição, velocidade ou giro mudar.
    pub fn digital(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for v in [&self.x, &self.y, &self.vx, &self.vy, &self.fx, &self.fy, &self.w] {
            for f in v.iter() {
                for b in f.to_bits().to_le_bytes() {
                    h ^= b as u64;
                    h = h.wrapping_mul(0x0100_0000_01b3);
                }
            }
        }
        h
    }

    fn vmax(&self) -> f32 {
        (0..self.homens())
            .map(|i| (self.vx[i] * self.vx[i] + self.vy[i] * self.vy[i]).sqrt())
            .fold(0.0, f32::max)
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

/// Resultado do teste da coluna contra a parede.
pub struct Coluna {
    pub fileiras: usize,
    /// Força na parede por fila, média do último segundo, N.
    pub forca_frente: f32,
    /// Soma das forças de perna de uma fila: o que chegaria à frente sem perda, N.
    pub soma_pernas: f32,
    /// Tempo até a força na parede passar de 90% da final, s.
    pub t90: f32,
    /// Maior velocidade e maior compressão de um corpo no fim, m/s e m.
    pub vmax: f32,
    pub compressao_max: f32,
}

pub fn medir_coluna(fileiras: usize, largura: usize, semente: u64, esforco: f32, segundos: f32) -> Coluna {
    let mut b = Batalha::coluna(fileiras, largura, semente, esforco);
    let soma_pernas: f32 = (0..b.homens()).map(|i| b.esforco[i] * b.perna[i]).sum::<f32>() / largura as f32;
    let passos = (segundos * HZ as f32) as usize;
    let mut serie = Vec::with_capacity(passos);
    for _ in 0..passos {
        b.passo();
        serie.push(b.contra_parede.iter().sum::<f32>() / largura as f32);
    }
    let ultimo = HZ as usize;
    let forca_frente = serie[passos - ultimo..].iter().sum::<f32>() / ultimo as f32;
    let t90 = serie.iter().position(|&f| f >= 0.9 * forca_frente).unwrap_or(passos) as f32 / HZ as f32;
    Coluna {
        fileiras,
        forca_frente,
        soma_pernas,
        t90,
        vmax: b.vmax(),
        compressao_max: b.compressao.iter().copied().fold(0.0, f32::max),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mesmo_resultado_com_1_2_e_8_nucleos() {
        // 450 passos = 15 s: as linhas se encontram por volta de 8 s e se empurram.
        let um = rodar(2000, 450, 1, 1415);
        assert_eq!(um, rodar(2000, 450, 2, 1415));
        assert_eq!(um, rodar(2000, 450, 8, 1415));
    }

    #[test]
    fn semente_muda_o_resultado() {
        assert_ne!(rodar(500, 300, 1, 1), rodar(500, 300, 1, 2));
    }

    #[test]
    fn forca_da_coluna_chega_a_frente() {
        for fileiras in [1, 10, 50] {
            let c = medir_coluna(fileiras, 6, 1415, 1.0, 15.0);
            let razao = c.forca_frente / c.soma_pernas;
            assert!((0.9..=1.1).contains(&razao), "{fileiras} fileiras: razão {razao}");
            assert!(c.vmax < 3.0, "{fileiras} fileiras: instável, vmax {}", c.vmax);
        }
    }
}
