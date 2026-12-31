//! Mente no degrau 1 (1c): cansaço, medo, laços, percepção e vontade.
//!
//! Roda uma vez por passo de 30 Hz, antes dos subpassos do corpo. Cada homem lê só o estado do passo
//! anterior e só o que está perto dele: os vizinhos imediatos (até 1,5 m), o inimigo mais próximo à
//! frente (até cerca de 3 m, só quando há inimigo à vista) e um resumo do campo em células de 5 m.
//! Nada aqui decide pelo exército; a fuga em massa, quando vem, nasce do contágio entre vizinhos.
//!
//! Os pesos do medo e os limites da vontade são estimativas, calibradas pelos testes desta etapa.
//! Dor e raiva dependem de ferida (1d); confiança no capitão e no general depende de haver
//! comandantes (etapa 2).

use crate::corpo::CAIDO_RAIO;
use crate::{Batalha, CAIDO, CONSCIENTE, DT, EM_PE, MORTO};

// ---------- Cansaço ----------

/// Abaixo de 15% da força disponível o músculo não cansa (limite clássico da curva de Rohmert).
pub const FRACAO_SEM_CANSACO: f32 = 0.15;

/// Tempo que se aguenta a fração `f` da força máxima, em segundos. Curva de Rohmert (1960), na forma
/// de ajuste usada em ergonomia: T(min) = −1,5 + 2,1/f − 0,6/f² + 0,1/f³ (100% ≈ 6 s, 50% ≈ 1,1 min,
/// 15% ≈ 15 min). A metanálise de Frey-Law e Avin (2010) mostra que o tempo varia por articulação;
/// a curva geral é estimativa para as pernas empurrando.
pub fn resistencia_s(f: f32) -> f32 {
    if f <= FRACAO_SEM_CANSACO {
        return f32::MAX;
    }
    let f = f.min(1.0);
    let t_min = -1.5 + 2.1 / f - 0.6 / (f * f) + 0.1 / (f * f * f);
    (t_min * 60.0).max(1.0)
}

/// Cansaço 1 tira 70% da força das pernas. Estimativa.
pub const PERDA_MAX: f32 = 0.7;
/// Abaixo do limite, o cansaço some em cerca de 2 min. Estimativa.
pub const RECUPERACAO_S: f32 = 120.0;

// ---------- Medo ----------

/// O medo sobe em cerca de 1 s e desce em cerca de 15 s. Estimativas.
pub const MEDO_SOBE_S: f32 = 1.0;
pub const MEDO_DESCE_S: f32 = 15.0;
/// Pressão no peito acima de 300 N, por kN. Estimativa.
pub const PESO_PRESSAO: f32 = 0.3;
/// Fração dos vizinhos imediatos fugindo: o contágio. O pânico se espalha pelos vizinhos como
/// contágio, somando o efeito de cada um que mostra medo (Cornes, Frank e Dorso 2018). Valor ajustado no
/// teste de contágio (1d.0): com 2,0 a disciplina quase não fazia diferença; com 4,0 até os muito
/// disciplinados debandavam.
pub const PESO_FUGA_PERTO: f32 = 1.8;
/// Quem foge e não é da companhia dele pesa menos; e a fração conta sobre pelo menos estes vizinhos, para
/// um homem só, correndo ao lado de quem tem pouca gente perto, não valer por todos. Estimativas.
pub const ESTRANHO: f32 = 0.35;
pub const VIZINHOS_CHEIO: u32 = 6;
/// Fração dos companheiros à vista (15 m) fugindo. Estimativa.
pub const PESO_FUGA_VISTA: f32 = 0.8;
/// Fração dos companheiros à vista caídos, desmaiados ou mortos. Estimativa.
pub const PESO_QUEDA: f32 = 0.6;
/// Inimigo a menos de 3 m. Estimativa.
pub const PESO_INIMIGO: f32 = 0.15;
/// Ser empurrado para trás, por m/s. Estimativa.
pub const PESO_RECUO: f32 = 0.4;
/// Menos de 5 companheiros à vista. Estimativa.
pub const PESO_SOZINHO: f32 = 0.3;
/// 2d: companhia sem ninguém para comandar (capitão e segundo caídos, mortos ou fugindo). Na Guerra das
/// Gálias (2.25), com os centuriões da coorte mortos e o porta-estandarte caído, os de trás começam a
/// sair da luta. Estimativa.
pub const PESO_SEM_CHEFE: f32 = 0.3;
/// Inimigo firme ao lado ou atrás, a menos de 3 m: ataques de flanco e de costas são o que mais quebra a
/// tropa. Estimativa.
pub const PESO_FLANCO: f32 = 0.5;

/// Conta como flanco o inimigo a mais de cerca de 78° da frente (cosseno 0,2).
pub const COS_FLANCO: f32 = 0.2;

// ---------- Desgaste do ânimo ----------
//
// O medo passa em segundos; o desgaste (0 a 1) é o que a batalha deixa no homem e quase não volta. As
// lutas antigas duravam uma hora ou mais, com poucas baixas, até um lado ceder (Sabin 2000); entre tropas
// de ânimo parecido vencia a menos cansada (Ardant du Picq), que também explica as linhas de reserva
// romanas: quem espera longe da frente não gasta o ânimo. O desgaste soma medo; a quebra continua
// nascendo em cada homem e passando aos vizinhos. As fontes dão a duração e as causas, não as taxas: as
// taxas são estimativas, ajustadas pela bancada `--animo`.

