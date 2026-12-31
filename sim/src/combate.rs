//! Combate leve no degrau 1 (1d): estocada de lança, acerto, ferida por região, sangramento, dor e raiva.
//!
//! A lança ocupa espaço: a estocada sai na direção do inimigo escolhido e acerta o primeiro corpo que
//! estiver na linha, amigo ou inimigo, até o alcance. Quem tem um companheiro na frente da ponta não
//! estoca; por isso só as primeiras fileiras lutam, sem regra de fileira.
//!
//! A tabela de acerto, de regiões e de gravidade é provisória: estimativa até a etapa 4 (corpo completo),
//! que vai usar o mesmo formato de ferida.

use crate::{Batalha, CAIDO, CONSCIENTE, DESMAIADO, DT, EM_PE, MORTO};

// ---------- Regiões do corpo (o mesmo formato que o degrau pessoal vai usar) ----------

pub const CABECA: usize = 0;
pub const TRONCO: usize = 1;
pub const BRACO_ESQ: usize = 2; // braço do escudo
pub const BRACO_DIR: usize = 3; // braço da lança
pub const PERNA_ESQ: usize = 4;
pub const PERNA_DIR: usize = 5;
pub const REGIOES: usize = 6;

pub const GUARDA: u8 = 0;
pub const ESTOCADA: u8 = 1;
pub const RECUPERACAO: u8 = 2;

pub const MOTIVO_SANGRAMENTO: u8 = 2;
pub const MOTIVO_GOLPE: u8 = 3;

// ---------- Lança ----------

/// Alcance da arma: a lança pela fórmula abaixo; a espada, lâmina mais braço e meio passo (estimativa).
pub fn alcance_de(e: &ficha::Equipamento) -> f32 {
    match e.arma {
        ficha::Arma::Lanca => alcance(e.lanca_m),
        ficha::Arma::Espada => e.lanca_m + 0.45,
    }
}
/// Espada contra lança: golpe mais rápido, recuperação menor e mais vontade de golpear de perto.
/// Multiplicadores: estimativa.
pub const ESPADA_TEMPO: f32 = 0.65;
pub const ESPADA_TAXA: f32 = 1.6;
/// Com o inimigo por dentro da ponta (menos que isto, m), a lança quase não trabalha. Estimativas.
pub const PERTO_DEMAIS: f32 = 0.8;
pub const LANCA_PERTO: f32 = 0.35;
/// O scutum cobre do ombro ao joelho: defende mais e deixa menos perna e tronco à mostra. Estimativa.
pub const DEFESA_SCUTUM: f32 = 0.78;
pub const REGIAO_SCUTUM: [f32; REGIOES] = [0.36, 0.14, 0.04, 0.20, 0.10, 0.16];

/// Alcance da ponta a partir do centro do corpo: a parte da lança à frente da mão mais o braço
/// estendido. A lança do hoplita tinha de 2 a 3 m e a mão ficava a 1/4 ou 1/3 do comprimento a partir
/// da base, o que dava cerca de 1,5 a 1,8 m de alcance (Bardunias); o braço soma cerca de 0,4 m.
/// Estimativa.
pub fn alcance(lanca_m: f32) -> f32 {
    0.7 * lanca_m + 0.4
}
/// Duração da estocada e da recuperação, s. Estimativas.
pub const T_ESTOCADA: f32 = 0.35;
pub const T_RECUPERA: f32 = 0.8;
/// Vontade de estocar por segundo, com inimigo ao alcance e linha livre, antes de coragem, medo e
/// raiva. Estimativa.
pub const TAXA_GOLPE: f32 = 0.6;
/// Cada estocada cansa. Estimativa.
pub const CANSACO_GOLPE: f32 = 0.01;
/// Quem vê um companheiro entrar na linha da ponta segura o golpe com esta chance. Estimativa.
pub const PUXA_AMIGO: f32 = 0.7;
/// Largura da linha da lança (meia), m.
pub const RAIO_LANCA: f32 = 0.04;
/// Ângulo de mira: o inimigo precisa estar até cerca de 30° da frente (cosseno).
pub const COS_MIRA: f32 = 0.85;

// ---------- Acerto ----------

/// Chance de uma estocada que chega no corpo ferir, entre iguais, sem defesa. Estimativa.
pub const ACERTO_BASE: f32 = 0.45;
/// O escudo e a guarda tiram esta fração quando o golpe vem da frente (até 60° da frente do alvo).
/// Estimativa.
pub const DEFESA_FRENTE: f32 = 0.6;

