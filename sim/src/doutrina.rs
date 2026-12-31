//! O que o comandante de cada companhia faz sozinho, sem esperar o general: guardar a distância da linha
//! à frente, fechar o vão do manípulo antes do choque e parar quando acaba de sair da luta. A ordem nasce
//! no comandante e corre pela companhia como qualquer outra (voz, corneta, estandarte).
//!
//! Se os vãos entre manípulos ficavam abertos no choque é discutido há muito tempo. Escolha nossa: a
//! centúria de trás sai para o lado e fecha o vão, e volta para trás da outra para a linha sair pelos
//! vãos da segunda (Lívio 8.8: os hastati recuam devagar para os intervalos dos príncipes).

use crate::cenario::{AFRICANO, GENERICA, HASTATUS, PRINCEPS};
use crate::comando::{Ordem, FILAS_POR_COMPANHIA};
use crate::{Batalha, HZ};

/// Com o inimigo a menos disto, o manípulo da frente fecha o vão, m.
pub const FECHA_VAO: f32 = 45.0;
/// Quem espera mantém esta distância da linha da frente, m, com esta folga.
pub const ATRAS_DA_LINHA: f32 = crate::cenario::ENTRE_LINHAS;
pub const FOLGA_LINHA: f32 = 4.0;
/// Corredor à frente que precisa estar livre para entrar, m.
pub const CORREDOR: f32 = 9.0;
/// Linha que descansa com menos desgaste que isto está boa para entrar.
pub const GASTO_BOM: f32 = 0.25;
/// Quem sai da luta recua de frente a esta velocidade, m/s, até passar da linha que entra.
pub const V_SAIDA: f32 = 0.8;

impl Batalha {
    /// Ordem que nasce no comandante da companhia.
    fn ordem_local(&mut self, c: usize, o: Ordem) {
        if let Some(k) = self.comandante(c) {
            let v = self.nova_ordem(c, o);
            self.ordem_versao[k] = v;
            let m = &mut self.companhias[c].mandada;
            (m.v, m.filas, m.abre) = (o.v, o.filas, o.abre);
        }
    }

    pub(crate) fn doutrina_passo(&mut self) {
        // Cada companhia decide uma vez por segundo, revezando.
        let vez = (self.passo % HZ as u64) as usize;
        let mut c = vez;
        while c < self.companhias.len() {
            if self.companhias[c].tropa != GENERICA {
                self.doutrina(c);
            }
            c += HZ as usize;
        }
    }

    fn doutrina(&mut self, c: usize) {
        let Some(k) = self.comandante(c) else { return };
        let comp = &self.companhias[c];
        let o = *comp.ordem();
        // Só decide quando ele mesmo já está em dia com o que chegou.
        if (self.ordem_versao[k] as usize) + 1 < comp.ordens.len() {
            return;
        }
        let limpa = Ordem { giro: 0.0, interrompe: false, anda: 0.0, ensaiada: false, ..o };
        if o.anda > 0.0 && comp.chegou(&o) {
            self.companhias[c].acompanha = true;
            self.ordem_local(c, Ordem { v: 0.0, ..limpa });
            return;
        }
        let (mut inimigo, mut frente, mut no_vao, mut no_corredor) = (f32::MAX, f32::MAX, 0u32, 0u32);
        let largura = FILAS_POR_COMPANHIA as f32 * o.espaco;
        let fundo = comp.homens as f32 / FILAS_POR_COMPANHIA as f32 * o.espaco;
        for i in 0..self.homens() {
            if !self.apto(i) || self.companhia[i] as usize == c || self.companhia[i] == u16::MAX {
                continue;
            }
            let (dx, dy) = (self.x[i] - comp.ox, self.y[i] - comp.oy);
            let (adiante, l) = (dx * comp.fx + dy * comp.fy, dx * comp.fy - dy * comp.fx);
            if self.lado[i] != comp.lado {
                if adiante > -2.0 && l.abs() < 1.5 * largura {
                    inimigo = inimigo.min(adiante);
                }
            } else {
                if adiante > 0.0 && l.abs() < 2.0 * largura && self.companhias[self.companhia[i] as usize].linha + 1 == comp.linha {
                    frente = frente.min(adiante);
                }
                no_corredor += (l.abs() < 0.5 * largura && adiante > 0.0 && adiante < CORREDOR) as u32;
                no_vao += (l > 0.55 * largura && l < 1.45 * largura && adiante < 2.0 && adiante > -fundo) as u32;
            }
        }
        if comp.entra {
            // Entra pelo corredor entre os que saem: espera se ainda há companheiros nele.
            let v = if inimigo < 6.0 {
                self.companhias[c].entra = false;
                1.3
            } else if no_corredor > 6 {
                0.0
            } else {
                1.3
            };
            if v != o.v {
                self.ordem_local(c, Ordem { v, ..limpa });
            }
            return;
        }
        if comp.linha == 0 {
            let manipulo = comp.tropa == HASTATUS || comp.tropa == PRINCEPS;
            if manipulo && o.filas as usize == FILAS_POR_COMPANHIA && o.v > 0.0 && inimigo < FECHA_VAO && no_vao < 8 {
                self.ordem_local(c, Ordem { filas: 2 * FILAS_POR_COMPANHIA as u16, abre: 1, ..limpa });
            }
        } else if comp.acompanha {
            let v = if frente == f32::MAX || frente < ATRAS_DA_LINHA {
                0.0
            } else if frente > ATRAS_DA_LINHA + FOLGA_LINHA {
                1.3
            } else {
                o.v
            };
            if v != o.v {
                self.ordem_local(c, Ordem { v, ..limpa });
            }
        }
    }