/// Por segundo, com inimigo firme a menos de 3 m à frente.
pub const GASTA_CONTATO: f32 = 1.0 / 6000.0;
/// Por segundo, com inimigo em pé à vista (15 m).
pub const GASTA_VISTA: f32 = 1.0 / 18000.0;
/// Por segundo, vezes a fração dos companheiros à vista que estão no chão.
pub const GASTA_QUEDA: f32 = 1.0 / 2250.0;
/// Por segundo, com inimigo firme ao lado ou atrás.
pub const GASTA_FLANCO: f32 = 1.0 / 180.0;
/// Por segundo, vezes a dor.
pub const GASTA_DOR: f32 = 1.0 / 3000.0;
/// Sem inimigo à vista, volta com este tempo, s.
pub const REFAZ_ANIMO_S: f32 = 2400.0;
/// Desgaste 1 soma isto à ameaça.
pub const PESO_DESGASTE: f32 = 1.5;

/// Cada amigo em pé a menos de 1,5 m tira isto do medo (até 3 amigos). Estimativa.
pub const ALIVIO_AMIGO: f32 = 0.12;

/// Dor (de 0 a 1) assusta. Raiva (de 0 a 1) abafa o medo. Estimativas.
pub const PESO_DOR: f32 = 0.5;
pub const ALIVIO_RAIVA: f32 = 0.3;

/// Quanto a coragem (0 a 1) encurta a distância em que o homem para para lutar, em fração do alcance da
/// lança. Estimativa.
pub const PERTO_CORAGEM: f32 = 0.4;

/// Quanto o homem que espera se afasta do lugar exato, m; quanto a coragem o adianta e o medo o atrasa, m;
/// e até quanto vira a cabeça, rad. Estimativas.
pub const INQUIETO_M: f32 = 0.35;
pub const CORAGEM_M: f32 = 0.5;
pub const MEDO_M: f32 = 1.2;
pub const OLHA_RAD: f32 = 1.2;

/// Espaço que cada um tenta manter até o companheiro, em fração do espaço da ordem; quanto disso corrige
/// por segundo e a que velocidade, m/s. O romano precisa de lugar para mover a espada (Políbio 18.30).
/// Números: estimativa.
pub const ESPACO_PROPRIO: f32 = 0.85;
pub const K_ESPACO: f32 = 1.5;
pub const V_ESPACO: f32 = 0.4;
/// Companheiros a até 1,5 m a partir dos quais não vale a pena correr atrás do mesmo fugitivo. Estimativa.
pub const BOLO: u32 = 6;
/// Até onde se afasta da companhia para perseguir, m, com disciplina 0,5. Curto: os vencedores de Mantineia
/// perseguiram pouco (Tucídides 5.73). Estimativa.
pub const PERSEGUE_M: f32 = 60.0;
/// A esta distância atrás do meio dos seus firmes, sem inimigo à vista, quem foge para; cada um entre 0,6 e 1,5 vez isto. Estimativa.
pub const A_SALVO_M: f32 = 150.0;
/// Quem foge no meio de companheiros firmes passa a esta velocidade, m/s. Estimativa.
pub const V_PASSA: f32 = 2.0;

/// Medo acima do qual o homem foge: 0,45 com disciplina 0 até 0,9 com disciplina 1. Estimativa.
pub fn limiar_fuga(disciplina: f32) -> f32 {
    0.45 + 0.45 * disciplina
}
/// Para de fugir quando o medo cai abaixo de metade do limiar e não há inimigo à vista.
pub const FIM_FUGA: f32 = 0.5;

// ---------- Vontade ----------

/// Correndo de armadura no meio de gente. Estimativa.
pub const V_CORRIDA: f32 = 3.0;
/// Freia a partir de 3 m do inimigo, até 0,4 m/s no contato. Estimativa.
pub const DIST_FREIO: f32 = 3.0;
pub const V_CONTATO: f32 = 0.4;
/// Com alguém caído logo à frente, anda devagar e pisa com cuidado (abaixo do risco de tropeço).
pub const V_CUIDADO: f32 = 0.4;
pub const DIST_CUIDADO: f32 = 1.5;
/// Pulsos de luta. Nas batalhas antigas o corpo a corpo vinha em pulsos: os homens recuavam um ou dois
/// passos para fora do alcance da arma, sem perder o contato, para respirar, trocar feridos e aliviar
/// a pressão, e voltavam; o lado mais confiante avançava para dentro do alcance e o outro saía
/// (Sabin 2000; Goldsworthy 1997; resumo em acoup.blog, "Battle Pulses", 2025). Recua quem está cansado,
/// com medo (sem chegar a fugir) ou com dor; para a um metro além do alcance do inimigo; volta
/// descansado e mais calmo. Quem está atrás de um companheiro que recua também recua. Limites:
/// estimativas.
pub const CANSACO_PAUSA: f32 = 0.6;
pub const CANSACO_VOLTA: f32 = 0.25;
pub const MEDO_PAUSA: f32 = 0.6; // fração do limiar de fuga
pub const MEDO_VOLTA: f32 = 0.3;
pub const DOR_PAUSA: f32 = 0.5;
pub const V_RECUO: f32 = 0.8;
pub const FOLGA_PAUSA: f32 = 1.0;
/// Só desvia da ordem quem vê os inimigos a mais de 30° dela (cosseno 0,87): na frente reta, segue reto.
pub const COS_DESVIO: f32 = 0.87;

// Perseguição. Em Mantineia (418 a.C.) os espartanos lutam longa e teimosamente até pôr o inimigo em
// fuga, mas depois perseguem pouco tempo e pouca distância; parte dos vencidos morre pisoteada ao
// tentar escapar antes de ser cercada (Tucídides 5.72–5.73). Aqui ninguém persegue por regra do
// cenário: quem está calmo e descansado corre atrás do inimigo em fuga que está a até 3 m; quanto
// menor a disciplina, mais rápido sai da fileira. Inimigo de costas não freia nem assusta.
/// Alívio do medo quando todos os inimigos à vista fogem (proporcional à fração). Estimativa.
pub const ALIVIO_VITORIA: f32 = 0.3;