/// Distribuição das regiões atingidas. De frente, o escudo cobre tronco e braço esquerdo; sobram cabeça,
/// braço da lança e pernas. Nas valas de Visby (1361) a cabeça aparece em 42% e 52% dos mortos das duas
/// primeiras valas, e há muitos golpes nas pernas; os ossos só mostram golpes que chegaram ao osso.
/// Valores: estimativa.
pub const REGIAO_FRENTE: [f32; REGIOES] = [0.30, 0.20, 0.05, 0.15, 0.15, 0.15];
pub const REGIAO_COSTAS: [f32; REGIOES] = [0.20, 0.45, 0.05, 0.05, 0.125, 0.125];
/// Chance de a armadura genérica (elmo e proteção de tronco) parar o golpe naquela região. Estimativa.
pub const ARMADURA: [f32; REGIOES] = [0.5, 0.5, 0.0, 0.0, 0.0, 0.0];

// ---------- Sangue ----------

/// Volume de sangue: cerca de 7% do peso do corpo (cerca de 5 L para 70 kg), pela classificação de
/// choque hemorrágico usada em trauma (ATLS).
pub const SANGUE_POR_KG: f32 = 0.07;
/// Perdas, como fração do volume. ATLS: acima de 30 a 40% vem confusão; acima de 40%, letargia.
/// Desmaio em 40% e morte em 50% são estimativas a partir disso.
pub const PERDA_DESMAIO: f32 = 0.40;
pub const PERDA_MORTE: f32 = 0.50;
/// Sangramento por região com gravidade 1, L/min. Estimativas (tronco e coxa podem atingir vasos grandes).
pub const SANGRA: [f32; REGIOES] = [0.3, 1.2, 0.3, 0.3, 0.6, 0.6];
/// O sangramento diminui sozinho com o tempo (coágulo, pressão), meia-vida em s. Estimativa.
pub const SANGRA_MEIA_VIDA: f32 = 120.0;
/// Cabeça: acima disto desacorda; acima do segundo, morre na hora. Estimativas.
pub const CABECA_DESACORDA: f32 = 0.6;
pub const CABECA_MATA: f32 = 0.9;
/// Tronco: acima disto, golpe mortal (morre em poucos segundos pelo sangramento). Estimativa.
pub const TRONCO_GRAVE: f32 = 0.8;
/// Perna acima disto não sustenta: cai e não levanta. Braço acima disto não segura lança ou escudo.
pub const MEMBRO_INUTIL: f32 = 0.5;

// ---------- Dor e raiva ----------

/// Dor: soma das gravidades, com peso por região, até 1. Estimativa.
pub const DOR_REGIAO: [f32; REGIOES] = [0.6, 0.7, 0.4, 0.4, 0.5, 0.5];
/// Raiva por amigo ferido à vista; some em cerca de 30 s. Estimativas.
pub const RAIVA_AMIGO: f32 = 0.3;
pub const RAIVA_DESCE_S: f32 = 30.0;

/// Um golpe que acertou alguém.
#[derive(Clone, Copy)]
pub(crate) struct Golpe {
    pub alvo: u32,
    pub regiao: u8,
    pub gravidade: f32,
}

/// Resultado do passo de combate de um homem.
#[derive(Clone, Copy, Default)]
pub(crate) struct Acao {
    pub acao: u8,
    pub tempo: f32,
    pub dir_x: f32,
    pub dir_y: f32,
    pub golpe: Option<Golpe>,
    pub estocou: bool,
}

fn sortear(s: &mut ficha::sorteio::Sorteio, pesos: &[f32; REGIOES]) -> usize {
    let mut r = s.unif();
    for (k, &p) in pesos.iter().enumerate() {
        if r < p {
            return k;
        }
        r -= p;
    }
    REGIOES - 1
}

impl Batalha {
    /// Quanto a arma está estendida: 0 em guarda, 1 no fim da estocada, -1 em descanso, longe do inimigo.
    pub fn avanco_da_arma(&self, i: usize) -> f32 {
        let ritmo = if self.fichas[i].equipamento.arma == ficha::Arma::Espada { ESPADA_TEMPO } else { 1.0 };
        match self.acao[i] {
            ESTOCADA => (1.0 - self.acao_t[i] / (T_ESTOCADA * ritmo)).clamp(0.0, 1.0),
            RECUPERACAO => (self.acao_t[i] / (T_RECUPERA * ritmo)).clamp(0.0, 1.0),
            _ if self.alerta[i] => 0.0,
            _ => -1.0,
        }
    }

    pub fn perna_ferida(&self, i: usize) -> f32 {
        self.ferida[i][PERNA_ESQ].max(self.ferida[i][PERNA_DIR]).min(1.0)
    }

