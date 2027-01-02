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
/// Quanto recua quem sai: passa do fundo de quem entrou, para o vão poder fechar, e para antes dos triários, m.
pub const SAIDA_M: f32 = 28.0;
/// Quem espera, com o inimigo a menos disto e nenhum companheiro da linha da frente no caminho, avança
/// para tapar o buraco ou cobrir a ponta, m.
pub const SOCORRE_M: f32 = 30.0;
/// Quem passou disto dos manípulos ao lado para e espera por eles, m. Estimativa.
pub const PASSOU_M: f32 = 4.0;
/// Depois disto, s, a troca deixa de estar em curso, mesmo que alguém não tenha chegado. Estimativa.
pub const TROCA_MAX_S: f32 = 60.0;
/// Troca de linhas mandada: tropa que entra, tropa que sai, e se o toque só repetiu uma troca em curso.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Troca {
    pub entra: u8,
    pub sai: u8,
    pub repetida: bool,
}

/// O lugar marcado: cheio depois de andar isto, e cumprido a menos disto, m.
pub const PARTIU_M: f32 = 1.5;
pub const CHEGOU_M: f32 = 3.0;
/// A marca ainda fica isto depois da chegada, s, para se ver que a companhia obedeceu.
pub const MARCA_S: f32 = 3.0;
/// Linha que descansa com menos desgaste que isto está boa para entrar.
pub const GASTO_BOM: f32 = 0.25;
/// Quem sai da luta recua de frente a esta velocidade, m/s, até passar da linha que entra.
pub const V_SAIDA: f32 = 1.1;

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
        // O lugar marcado: cheio quando a companhia anda para ele; some pouco depois de ela chegar ou encontrar
        // o inimigo. Se ela não recebeu a ordem ou ficou sem comandante, fica vazio até o fim da troca.
        if self.passo % 10 == 0 {
            let agora = self.tempo();
            for c in 0..self.companhias.len() {
                let comp = &self.companhias[c];
                let Some(mut d) = comp.destino else { continue };
                let velha = self.ultima_troca[comp.lado as usize].is_none_or(|(_, t)| agora - t > TROCA_MAX_S);
                if velha || agora > d.ate {
                    self.companhias[c].destino = None;
                    continue;
                }
                let (andou, falta) = d.caminho(comp);
                let recebeu = comp.pendente.is_none();
                if d.ate == f32::INFINITY && recebeu {
                    if falta < CHEGOU_M || !comp.entra {
                        (d.andou, d.ate) = (true, agora + MARCA_S);
                    } else {
                        d.andou = andou > PARTIU_M && self.comandante(c).is_some();
                    }
                }
                self.companhias[c].destino = Some(d);
            }
        }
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
        // Já na luta, quem entrou continua chamando quem ainda não o ouviu.
        if !comp.chama.is_empty() && !comp.entra && comp.linha == 0 {
            self.chamar(c);
        }
        let comp = &self.companhias[c];
        let limpa = Ordem { giro: 0.0, interrompe: false, anda: 0.0, ensaiada: false, ..o };
        if o.anda > 0.0 && comp.chegou(&o) {
            self.companhias[c].acompanha = true;
            self.ordem_local(c, Ordem { v: 0.0, ..limpa });
            return;
        }
        let mut barra = 0u32;
        let (mut inimigo, mut frente, mut no_vao, mut no_corredor) = (f32::MAX, f32::MAX, 0u32, 0u32);
        let mut colados = 0u32;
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
                barra += (l.abs() < 0.75 * largura && adiante > 0.0 && adiante < SOCORRE_M) as u32;
                colados += (l.abs() < 0.5 * largura && adiante > -2.0 && adiante < 5.0) as u32;
                no_corredor += (l.abs() < 0.5 * largura && adiante > 0.0 && adiante < CORREDOR) as u32;
                no_vao += (l > 0.55 * largura && l < 1.45 * largura && adiante < 1.5 * CORREDOR && adiante > -fundo) as u32;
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
            if no_corredor > 6 || inimigo < CORREDOR {
                self.chamar(c);
            }
            return;
        }
        if comp.linha == 0 {
            let manipulo = comp.tropa == HASTATUS || comp.tropa == PRINCEPS;
            if manipulo && o.filas as usize == FILAS_POR_COMPANHIA && (o.v > 0.0 || comp.espera_vizinhos) && inimigo < FECHA_VAO && no_vao < 15 {
                self.ordem_local(c, Ordem { filas: 2 * FILAS_POR_COMPANHIA as u16, abre: 1, v: 1.3, ..limpa });
            } else if manipulo && (o.v == 1.3 || comp.espera_vizinhos) {
                // Alinha com os manípulos ao lado: quem passou deles espera; quando chegam, segue.
                let (mut soma, mut n) = (0.0f32, 0u32);
                for (k, v) in self.companhias.iter().enumerate() {
                    if k == c || v.lado != comp.lado || v.linha != 0 || self.comandante(k).is_none() {
                        continue;
                    }
                    let (dx, dy) = (v.ox - comp.ox, v.oy - comp.oy);
                    if (dx * comp.fy - dy * comp.fx).abs() < 1.5 * crate::cenario::PASSO_MANIPULO {
                        soma += dx * comp.fx + dy * comp.fy;
                        n += 1;
                    }
                }
                let atras = if n > 0 { -soma / n as f32 } else { 0.0 };
                let espera = if o.v > 0.0 { atras > PASSOU_M } else { atras > 0.5 * PASSOU_M };
                if espera != (o.v == 0.0) {
                    self.companhias[c].espera_vizinhos = espera;
                    self.ordem_local(c, Ordem { v: if espera { 0.0 } else { 1.3 }, ..limpa });
                }
            }
        } else if comp.acompanha {
            let v = if inimigo < SOCORRE_M && barra < 10 && comp.tropa != AFRICANO {
                1.3
            } else if colados > 6 && inimigo > 12.0 {
                // Os que saíram da luta chegaram em cima: dá passos para trás e abre espaço.
                -0.8
            } else if frente == f32::MAX || frente < ATRAS_DA_LINHA {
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

    /// O corneteiro de quem entra (ou, sem ele, a voz do comandante) chama quem está à frente para sair.
    fn chamar(&mut self, c: usize) {
        // Repete a cada segundo até quem deve sair ter recebido.
        let mut chama = std::mem::take(&mut self.companhias[c].chama);
        chama.retain(|(alvo, r)| {
            let a = &self.companhias[*alvo as usize];
            a.num_movimento < r.num && self.comandante(*alvo as usize).is_some()
        });
        self.companhias[c].chama = chama.clone();
        let comp = &self.companhias[c];
        if chama.is_empty() {
            return;
        }
        let quem = if comp.corneteiro != crate::comando::NENHUM { comp.corneteiro } else { comp.capitao };
        if quem == crate::comando::NENHUM {
            return;
        }
        let (de_x, de_y) = (self.x[quem as usize], self.y[quem as usize]);
        let agora = self.tempo();
        for (alvo, recado) in chama {
            self.toques.push(crate::sinal::Toque { chega: agora, companhia: alvo, recado, de_x, de_y });
        }
    }

    /// Troca a linha da frente pela menos gasta das que esperam. Sinal ensaiado: vai pela corneta. Quem
    /// entra repete o toque para quem está à frente dele, porque a corneta do general não chega à luta.
    pub fn trocar_linhas(&mut self, lado: u8) -> Result<Troca, &'static str> {
        // Tocar de novo completa a mesma troca: chama quem ainda não recebeu, em vez de outra linha. Ela está
        // em curso enquanto alguém ainda entra, ainda espera ser chamado para sair ou ainda recua.
        let em_curso = self.ultima_troca[lado as usize].filter(|&(_, quando)| {
            self.tempo() - quando < TROCA_MAX_S
                && (0..self.companhias.len()).any(|c| {
                    let k = &self.companhias[c];
                    let recua = k.ultima().ensaiada && k.ultima().v < 0.0;
                    k.lado == lado && (k.destino.is_some() || !k.chama.is_empty() || recua) && self.comandante(c).is_some()
                })
        });
        let faltam: Vec<usize> = (0..self.companhias.len())
            .filter(|&c| self.companhias[c].lado == lado && self.companhias[c].destino.is_some() && self.comandante(c).is_some())
            .collect();
        if let Some((troca, _)) = em_curso {
            let tropa = troca.entra;
            let g = self.general[lado as usize];
            if g == crate::comando::NENHUM || !self.apto(g as usize) {
                return Err("o general não pode mandar");
            }
            let (de_x, de_y) = (self.x[g as usize], self.y[g as usize]);
            for c in faltam {
                let comp = &self.companhias[c];
                let d = ((comp.ox - de_x).powi(2) + (comp.oy - de_y).powi(2)).sqrt();
                if let Some(recado) = comp.pendente.clone() {
                    self.toques.push(crate::sinal::Toque { chega: self.tempo() + d / crate::sinal::SOM, companhia: c as u16, recado, de_x, de_y });
                }
            }
            // Quem já ouviu também repete de novo para os vizinhos.
            let ate = self.tempo() + crate::sinal::DURA_REPASSE;
            for comp in self.companhias.iter_mut().filter(|c| c.lado == lado && c.linha == 0 && c.tropa == tropa) {
                comp.repassa_ate = ate;
            }
            return Ok(Troca { repetida: true, ..troca });
        }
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
            // O lugar que vai ocupar: à frente dele, na altura dos manípulos mais próximos que saem.
            let comp = &self.companhias[c];
            let mut perto: Vec<(f32, f32)> = sai
                .iter()
                .map(|&k| {
                    let (dx, dy) = (self.companhias[k].ox - comp.ox, self.companhias[k].oy - comp.oy);
                    ((dx * comp.fy - dy * comp.fx).abs(), dx * comp.fx + dy * comp.fy)
                })
                .filter(|p| p.1 > 0.0)
                .collect();
            perto.sort_by(|a, b| a.0.total_cmp(&b.0));
            let n = perto.len().min(2);
            if n > 0 {
                let adiante = perto[..n].iter().map(|p| p.1).sum::<f32>() / n as f32;
                let e = comp.mandada.espaco;
                let fundo = comp.homens as f32 / filas as f32 * e;
                self.companhias[c].destino = Some(crate::comando::Destino::novo(comp, adiante, filas as f32 * e, fundo));
            }
        }
        // As linhas estão em xadrez: numa das pontas, quem sai não tem ninguém para entrar ao lado de fora
        // dele. Esse manípulo dobra e fica, segurando a ponta. Escolha nossa.
        let lateral = |b: &Self, c: usize| {
            let (g, k) = (&b.companhias[entra[0]], &b.companhias[c]);
            (k.ox - g.ox) * g.fy - (k.oy - g.oy) * g.fx
        };
        let (mut de, mut ate) = (f32::MAX, f32::MIN);
        for &e in &entra {
            (de, ate) = (de.min(lateral(self, e)), ate.max(lateral(self, e)));
        }
        let folga = 0.25 * crate::cenario::PASSO_MANIPULO;
        for &c in &sai {
            let l = lateral(self, c);
            let fica = l < de - folga || l > ate + folga;
            let o = if fica {
                Ordem { v: 0.0, esforco: 0.6, anda: 0.0, ..base(self, c) }
            } else {
                Ordem { v: -V_SAIDA, esforco: 0.6, anda: SAIDA_M, ..base(self, c) }
            };
            self.ordenar(c, o)?;
            // Quem sai não obedece ao toque do general, e sim ao de quem entra, quando este já está logo
            // atrás dele: se saísse antes, o inimigo tomaria o lugar vazio.
            let recado = self.toques.pop().expect("toque").recado;
            self.companhias[c].pendente = None;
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
        // A tropa da maioria: numa das pontas pode ter ficado um manípulo de outra linha.
        let sai = (0..8u8).max_by_key(|&t| sai.iter().filter(|&&c| self.companhias[c].tropa == t).count()).unwrap_or(0);
        let troca = Troca { entra: tropa, sai, repetida: false };
        self.ultima_troca[lado as usize] = Some((troca, self.tempo()));
        Ok(troca)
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