/// Raio dos vizinhos imediatos.
pub const RAIO_PERTO: f32 = 1.5;
/// Lado da célula do resumo do campo.
pub const CELULA_CAMPO: f32 = 5.0;
/// Cada homem pensa a cada 3 passos (10 vezes por segundo, perto do tempo de reação humano de 0,1 a
/// 0,3 s), em vez de 30. Os homens se revezam pelo índice, para o custo ficar igual em todo passo.
pub const PENSA_A_CADA: u64 = 3;
pub const DT_PENSAR: f32 = DT * PENSA_A_CADA as f32;

/// Resultado do pensamento de um homem num passo.
#[derive(Clone, Copy, Default)]
pub(crate) struct Pensamento {
    pub alvo_vx: f32,
    pub alvo_vy: f32,
    pub esforco: f32,
    pub empurra: bool,
    pub medo: f32,
    pub desgaste: f32,
    pub fuga: u8,
    pub quer_golpe: bool,
    pub mira_x: f32,
    pub mira_y: f32,
    pub recuo: u8,
    /// Versão da ordem da companhia que ele passa a seguir (2c); 0 se nada mudou.
    pub aprende: u16,
    pub olha: f32,
    pub alerta: bool,
}

/// Resumo de uma célula de 5 m para um lado.
#[derive(Clone, Copy, Default)]
pub(crate) struct Celula {
    pub em_pe: u32,
    pub caidos: u32,
    pub fugindo: u32,
    pub sx: f32,
    pub sy: f32,
}

#[derive(Default)]
pub(crate) struct Campo {
    x0: f32,
    y0: f32,
    larg: usize,
    alt: usize,
    celulas: Vec<[Celula; 2]>,
    /// Barulho em cada célula (potência relativa, ver `sinal.rs`), só quando há companhias.
    ruido: Vec<f32>,
    luta: Vec<(f32, f32, f32)>,
}

impl Campo {
    fn celula_de(&self, x: f32, y: f32) -> (usize, usize) {
        let gx = (((x - self.x0) / CELULA_CAMPO).max(0.0) as usize).min(self.larg - 1);
        let gy = (((y - self.y0) / CELULA_CAMPO).max(0.0) as usize).min(self.alt - 1);
        (gx, gy)
    }

    /// Monta o resumo, em ordem de índice (determinístico).
    pub fn montar(&mut self, b: &Batalha) {
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for i in 0..b.homens() {
            x0 = x0.min(b.x[i]);
            y0 = y0.min(b.y[i]);
            x1 = x1.max(b.x[i]);
            y1 = y1.max(b.y[i]);
        }
        if b.homens() == 0 {
            (x0, y0, x1, y1) = (0.0, 0.0, 0.0, 0.0);
        }
        self.x0 = x0;
        self.y0 = y0;
        self.larg = ((x1 - x0) / CELULA_CAMPO) as usize + 1;
        self.alt = ((y1 - y0) / CELULA_CAMPO) as usize + 1;
        self.celulas.clear();
        self.celulas.resize(self.larg * self.alt, [Celula::default(); 2]);
        for i in 0..b.homens() {
            let (gx, gy) = self.celula_de(b.x[i], b.y[i]);
            let c = &mut self.celulas[gy * self.larg + gx][b.lado[i] as usize & 1];
            if b.postura[i] == EM_PE && b.condicao[i] == CONSCIENTE {
                c.em_pe += 1;
                c.sx += b.x[i];
                c.sy += b.y[i];
                if b.fuga[i] != 0 {
                    c.fugindo += 1;
                }
            } else {
                c.caidos += 1;
            }
        }
        if b.companhias.is_empty() {
            self.ruido.clear();
        } else {
            self.montar_ruido();
        }
    }

    /// Companheiros firmes (sem fugir) e caídos na célula deste ponto; zero fora do campo.
    pub fn no_caminho(&self, x: f32, y: f32, lado: usize) -> u32 {
        if x < self.x0 || y < self.y0 || x >= self.x0 + self.larg as f32 * CELULA_CAMPO || y >= self.y0 + self.alt as f32 * CELULA_CAMPO {
            return 0;
        }
        let (gx, gy) = self.celula_de(x, y);
        let c = &self.celulas[gy * self.larg + gx][lado];
        (c.em_pe - c.fugindo + c.caidos) as u32
    }

    /// Barulho no ponto: o fundo mais o de quem luta. Sem companhias, só o fundo.
    pub fn ruido_em(&self, x: f32, y: f32) -> f32 {
        if self.ruido.is_empty() {
            return crate::sinal::FUNDO;
        }
        let (gx, gy) = self.celula_de(x, y);
        self.ruido[gy * self.larg + gx]
    }

    /// Barulho por célula: cada célula com homens firmes dos dois lados é luta (2 × o menor dos dois
    /// lados, lutando no meio da célula); a potência de cada uma cai com o quadrado da distância.
    fn montar_ruido(&mut self) {
        self.luta.clear();
        for gy in 0..self.alt {
            for gx in 0..self.larg {
                let c = &self.celulas[gy * self.larg + gx];
                let n = c[0].em_pe.min(c[1].em_pe) * 2;
                if n > 0 {
                    let (cx, cy) = (self.x0 + (gx as f32 + 0.5) * CELULA_CAMPO, self.y0 + (gy as f32 + 0.5) * CELULA_CAMPO);
                    self.luta.push((cx, cy, n as f32 * crate::sinal::LUTADOR_1M));
                }
            }
        }
        self.ruido.clear();
        self.ruido.resize(self.larg * self.alt, crate::sinal::FUNDO);
        if self.luta.is_empty() {
            return;
        }
        for gy in 0..self.alt {
            for gx in 0..self.larg {
                let (cx, cy) = (self.x0 + (gx as f32 + 0.5) * CELULA_CAMPO, self.y0 + (gy as f32 + 0.5) * CELULA_CAMPO);
                let mut r = crate::sinal::FUNDO;
                for &(lx, ly, p) in &self.luta {
                    let (dx, dy) = (lx - cx, ly - cy);
                    r += crate::sinal::a_distancia(p, dx * dx + dy * dy);
                }
                self.ruido[gy * self.larg + gx] = r;
            }
        }
    }