    /// Troca a linha da frente pela menos gasta das que esperam. Sinal ensaiado: vai pela corneta. Quem
    /// entra repete o toque para quem está à frente dele, porque a corneta do general não chega à luta.
    pub fn trocar_linhas(&mut self, lado: u8) -> Result<u8, &'static str> {
        let da_linha = |b: &Self, l: u8| -> Vec<usize> {
            (0..b.companhias.len()).filter(|&c| b.companhias[c].lado == lado && b.companhias[c].linha == l && b.comandante(c).is_some()).collect()
        };
        let gasto = |b: &Self, cs: &[usize]| {
            let (mut s, mut n) = (0.0f32, 0u32);
            for i in 0..b.homens() {
                if b.apto(i) && cs.contains(&(b.companhia[i] as usize)) {
                    s += b.desgaste[i];
                    n += 1;
                }
            }
            s / n.max(1) as f32
        };
        let sai = da_linha(self, 0);
        let entra = [1u8, 2]
            .into_iter()
            .map(|l| da_linha(self, l))
            .filter(|cs| cs.len() >= 5)
            // A mais próxima que esteja inteira; se nenhuma está, a menos gasta.
            .min_by(|a, b| (gasto(self, a) - GASTO_BOM).max(0.0).total_cmp(&(gasto(self, b) - GASTO_BOM).max(0.0)))
            .ok_or("não há linha para entrar")?;
        let tropa = self.companhias[entra[0]].tropa;
        let filas = FILAS_POR_COMPANHIA as u16;
        let base = |b: &Self, c: usize| Ordem { giro: 0.0, interrompe: false, filas, abre: 0, ensaiada: true, empurra: false, ..b.companhias[c].mandada };
        for &c in &entra {
            let o = Ordem { v: 1.3, esforco: 0.6, anda: 0.0, ..base(self, c) };
            self.ordenar(c, o)?;
        }
        for &c in &sai {
            let o = Ordem { v: -V_SAIDA, esforco: 0.6, anda: ATRAS_DA_LINHA + 24.0, ..base(self, c) };
            self.ordenar(c, o)?;
            let recado = self.toques.last().expect("toque").recado.clone();
            // As duas companhias que entram mais perto dela repetem o toque.
            let mut perto: Vec<(f32, usize)> = entra
                .iter()
                .map(|&e| {
                    let (a, b) = (&self.companhias[c], &self.companhias[e]);
                    ((a.ox - b.ox).powi(2) + (a.oy - b.oy).powi(2), e)
                })
                .collect();
            perto.sort_by(|a, b| a.0.total_cmp(&b.0));
            for &(_, e) in perto.iter().take(2) {
                self.companhias[e].chama.push((c as u16, recado.clone()));
            }
        }
        Ok(tropa)
    }

    /// Reserva africana: entra quando a linha à frente dela afrouxa. Usada pelo general automático.
    pub(crate) fn reserva_deve_entrar(&self, c: usize) -> bool {
        let comp = &self.companhias[c];
        if comp.tropa != AFRICANO || comp.linha == 0 || !comp.acompanha {
            return false;
        }
        (0..self.companhias.len()).any(|k| {
            let f = &self.companhias[k];
            let l = (f.ox - comp.ox) * comp.fy - (f.oy - comp.oy) * comp.fx;
            f.lado == comp.lado && f.linha == 0 && l.abs() < 12.0 && self.soma_companhia.get(k).is_some_and(|s| s.2 * 5 < f.homens * 3)
        })
    }
}