    /// Primeiro corpo em pé na linha da lança de i (direção d, até `alcance`), e a que distância.
    pub(crate) fn primeiro_na_linha(&self, i: usize, dx: f32, dy: f32, alcance: f32) -> Option<(usize, f32)> {
        let mut melhor: Option<(usize, f32)> = None;
        self.grade.vizinhos(self.x[i], self.y[i], 3, |j| {
            if j == i || self.postura[j] != EM_PE {
                return;
            }
            let (rx, ry) = self.rel(j, i);
            let ao_longo = rx * dx + ry * dy;
            if ao_longo <= 0.0 || ao_longo > alcance + 0.3 {
                return;
            }
            let lateral = (rx * dy - ry * dx).abs();
            let largura = self.ombro[j] + self.raio[j] + RAIO_LANCA;
            if lateral < largura {
                let d = ao_longo - self.raio[j];
                if d <= alcance && melhor.is_none_or(|(_, m)| d < m) {
                    melhor = Some((j, d));
                }
            }
        });
        melhor
    }

    /// Passo de combate de i: avança a estocada, resolve o golpe que chega, começa uma nova.
    pub(crate) fn combater(&self, i: usize) -> Acao {
        let mut a = Acao { acao: self.acao[i], tempo: self.acao_t[i], dir_x: self.golpe_x[i], dir_y: self.golpe_y[i], ..Default::default() };
        let apto = self.postura[i] == EM_PE
            && self.condicao[i] == CONSCIENTE
            && self.ferida[i][BRACO_DIR] < MEMBRO_INUTIL;
        if !apto {
            a.acao = GUARDA;
            a.tempo = 0.0;
            return a;
        }
        let mut s = ficha::sorteio::Sorteio::novo(
            self.semente ^ 0xC0FFEE ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (self.passo << 24),
        );
        let alc = self.alcance[i];
        let espada = self.fichas[i].equipamento.arma == ficha::Arma::Espada;
        let ritmo = if espada { ESPADA_TEMPO } else { 1.0 };
        match a.acao {
            ESTOCADA => {
                a.tempo -= DT;
                if a.tempo <= 0.0 {
                    // A ponta chega: acerta o primeiro corpo na linha, se houver.
                    if let Some((j, _)) = self.primeiro_na_linha(i, a.dir_x, a.dir_y, alc) {
                        let segura = self.lado[j] == self.lado[i] && s.unif() < PUXA_AMIGO;
                        if !segura {
                            a.golpe = self.resolver(i, j, a.dir_x, a.dir_y, &mut s);
                        }
                    }
                    a.acao = RECUPERACAO;
                    a.tempo = T_RECUPERA * ritmo;
                }
            }
            RECUPERACAO => {
                a.tempo -= DT;
                if a.tempo <= 0.0 {
                    a.acao = GUARDA;
                    a.tempo = 0.0;
                }
            }
            _ => {
                // Em guarda: estoca se o inimigo escolhido pela mente estiver ao alcance e a linha livre.
                if self.quer_golpe[i] {
                    let (dx, dy) = (self.mira_x[i], self.mira_y[i]);
                    if let Some((j, d)) = self.primeiro_na_linha(i, dx, dy, alc) {
                        let f = &self.fichas[i].tracos;
                        let vontade = TAXA_GOLPE
                            * if espada { ESPADA_TAXA } else if d < PERTO_DEMAIS { LANCA_PERTO } else { 1.0 }
                            * (0.5 + 0.5 * f.coragem)
                            * (1.0 - self.medo[i])
                            * (1.0 + self.raiva[i])
                            * (1.0 - 0.5 * self.cansaco[i]);
                        if self.lado[j] != self.lado[i] && s.unif() < vontade * DT {
                            a.acao = ESTOCADA;
                            a.tempo = T_ESTOCADA * ritmo;
                            a.dir_x = dx;
                            a.dir_y = dy;
                            a.estocou = true;
                        }
                    }
                }
            }
        }
        a
    }

    /// O golpe de i chega no corpo de j: fere ou não, onde e quanto.
    fn resolver(&self, i: usize, j: usize, dx: f32, dy: f32, s: &mut ficha::sorteio::Sorteio) -> Option<Golpe> {
        let (ti, tj) = (&self.fichas[i].tracos, &self.fichas[j].tracos);
        // De onde vem o golpe, visto pelo alvo: frente (escudo e guarda) ou costas.
        let de_frente = -(dx * self.fx[j] + dy * self.fy[j]) > 0.5;
        let defende = de_frente
            && self.condicao[j] == CONSCIENTE
            && self.fuga[j] == 0
            && self.ferida[j][BRACO_ESQ] < MEMBRO_INUTIL;
        let scutum = self.fichas[j].equipamento.escudo == ficha::Escudo::Scutum;
        let mut p = ACERTO_BASE * (0.5 + ti.treino) / (0.5 + tj.treino);
        if defende {
            p *= 1.0 - if scutum { DEFESA_SCUTUM } else { DEFESA_FRENTE };
        }
        if s.unif() >= p {
            return None;
        }
        let regiao = sortear(s, if de_frente && scutum { &REGIAO_SCUTUM } else if de_frente { &REGIAO_FRENTE } else { &REGIAO_COSTAS });
        if s.unif() < ARMADURA[regiao] {
            return None;
        }
        let gravidade = 0.2 + 0.8 * s.unif();
        Some(Golpe { alvo: j as u32, regiao: regiao as u8, gravidade })
    }