    /// Soma das 3 × 3 células em volta de (x, y), para os dois lados.
    pub fn vista(&self, x: f32, y: f32) -> [Celula; 2] {
        let mut v = [Celula::default(); 2];
        if self.celulas.is_empty() {
            return v;
        }
        let (cx, cy) = self.celula_de(x, y);
        for gy in cy.saturating_sub(1)..=(cy + 1).min(self.alt - 1) {
            for gx in cx.saturating_sub(1)..=(cx + 1).min(self.larg - 1) {
                for (l, c) in self.celulas[gy * self.larg + gx].iter().enumerate() {
                    v[l].em_pe += c.em_pe;
                    v[l].caidos += c.caidos;
                    v[l].fugindo += c.fugindo;
                    v[l].sx += c.sx;
                    v[l].sy += c.sy;
                }
            }
        }
        v
    }
}

/// Cansaço novo do homem i depois de um passo, pela fração da força disponível que ele usou.
pub(crate) fn cansar(cansaco: f32, uso: f32, em_pe: bool) -> f32 {
    if uso > FRACAO_SEM_CANSACO && em_pe {
        (cansaco + DT / resistencia_s(uso)).min(1.0)
    } else {
        (cansaco - DT / RECUPERACAO_S).max(0.0)
    }
}

impl Batalha {
    /// O que o homem i quer fazer neste passo.
    pub(crate) fn pensar(&self, i: usize) -> Pensamento {
        if !(self.passo + i as u64).is_multiple_of(PENSA_A_CADA) {
            // Não é a vez dele: mantém a vontade do último pensamento.
            return Pensamento {
                alvo_vx: self.alvo_vx[i],
                alvo_vy: self.alvo_vy[i],
                esforco: self.esforco[i],
                empurra: self.empurra[i],
                medo: self.medo[i],
            desgaste: self.desgaste[i],
                fuga: self.fuga[i],
                quer_golpe: self.quer_golpe[i],
                mira_x: self.mira_x[i],
                mira_y: self.mira_y[i],
                recuo: self.recuo[i],
                aprende: 0,
            olha: self.olha[i],
            alerta: self.alerta[i],
            };
        }
        let mut p = Pensamento {
            alvo_vx: 0.0,
            alvo_vy: 0.0,
            esforco: 0.0,
            empurra: false,
            medo: self.medo[i],
            desgaste: self.desgaste[i],
            fuga: self.fuga[i],
            quer_golpe: false,
            mira_x: 0.0,
            mira_y: 0.0,
            recuo: 0,
            aprende: 0,
            olha: self.olha[i],
            alerta: self.alerta[i],
        };
        if self.postura[i] == CAIDO || self.condicao[i] != CONSCIENTE {
            p.fuga = 0;
            return p;
        }

        let f = &self.fichas[i].tracos;
        let lado = self.lado[i] as usize & 1;
        let (xi, yi) = (self.x[i], self.y[i]);
        // A ordem: a da companhia (frente, velocidade com sinal, correção para o lugar) ou, fora de
        // companhia, a do cenário (velocidade desejada).
        let da_companhia = self.ordem_da_companhia(i);
        let (ux, uy, v_ordem, esforco_ordem, empurra_ordem, persegue, correcao) = match &da_companhia {
            Some(o) => (o.frente.0, o.frente.1, o.v, o.esforco, o.empurra, o.persegue, o.correcao),
            None => {
                let (ox, oy) = (self.ordem_vx[i], self.ordem_vy[i]);
                let v = (ox * ox + oy * oy).sqrt();
                let (ux, uy) = if v > 1e-6 { (ox / v, oy / v) } else { (self.fx[i], self.fy[i]) };
                (ux, uy, v, self.ordem_esforco[i], self.ordem_empurra[i], true, (0.0, 0.0))
            }
        };

        // Vizinhos imediatos: quantos companheiros, quantos fugindo, quantos amigos.
        let (mut companheiros, mut fugindo) = (0u32, 0u32);
        let mut contagio = 0.0f32;
        // Espaço próprio: para onde se afastar de quem está perto demais.
        let (mut folga_x, mut folga_y) = (0.0f32, 0.0f32);
        let (mut frente_recua, mut frente_parada) = (false, false);
        let mut tem_frente = false;
        // Quanto o companheiro da frente deixa andar: velocidade dele mais a folga até a distância da ordem.
        let espaco = da_companhia.as_ref().map_or(crate::comando::ESPACO_DENSO, |o| o.espaco);
        let mut teto_fila = f32::MAX;
        let mut palavra = (0u16, 0.0f32);
        self.grade.vizinhos(xi, yi, 1, |j| {
            if j == i || self.lado[j] != self.lado[i] || self.postura[j] != EM_PE || self.condicao[j] != CONSCIENTE {
                return;
            }
            let (dx, dy) = self.rel(i, j);
            if dx * dx + dy * dy < RAIO_PERTO * RAIO_PERTO {
                companheiros += 1;
                let d = (dx * dx + dy * dy).sqrt();
                let quer = ESPACO_PROPRIO * espaco;
                if d > 1e-3 && d < quer {
                    folga_x += dx / d * (quer - d);
                    folga_y += dy / d * (quer - d);
                }
                if self.companhia[j] == self.companhia[i] && self.ordem_versao[j] > palavra.0 {
                    palavra = (self.ordem_versao[j], dx * dx + dy * dy);
                }
                if self.fuga[j] != 0 {
                    fugindo += 1;
                    contagio += if self.companhia[j] == self.companhia[i] { 1.0 } else { ESTRANHO };
                }
                // Companheiro logo à frente (na direção da ordem), recuando.
                let adiante = -(dx * ux + dy * uy);
                let lateral = (dx * uy - dy * ux).abs();
                if adiante > 0.0 && lateral < self.ombro[i] + self.raio[i] + self.ombro[j] + self.raio[j] {
                    tem_frente = true;
                    let vj = self.vx[j] * ux + self.vy[j] * uy;
                    teto_fila = teto_fila.min(vj.max(0.0) + (adiante - espaco) / crate::corpo::INTERVALO_T);
                    frente_recua |= self.recuo[j] != 0;
                    frente_parada |= self.recuo[j] != 0 && adiante < 1.5 * espaco;
                }
            }
        });
        let mut amigos = 0u32;
        for &a in &self.amigos[i] {
            if a == u32::MAX {
                break;
            }
            let a = a as usize;
            if self.postura[a] == EM_PE && self.condicao[a] == CONSCIENTE {
                let (dx, dy) = self.rel(i, a);
                if dx * dx + dy * dy < RAIO_PERTO * RAIO_PERTO {
                    amigos += 1;
                }
            }
        }

        // O recuo do companheiro da frente só segura quem está perto da luta; atrás, ele não trava a fila.
        // O que se vê em volta (15 m).
        let vista = self.campo.vista(xi, yi);
        let (meus, deles) = (vista[lado], vista[1 - lado]);
        let vistos = (meus.em_pe + meus.caidos).max(1) as f32;

        // Inimigo mais perto à frente (só procura quando há inimigo à vista).
        let mut dist_inimigo = f32::MAX;
        let mut flanco = false;
        let alcance = self.alcance[i];
        let mut alcance_dele = alcance;
        let mut mira: Option<(f32, f32, f32)> = None;
        let mut perseguido: Option<(f32, f32, f32)> = None;
        let mut firme: Option<(f32, f32, f32)> = None;
        if deles.em_pe > 0 {
            let (fxi, fyi) = (self.fx[i], self.fy[i]);
            self.grade.vizinhos(xi, yi, 3, |j| {
                if self.lado[j] == self.lado[i] || self.postura[j] != EM_PE || self.condicao[j] == MORTO {
                    return;
                }
                let (dx, dy) = self.rel(j, i);
                let d = (dx * dx + dy * dy).sqrt();
                if self.fuga[j] != 0 {
                    if d > 1e-3 && perseguido.is_none_or(|(_, _, m)| d < m) {
                        perseguido = Some((dx / d, dy / d, d));
                    }
                } else {
                    if d > 1e-3 && firme.is_none_or(|(_, _, m)| d < m) {
                        firme = Some((dx / d, dy / d, d));
                        alcance_dele = self.alcance[j];
                    }
                    flanco |= d < DIST_FREIO && dx * ux + dy * uy < COS_FLANCO * d;
                    if dx * ux + dy * uy > 0.0 {
                        dist_inimigo = dist_inimigo.min(d);
                    }
                }
                if d > 1e-3 && d < alcance + 0.3 && (dx * fxi + dy * fyi) / d > crate::combate::COS_MIRA && mira.is_none_or(|(_, _, m)| d < m) {
                    mira = Some((dx / d, dy / d, d));
                }
            });
        }

        // Envolvimento. As alas passam da linha inimiga e a que sobra começa a cercar (Tucídides 5.71–5.73).
        // Sem ordem que mande virar (etapa 2), cada um faz o que vê: sem inimigo firme a até 3 m e sem
        // companheiro logo à frente na fila, vai na direção dos inimigos à vista (15 m) em vez de seguir
        // reto. Quem passa da ponta da linha inimiga vira para o flanco dela; os de trás seguem a fila.
        // (Virar para o inimigo do lado foi testado e desfeito: no aperto, quem vira de lado é esmagado
        // pelo peito e o sufocamento volta a ser metade das mortes.)
        let (mut ux_f, mut uy_f, dist_frente) = (ux, uy, dist_inimigo);
        if firme.is_none() && !tem_frente && deles.em_pe > deles.fugindo {
            let n = deles.em_pe as f32;
            let (cx, cy) = (deles.sx / n - xi, deles.sy / n - yi);
            let dc = (cx * cx + cy * cy).sqrt();
            if dc > 1e-3 && (cx * ux + cy * uy) / dc < COS_DESVIO {
                (ux_f, uy_f) = (cx / dc, cy / dc);
            }
        }

        // Alguém caído logo à frente, ou logo atrás (para quem recua de costas).
        let (mut caido_perto, mut caido_atras) = (false, false);
        self.grade_caidos.vizinhos(xi, yi, 1, |k| {
            let (dx, dy) = self.rel(k, i);
            let adiante = dx * ux + dy * uy;
            let alc = DIST_CUIDADO + self.altura[k] * 0.5;
            if dx * dx + dy * dy < alc * alc {
                caido_perto |= adiante > -CAIDO_RAIO;
                caido_atras |= adiante < CAIDO_RAIO;
            }
        });

        // Desgaste: cresce com o que ele vive na luta; a coragem segura uma parte.
        let gasto = if dist_inimigo < DIST_FREIO { GASTA_CONTATO } else { 0.0 }
            + if deles.em_pe > deles.fugindo { GASTA_VISTA } else { 0.0 }
            + if flanco { GASTA_FLANCO } else { 0.0 }
            + GASTA_QUEDA * (meus.caidos as f32 / vistos)
            + GASTA_DOR * self.dor[i];
        p.desgaste = (p.desgaste + gasto * (1.3 - f.coragem) * DT_PENSAR).min(1.0);
        if deles.em_pe == 0 {
            p.desgaste -= p.desgaste * (DT_PENSAR / REFAZ_ANIMO_S);
        }

        // Medo: alvo pelas ameaças, puxado pela coragem; alívio dos amigos.
        // Ser empurrado para trás: só o recuo que ele não quis (velocidade além da desejada, para trás).
        let recuo = (-((self.vx[i] - self.alvo_vx[i]) * self.fx[i] + (self.vy[i] - self.alvo_vy[i]) * self.fy[i])).max(0.0);
        let ameaca = PESO_DOR * self.dor[i]
            + PESO_PRESSAO * ((self.carga_peito[i] - 300.0).max(0.0) / 1000.0)
            + PESO_FUGA_PERTO * (contagio / companheiros.max(VIZINHOS_CHEIO) as f32)
            + PESO_FUGA_VISTA * (meus.fugindo as f32 / meus.em_pe.max(1) as f32)
            + PESO_QUEDA * (meus.caidos as f32 / vistos)
            + if dist_inimigo < DIST_FREIO { PESO_INIMIGO } else { 0.0 }
            + PESO_RECUO * recuo
            + if flanco { PESO_FLANCO } else { 0.0 }
            + PESO_DESGASTE * p.desgaste
            + if meus.em_pe < 5 { PESO_SOZINHO } else { 0.0 }
            + if self.companhia[i] != u16::MAX && self.comandante(self.companhia[i] as usize).is_none() {
                PESO_SEM_CHEFE
            } else {
                0.0
            };
        let vitoria = deles.fugindo as f32 / deles.em_pe.max(1) as f32;
        let alvo_medo = (ameaca * (1.3 - f.coragem)
            - ALIVIO_AMIGO * amigos.min(3) as f32
            - ALIVIO_RAIVA * self.raiva[i]
            - ALIVIO_VITORIA * vitoria)
            .clamp(0.0, 1.0);
        let tau = if alvo_medo > p.medo { MEDO_SOBE_S } else { MEDO_DESCE_S };
        p.medo += (alvo_medo - p.medo) * (DT_PENSAR / tau).min(1.0);

        // Fuga: entra acima do limiar; sai quando acalma e não vê inimigo.
        let limiar = limiar_fuga(f.disciplina);
        if p.fuga == 0 && p.medo > limiar {
            p.fuga = 1;
        } else if p.fuga != 0 && p.medo < FIM_FUGA * limiar && deles.em_pe == 0 {
            p.fuga = 0;
        }

        // 2c e 2d: ouvir a ordem e obedecer. Quem foge não ouve.
        if p.fuga == 0 && self.companhia[i] != u16::MAX {
            p.aprende = self.ouvir(i, palavra, dist_inimigo >= DIST_FREIO, p.medo > MEDO_PAUSA * limiar, f.disciplina);
        }

        if p.fuga != 0 {
            p.recuo = 0;
            // Longe da companhia e sem inimigo à vista, para de correr. Também impede o campo de crescer sem fim.
            if deles.em_pe == 0 && self.companhia[i] != u16::MAX {
                let (cx, cy) = self.centro_firme[lado];
                if (cx - xi) * ux + (cy - yi) * uy > A_SALVO_M * (0.6 + 0.9 * ficha::sorteio::Sorteio::novo(self.semente ^ 0x5A1F ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)).unif()) {
                    // Sem esforço as pernas não freiam.
                    p.esforco = 0.5;
                    return p;
                }
            }
            // Corre para longe do inimigo que vê; sem inimigo à vista, para trás.
            let (mut dx, mut dy) = (-ux, -uy);
            if deles.em_pe > 0 {
                let n = deles.em_pe as f32;
                let (cx, cy) = (deles.sx / n, deles.sy / n);
                let (ax, ay) = (xi - cx, yi - cy);
                let d = (ax * ax + ay * ay).sqrt();
                if d > 1e-3 {
                    (dx, dy) = (ax / d, ay / d);
                }
            }
            // Cada um escolhe o próprio rumo, até uns 25° para o lado: a fuga se espalha em vez de virar fila.
            let l = 0.45 * (2.0 * ficha::sorteio::Sorteio::novo(self.semente ^ 0xF06A ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)).unif() - 1.0);
            let (ax, ay) = (dx + dy * l, dy - dx * l);
            let m = (ax * ax + ay * ay).sqrt();
            (dx, dy) = (ax / m, ay / m);
            // Vê companheiros parados no caminho e desvia para onde há menos gente (até 10 m para cada lado).
            let livre = |l: f32| {
                [5.0f32, 10.0].iter().map(|&a| self.campo.no_caminho(xi + dx * a + dy * l, yi + dy * a - dx * l, lado)).sum::<u32>()
            };
            let reto = livre(0.0);
            // Já no meio deles, sai pelo caminho mais curto.
            if reto > 3 && companheiros - fugindo < 3 {
                let (n, l) = [5.0f32, -5.0, 10.0, -10.0].iter().map(|&l| (livre(l), l)).min_by_key(|&(n, _)| n).expect("lados");
                if n < reto {
                    let (ax, ay) = (dx * 5.0 + dy * l, dy * 5.0 - dx * l);
                    let m = (ax * ax + ay * ay).sqrt();
                    (dx, dy) = (ax / m, ay / m);
                }
            }
            // Em cima de um companheiro, freia e força passagem em vez de derrubar.
            // Caído bem no caminho: passa por cima com cuidado, senão cada queda derruba a fila inteira.
            let caido_no_caminho = if dx * ux + dy * uy > 0.0 { caido_perto } else { caido_atras };
            let v = if caido_no_caminho {
                V_CUIDADO
            } else if companheiros > fugindo || companheiros >= 3 {
                V_PASSA
            } else {
                V_CORRIDA
            };
            p.alvo_vx = dx * v;
            p.alvo_vy = dy * v;
            p.esforco = 1.0;
            p.empurra = true;
            return p;
        }

        frente_recua &= firme.is_some();
        // Pulso de luta: recua para fora do alcance, descansa e volta.
        let ao_alcance = dist_frente < alcance_dele.max(alcance);
        let em_contato = dist_frente < alcance_dele.max(alcance) + FOLGA_PAUSA;
        let precisa = self.cansaco[i] > CANSACO_PAUSA || p.medo > MEDO_PAUSA * limiar || self.dor[i] > DOR_PAUSA;
        let descansado =
            self.cansaco[i] < CANSACO_VOLTA && p.medo < MEDO_VOLTA * limiar && self.dor[i] < DOR_PAUSA;
        p.recuo = if self.recuo[i] == 0 {
            ((em_contato && precisa) || frente_recua) as u8
        } else {
            (!descansado || frente_recua) as u8
        };
        // A ordem de recuar vale mais que a pausa: ele já ia sair.
        if v_ordem < 0.0 {
            p.recuo = 0;
        }
        // Cada um procura espaço para usar a arma, em vez de ficar colado na fila.
        let (folga_x, folga_y) = {
            let m = (folga_x * folga_x + folga_y * folga_y).sqrt() * K_ESPACO;
            let k = if empurra_ordem || da_companhia.is_none() {
                0.0
            } else if m > V_ESPACO {
                K_ESPACO * V_ESPACO / m
            } else {
                K_ESPACO
            };
            (folga_x * k, folga_y * k)
        };
        if p.recuo != 0 {
            p.alvo_vx = folga_x;
            p.alvo_vy = folga_y;
            // Longe do alcance, continua indo de lado para o seu lugar na formação.
            if !ao_alcance {
                let l = correcao.0 * uy - correcao.1 * ux;
                p.alvo_vx += uy * l;
                p.alvo_vy -= ux * l;
            }
            // De frente para o inimigo, dá passos para trás até sair do alcance; depois para e respira.
            if em_contato {
                // De costas, pisa com cuidado se há caído atrás.
                let v = if caido_atras { V_CUIDADO } else { V_RECUO };
                p.alvo_vx = -ux_f * v;
                p.alvo_vy = -uy_f * v;
            }
            p.esforco = 0.3;
            p.empurra = false;
            return p;
        }

        // Persegue o inimigo em fuga mais perto, se nenhum inimigo firme está logo à frente.
        // Senão segue a ordem e freia perto do inimigo. Pisa com cuidado perto de caídos.
        // Recuando por ordem (v < 0), anda de costas, de frente para o inimigo.
        // Quanto mais disciplina, mais cedo volta para os companheiros.
        let perto_dos_seus = self.companhia[i] == u16::MAX || {
            let c = &self.companhias[self.companhia[i] as usize];
            let alc = PERSEGUE_M * (1.5 - f.disciplina);
            (xi - c.ox) * (xi - c.ox) + (yi - c.oy) * (yi - c.oy) < alc * alc
        };
        // Com muita gente já em volta, não se junta ao bolo.
        let persegue_agora = persegue && perto_dos_seus && companheiros < BOLO && perseguido.is_some() && !precisa && dist_frente >= DIST_FREIO;
        let (dir, mut v) = match perseguido {
            Some((px, py, _)) if persegue_agora => {
                let v0 = v_ordem.max(0.0);
                ((px, py), v0 + (V_CORRIDA - v0).max(0.0) * (1.0 - f.disciplina))
            }
            _ if v_ordem < 0.0 => ((ux, uy), v_ordem),
            _ => {
                let mut v = v_ordem;
                if dist_frente < DIST_FREIO {
                    v = v.min(V_CONTATO + (v_ordem - V_CONTATO).max(0.0) * (dist_frente / DIST_FREIO));
                }
                ((ux_f, uy_f), v)
            }
        };
        if caido_perto && v > 0.0 {
            v = v.min(V_CUIDADO);
        }
        if caido_atras && v < 0.0 {
            v = v.max(-V_CUIDADO);
        }
        p.alvo_vx = dir.0 * v;
        p.alvo_vy = dir.1 * v;
        // Correção para o lugar na companhia, longe do inimigo e sem perseguir.
        if !persegue_agora && dist_frente >= DIST_FREIO {
            p.alvo_vx += correcao.0;
            p.alvo_vy += correcao.1;
        } else if v_ordem < 0.0 && correcao.0 * ux + correcao.1 * uy < 0.0 {
            // Saindo da luta por ordem, pode descer para o lugar mesmo com inimigo perto.
            p.alvo_vx += correcao.0;
            p.alvo_vy += correcao.1;
        }
        // Fora do alcance das armas, mas perto do inimigo: não volta nem avança, só fecha de lado a linha.
        if !persegue_agora && da_companhia.is_some() && v_ordem >= 0.0 && dist_frente < DIST_FREIO && !ao_alcance {
            let l = correcao.0 * uy - correcao.1 * ux;
            p.alvo_vx += uy * l;
            p.alvo_vy -= ux * l;
        }
        // Quem está longe da luta não é estátua: muda o peso de perna, desalinha, olha em volta, e o medo ou
        // a coragem o afastam ou aproximam da frente. Cada um no seu tempo.
        p.olha = 0.0;
        p.alerta = dist_frente < DIST_FREIO;
        if da_companhia.is_some() && !persegue_agora && dist_frente >= DIST_FREIO {
            let (a, b, vira) = self.inquieto(i);
            let solto = INQUIETO_M * (1.4 - f.disciplina);
            let (l, d) = (a * solto, b * solto + CORAGEM_M * (f.coragem - 0.5) - MEDO_M * p.medo);
            p.alvo_vx += (uy * l + ux * d) * crate::comando::K_LUGAR;
            p.alvo_vy += (-ux * l + uy * d) * crate::comando::K_LUGAR;
            if v_ordem == 0.0 {
                p.olha = vira;
            }
        }
        p.alvo_vx += folga_x;
        p.alvo_vy += folga_y;
        // Quem está preso atrás de um companheiro que parou, longe do inimigo, passa pelo lado.
        if frente_parada && firme.is_none() && v_ordem > 0.0 && !empurra_ordem {
            let l = if i % 2 == 0 { V_ESPACO } else { -V_ESPACO };
            p.alvo_vx += uy * l;
            p.alvo_vy -= ux * l;
        }
        // Perna ferida: manca.
        let perna = self.perna_ferida(i);
        p.alvo_vx *= 1.0 - perna;
        p.alvo_vy *= 1.0 - perna;
        // Sem ordem de empurrar em massa, cada um guarda a distância da formação até o da frente (avança
        // quando abre lugar) e para à distância de lutar com a lança, mais perto quanto mais coragem.
        if !empurra_ordem && !persegue_agora {
            let mut teto = teto_fila;
            if dist_frente < DIST_FREIO {
                teto = teto.min((dist_frente - alcance * (1.0 - PERTO_CORAGEM * f.coragem)) / crate::corpo::INTERVALO_T);
            }
            let ao_longo = p.alvo_vx * ux + p.alvo_vy * uy;
            let teto = teto.max(0.0);
            if ao_longo > teto {
                p.alvo_vx -= ux * (ao_longo - teto);
                p.alvo_vy -= uy * (ao_longo - teto);
            }
        }
        p.esforco = (esforco_ordem * (0.6 + 0.4 * f.coragem) * (1.0 - 0.8 * p.medo) * (1.0 - 0.6 * self.cansaco[i]))
            .clamp(0.0, 1.0);
        p.empurra = empurra_ordem;
        if let Some((mx, my, _)) = mira {
            p.quer_golpe = true;
            p.mira_x = mx;
            p.mira_y = my;
        }
        p
    }
}

