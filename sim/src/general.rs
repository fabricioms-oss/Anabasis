//! O general que comanda sozinho (o vermelho, no jogo). Vê o campo todo, como o jogador, e manda pelos
//! mesmos meios (`ordenar`): corneta e mensageiro, com o mesmo atraso e as mesmas perdas. Só dá ordens
//! às companhias; quem luta, cansa e foge continua sendo cada homem.
//!
//! O que ele sabe fazer: escolher qual ala reforça, abrir as pontas da linha para passar da linha
//! inimiga (ou para não ser passado) e virar para o flanco as companhias que ficaram sem ninguém à
//! frente. Em Mantineia as alas passam da linha inimiga e a que sobra começa a cercar (Tucídides
//! 5.71–5.73). Intervalos, distâncias e larguras são estimativas.

use crate::comando::{Ordem, FILAS_POR_COMPANHIA, GENERAL, NENHUM};
use crate::{Batalha, HZ};

/// De quanto em quanto tempo o general olha o campo e decide, s.
pub const DECIDE_S: u64 = 5;
/// Espera antes de mandar outra ordem de forma à mesma companhia, s.
pub const ESPERA_S: f32 = 30.0;
/// Uma ponta da linha não fica com menos fileiras que isto.
pub const FUNDO_MINIMO: usize = 7;
/// Quer passar da ponta inimiga por isto, m; do lado que não reforça, só não quer ser passado.
pub const SOBRA_FORTE: f32 = 8.0;
pub const SOBRA_FRACA: f32 = -1.0;
/// Companhia sem inimigo à frente vira para o flanco quando pelo menos `MIN_FLANCO` inimigos firmes a
/// até `VE_FLANCO` m já ficaram `PASSOU` m para trás da primeira fileira dela.
pub const VE_FLANCO: f32 = 60.0;
pub const PASSOU: f32 = 5.0;
pub const MIN_FLANCO: usize = 20;
/// Menos inimigos firmes que isto na faixa à frente contam como ninguém.
pub const VAZIO: usize = 10;
/// Velocidade de quem está virando para o flanco, m/s.
pub const V_FLANCO: f32 = 1.0;

/// O que o general guarda entre uma decisão e outra.
#[derive(Clone, Debug, Default)]
pub struct Plano {
    /// -1 reforça a ponta esquerda dele, 1 a direita, 0 as duas.
    pub ala: i8,
    pub decidido: bool,
    /// Quando pode mandar forma de novo a cada companhia, s.
    pub livre_em: Vec<f32>,
}

impl Batalha {
    /// Liga o general automático de um lado.
    pub fn comandar_sozinho(&mut self, lado: u8) {
        self.planos[lado as usize] = Some(Plano { livre_em: vec![0.0; self.companhias.len()], ..Default::default() });
    }

    /// A companhia é a ponta da linha do seu lado? -1 ponta esquerda, 1 ponta direita (de quem olha
    /// para a frente dela), 0 tem vizinha dos dois lados.
    pub fn ponta(&self, c: usize) -> i8 {
        let eu = &self.companhias[c];
        let (mut esq, mut dir) = (false, false);
        for (k, v) in self.companhias.iter().enumerate() {
            // Companhia desfeita (menos de um quinto firme) não conta como vizinha.
            let firmes = self.soma_companhia.get(k).map_or(v.homens, |s| s.2);
            if k == c || v.lado != eu.lado || firmes * 5 < v.homens {
                continue;
            }
            let l = (v.ox - eu.ox) * eu.fy - (v.oy - eu.oy) * eu.fx;
            esq |= l < 0.0;
            dir |= l > 0.0;
        }
        match (esq, dir) {
            (false, true) => -1,
            (true, false) => 1,
            _ => 0,
        }
    }

    /// A ordem de mudar a largura para `filas`. A ponta da linha abre só pelo lado de fora, sem entrar na
    /// vizinha.
    pub fn ordem_de_largura(&self, c: usize, filas: u16) -> Ordem {
        let mut o = self.companhias[c].mandada;
        o.filas = filas;
        if o.abre == 0 {
            o.abre = self.ponta(c);
        }
        o
    }