    /// Aplica as feridas do passo, em ordem de índice (determinístico), e atualiza sangue, dor e raiva.
    pub(crate) fn ferir_e_sangrar(&mut self, acoes: &[Acao]) {
        let n = self.homens();
        let mut ferido_agora = vec![false; n];
        for (i, a) in acoes.iter().enumerate() {
            self.acao[i] = a.acao;
            self.acao_t[i] = a.tempo;
            self.golpe_x[i] = a.dir_x;
            self.golpe_y[i] = a.dir_y;
            if a.estocou {
                self.estocadas[i] += 1;
                self.cansaco[i] = (self.cansaco[i] + CANSACO_GOLPE).min(1.0);
            }
            if let Some(g) = a.golpe {
                let j = g.alvo as usize;
                let r = g.regiao as usize;
                self.ferida[j][r] = (self.ferida[j][r] + g.gravidade).min(1.0);
                self.sangra[j] += SANGRA[r] * g.gravidade / 60.0;
                ferido_agora[j] = true;
                self.acertos[i] += 1;
                if self.lado[j] == self.lado[i] {
                    self.fogo_amigo += 1;
                }
                if r == CABECA && self.condicao[j] != MORTO {
                    if self.ferida[j][r] >= CABECA_MATA {
                        self.condicao[j] = MORTO;
                        self.motivo[j] = MOTIVO_GOLPE;
                    } else if self.ferida[j][r] >= CABECA_DESACORDA {
                        self.condicao[j] = DESMAIADO;
                    }
                }
                if r == TRONCO && self.ferida[j][r] >= TRONCO_GRAVE {
                    self.sangra[j] += SANGRA[TRONCO] * 2.0 / 60.0;
                }
            }
        }
        // Raiva: amigo ferido à vista (até 15 m).
        for i in 0..n {
            self.raiva[i] = (self.raiva[i] - DT / RAIVA_DESCE_S).max(0.0);
            for &a in &self.amigos[i] {
                if a == u32::MAX {
                    break;
                }
                let a = a as usize;
                if ferido_agora[a] && self.condicao[i] == CONSCIENTE {
                    let (dx, dy) = self.rel(i, a);
                    if dx * dx + dy * dy < 225.0 {
                        self.raiva[i] = (self.raiva[i] + RAIVA_AMIGO).min(1.0);
                    }
                }
            }
        }
        // Sangue, dor e membros.
        let decai = 1.0 - DT * std::f32::consts::LN_2 / SANGRA_MEIA_VIDA;
        for i in 0..n {
            if self.sangra[i] > 0.0 && self.condicao[i] != MORTO {
                let volume = SANGUE_POR_KG * self.fichas[i].corpo.massa_kg;
                self.sangue_perdido[i] += self.sangra[i] * DT;
                self.sangra[i] *= decai;
                let perda = self.sangue_perdido[i] / volume;
                if perda >= PERDA_MORTE {
                    self.condicao[i] = MORTO;
                    self.motivo[i] = MOTIVO_SANGRAMENTO;
                } else if perda >= PERDA_DESMAIO {
                    self.condicao[i] = DESMAIADO;
                }
            }
            let mut dor = 0.0;
            for r in 0..REGIOES {
                dor += DOR_REGIAO[r] * self.ferida[i][r];
            }
            self.dor[i] = dor.min(1.0);
            let perna = self.ferida[i][PERNA_ESQ].max(self.ferida[i][PERNA_DIR]);
            if perna >= MEMBRO_INUTIL && self.postura[i] == EM_PE {
                // Não sustenta o corpo: cai onde está, e não levanta (ver `calcular_caido`).
                let meio = self.altura[i] * 0.5;
                self.x[i] += self.fx[i] * meio * 0.3;
                self.y[i] += self.fy[i] * meio * 0.3;
                self.postura[i] = CAIDO;
                self.vx[i] = 0.0;
                self.vy[i] = 0.0;
                self.w[i] = 0.0;
            }
        }
    }
}