impl Batalha {
    /// Para onde o homem que espera quer se ajeitar agora (de lado e para a frente, -1 a 1) e quanto vira
    /// a cabeça (rad). Muda a cada 4 a 12 s, em tempo próprio de cada um.
    fn inquieto(&self, i: usize) -> (f32, f32, f32) {
        let mut s = ficha::sorteio::Sorteio::novo(self.semente ^ 0x1E57 ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let dura = 4.0 + 8.0 * s.unif();
        let vez = ((self.tempo() + 12.0 * s.unif()) / dura) as u64;
        let mut s = ficha::sorteio::Sorteio::novo(self.semente ^ 0x0A1B ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (vez << 40));
        let (a, b) = (2.0 * s.unif() - 1.0, 2.0 * s.unif() - 1.0);
        let vira = if s.unif() < 0.4 { OLHA_RAD * (2.0 * s.unif() - 1.0) } else { 0.0 };
        (a, b, vira)
    }

    /// 2c: ouve o comandante (voz de comando) ou um vizinho da companhia (passar a palavra), se o sinal
    /// fica acima do barulho. 2d: obedecer leva tempo (mais para quem tem pouca disciplina), e com medo
    /// ninguém aceita uma ordem de avançar. Devolve a versão que passa a seguir (0 se nada muda).
    fn ouvir(&self, i: usize, palavra: (u16, f32), livre: bool, com_medo: bool, disciplina: f32) -> u16 {
        use crate::sinal::*;
        let c = self.companhia[i] as usize;
        let minha = self.ordem_versao[i];
        let ruido = self.campo.ruido_em(self.x[i], self.y[i]);
        let mut nova = minha;
        if let Some(k) = self.comandante(c) {
            let kv = self.ordem_versao[k];
            if k != i && kv > nova {
                let (dx, dy) = self.rel(k, i);
                if a_distancia(VOZ_1M, dx * dx + dy * dy) >= LIMIAR_FALA * ruido {
                    nova = kv;
                }
            }
        }
        let comp = &self.companhias[c];
        // O corneteiro da companhia repete o toque: só diz ordem de movimento, não a forma.
        if comp.toque_versao > nova && comp.corneteiro != crate::comando::NENHUM && self.tempo() < comp.toque_ate {
            let (antes, tocada) = (&comp.ordens[minha as usize], &comp.ordens[comp.toque_versao as usize]);
            let (dx, dy) = self.rel(comp.corneteiro as usize, i);
            if (antes.filas == tocada.filas
                && antes.espaco == tocada.espaco
                || tocada.ensaiada)
                && a_distancia(CORNETA_1M, dx * dx + dy * dy) >= LIMIAR_TOQUE * ruido
            {
                nova = comp.toque_versao;
            }
        }
        // O estandarte não depende do barulho, só dos olhos: quem tem inimigo perto só vê o que está
        // à frente; os outros olham em volta.
        if comp.estandarte != crate::comando::NENHUM {
            let e = comp.estandarte as usize;
            let ev = self.ordem_versao[e];
            if ev > nova && e != i {
                let (dx, dy) = self.rel(e, i);
                if dx * dx + dy * dy < VE_ESTANDARTE * VE_ESTANDARTE
                    && (livre || dx * self.fx[i] + dy * self.fy[i] > 0.0)
                    && self.sorte(i, 9) < P_OLHA
                {
                    nova = ev;
                }
            }
        }
        if palavra.0 > nova && a_distancia(VOZ_VIZINHO_1M, palavra.1) >= LIMIAR_FALA * ruido && self.sorte(i, 7) < P_PASSA {
            nova = palavra.0;
        }
        if nova <= minha {
            return 0;
        }
        let comp = &self.companhias[c];
        let (antes, depois) = (&comp.ordens[minha as usize], &comp.ordens[nova as usize]);
        if com_medo && depois.v > antes.v + 0.05 {
            return 0;
        }
        if self.sorte(i, 8) > 0.3 + 0.7 * disciplina {
            return 0;
        }
        nova
    }
}
