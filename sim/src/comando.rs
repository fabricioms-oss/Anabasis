//! Etapa 2a: cadeia de comando. Cada lado tem um general, um homem de verdade parado atrás do centro
//! do exército, e cada companhia (um bloco de filas da formação) tem um capitão e um segundo, também
//! homens da formação.
//!
//! Fonte: Políbio 6.24 descreve dois centuriões por manípulo; com os dois presentes, o primeiro comanda
//! a metade direita e o segundo a esquerda; se um falta, o outro comanda o todo, para que a unidade
//! nunca fique sem chefe. Aqui o capitão fica na primeira fileira, na ponta direita da companhia, e o
//! segundo na ponta esquerda. Se o capitão cai, desmaia, morre ou foge, o segundo comanda; sem os
//! dois, a companhia segue a última ordem que tinha.
//!
//! A ordem da companhia é o que os homens dela seguem (`ordem_*` de cada homem). Até a 2c, uma ordem
//! nova chega a todos na hora (`ordenar_ja`); na 2c ela passa a viajar (corneta, bandeira, mensageiro,
//! voz) e cada homem segue a última que recebeu.

use crate::{Batalha, CONSCIENTE, EM_PE};

/// Filas por companhia. Com 30 fileiras de fundo, dá 300 homens. Estimativa: perto de um manípulo
/// romano (120 a 160) ou de um sintagma macedônio (256).
pub const FILAS_POR_COMPANHIA: usize = 10;
/// Sem companhia (o general) ou sem comandante.
pub const NENHUM: u32 = u32::MAX;
/// Posto de cada homem: soldado, oficial (capitão ou segundo) ou general.
pub const SOLDADO: u8 = 0;
pub const OFICIAL: u8 = 1;
pub const GENERAL: u8 = 2;
/// Distância do general atrás da última fileira do seu exército, m. Estimativa.
pub const GENERAL_ATRAS: f32 = 30.0;

/// O que a companhia faz: velocidade desejada (m/s, no chão), esforço e se empurra.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ordem {
    pub vx: f32,
    pub vy: f32,
    pub esforco: f32,
    pub empurra: bool,
}

#[derive(Clone, Debug)]
pub struct Companhia {
    pub lado: u8,
    pub capitao: u32,
    pub segundo: u32,
    /// A última ordem dada à companhia.
    pub ordem: Ordem,
}

impl Batalha {
    /// Pode comandar: em pé, acordado e sem fugir.
    pub fn apto(&self, i: usize) -> bool {
        self.postura[i] == EM_PE && self.condicao[i] == CONSCIENTE && self.fuga[i] == 0
    }

    /// Quem comanda a companhia agora: o capitão; se ele não pode, o segundo; sem os dois, ninguém.
    pub fn comandante(&self, c: usize) -> Option<usize> {
        let comp = &self.companhias[c];
        [comp.capitao, comp.segundo]
            .into_iter()
            .filter(|&k| k != NENHUM)
            .map(|k| k as usize)
            .find(|&k| self.apto(k))
    }

    /// Companhias sem ninguém para comandar.
    pub fn sem_comando(&self) -> usize {
        (0..self.companhias.len()).filter(|&c| self.comandante(c).is_none()).count()
    }

    /// Provisório até a 2c: a ordem chega na hora a todos os homens da companhia.
    pub fn ordenar_ja(&mut self, c: usize, ordem: Ordem) {
        self.companhias[c].ordem = ordem;
        for i in 0..self.homens() {
            if self.companhia[i] as usize == c {
                self.ordem_vx[i] = ordem.vx;
                self.ordem_vy[i] = ordem.vy;
                self.ordem_esforco[i] = ordem.esforco;
                self.ordem_empurra[i] = ordem.empurra;
            }
        }
    }

    /// Divide um bloco já posto (índices `base..base + n`, fileira por fileira, da coluna 0 à última)
    /// em companhias de `FILAS_POR_COMPANHIA` filas e escolhe capitão e segundo na primeira fileira:
    /// o capitão na ponta direita de quem olha para a frente, o segundo na esquerda.
    pub(crate) fn formar_companhias(&mut self, base: usize, n: usize, largura: usize) {
        let fundo = n.div_ceil(largura);
        let lado = self.lado[base];
        // Direita de quem olha para (fx, fy) é (fy, -fx); a coluna cresce em x.
        let direita_cresce = self.fy[base] > 0.0;
        let mut col0 = 0;
        while col0 < largura {
            let col1 = (col0 + FILAS_POR_COMPANHIA).min(largura);
            let c = self.companhias.len();
            for fila in 0..fundo {
                for col in col0..col1 {
                    let i = base + fila * largura + col;
                    if i < base + n {
                        self.companhia[i] = c as u16;
                    }
                }
            }
            let (dir, esq) = if direita_cresce { (col1 - 1, col0) } else { (col0, col1 - 1) };
            let i = base + dir;
            self.posto[i] = OFICIAL;
            if esq != dir {
                self.posto[base + esq] = OFICIAL;
            }
            self.companhias.push(Companhia {
                lado,
                capitao: i as u32,
                segundo: if esq != dir { (base + esq) as u32 } else { NENHUM },
                ordem: Ordem {
                    vx: self.ordem_vx[i],
                    vy: self.ordem_vy[i],
                    esforco: self.ordem_esforco[i],
                    empurra: self.ordem_empurra[i],
                },
            });
            col0 = col1;
        }
    }

    /// Põe o general do `lado` parado atrás do centro do seu exército, olhando para `frente`. Traços
    /// de quem comanda: coragem e disciplina altas (estimativa).
    pub(crate) fn por_general(&mut self, lado: u8, id: u64, semente: u64, y: f32, frente: (f32, f32)) {
        let mut f = ficha::Homem::gerar(id, semente);
        f.nome = format!("General {}", f.nome);
        f.tracos.coragem = 0.9;
        f.tracos.disciplina = 0.9;
        self.por(f, 0.0, y, frente, lado, (0.0, 0.0), 0.0, false);
        *self.fila.last_mut().expect("homem") = u16::MAX;
        *self.posto.last_mut().expect("homem") = GENERAL;
        self.general[lado as usize] = (self.homens() - 1) as u32;
    }
}