    pub(crate) fn generais_passo(&mut self) {
        if !self.passo.is_multiple_of(DECIDE_S * HZ as u64) {
            return;
        }
        for lado in 0..2u8 {
            if let Some(mut plano) = self.planos[lado as usize].take() {
                let g = self.general[lado as usize];
                if g != NENHUM && self.apto(g as usize) {
                    self.decidir(lado, g as usize, &mut plano);
                }
                self.planos[lado as usize] = Some(plano);
            }
        }
    }

    fn decidir(&mut self, lado: u8, g: usize, plano: &mut Plano) {
        let agora = self.tempo();
        if !plano.decidido {
            plano.decidido = true;
            plano.ala = [-1, 0, 1][((self.sorte(g, 21) * 3.0) as usize).min(2)];
        }
        let inimigos: Vec<(f32, f32)> = (0..self.homens())
            .filter(|&i| self.lado[i] != lado && self.posto[i] != GENERAL && self.apto(i))
            .map(|i| (self.x[i], self.y[i]))
            .collect();
        if inimigos.is_empty() {
            return;
        }
        plano.livre_em.resize(self.companhias.len(), 0.0);
        for c in 0..self.companhias.len() {
            let comp = &self.companhias[c];
            if comp.lado != lado || comp.giro_resta != 0.0 || self.ordem_a_caminho(c) || agora < plano.livre_em[c] {
                continue;
            }
            if self.comandante(c).is_none() {
                continue;
            }
            if comp.linha > 0 {
                if self.reserva_deve_entrar(c) {
                    let o = Ordem { v: 1.3, ..comp.mandada };
                    if self.ordenar(c, o).is_ok() {
                        plano.livre_em[c] = agora + ESPERA_S;
                    }
                }
                continue;
            }
            let m = comp.mandada;
            let (minha_esq, minha_dir) = comp.pontas(&m);
            // Inimigos na faixa à frente, os que ficaram para trás de cada lado, e a ponta da linha deles.
            let (mut a_frente, mut esq, mut dir) = (0usize, 0usize, 0usize);
            let (mut ponta_esq, mut ponta_dir) = (f32::MAX, f32::MIN);
            for &(x, y) in &inimigos {
                let (dx, dy) = (x - comp.ox, y - comp.oy);
                let (adiante, l) = (dx * comp.fx + dy * comp.fy, dx * comp.fy - dy * comp.fx);
                if adiante > -2.0 {
                    ponta_esq = ponta_esq.min(l);
                    ponta_dir = ponta_dir.max(l);
                    a_frente += (l > minha_esq + 1.0 && l < minha_dir - 1.0) as usize;
                } else if adiante < -PASSOU && dx * dx + dy * dy < VE_FLANCO * VE_FLANCO {
                    if l < 0.0 {
                        esq += 1;
                    } else {
                        dir += 1;
                    }
                }
            }
            let ordem = if a_frente < VAZIO {
                if esq + dir < MIN_FLANCO {
                    continue;
                }
                let quarto = std::f32::consts::FRAC_PI_2;
                Ordem { giro: if esq > dir { quarto } else { -quarto }, v: V_FLANCO, ..m }
            } else {
                let ponta = self.ponta(c);
                if ponta == 0 {
                    continue;
                }
                // Quanto falta para passar da ponta inimiga pelo tanto que ele quer deste lado.
                let quer = if plano.ala == 0 || plano.ala == ponta { SOBRA_FORTE } else { SOBRA_FRACA };
                let falta = if ponta > 0 { ponta_dir + quer - minha_dir } else { minha_esq - ponta_esq + quer };
                // Alarga em blocos de 10 filas, até o fundo mínimo.
                let bloco = FILAS_POR_COMPANHIA;
                let mais = (falta / (bloco as f32 * m.espaco)).ceil().max(0.0) as usize;
                let limite = (comp.homens as usize / FUNDO_MINIMO / bloco).min(2);
                let blocos = (m.filas as usize / bloco + mais).min(limite);
                if blocos * bloco <= m.filas as usize {
                    continue;
                }
                self.ordem_de_largura(c, (blocos * bloco) as u16)
            };
            if self.ordenar(c, ordem).is_ok() {
                plano.livre_em[c] = agora + ESPERA_S;
            }
        }
    }
}
