//! Etapa 2c: a ordem viaja.
//!
//! O general manda uma ordem a uma companhia. Ordem simples (andar, parar, recuar, empurrar ou não,
//! perseguir ou não) vai por toque de corneta; ordem de forma (girar a ala, alargar, cerrar) vai por
//! mensageiro. Sinais de corneta tinham mais volume e alcance que a voz e valiam mesmo com poeira, mas
//! os corneteiros faziam sinais táticos simples (fontes no registro do `CLAUDE.md`).
//!
//! Som: o nível cai 6 dB a cada vez que a distância dobra (a potência cai com o quadrado da
//! distância). Ouve quem tem sinal acima do barulho: o fundo do campo mais o barulho de quem luta,
//! somado célula por célula do resumo do campo. Valores em potência relativa (10^(dB/10)), já
//! calculados, para não usar `pow` nem `log` (determinismo):
//! - voz de comando: 85 dB a 1 m (um grito tem cerca de 78 dB a 1 m; a voz mais forte medida, cerca de
//!   90 dBA); voz muito alta para o vizinho: 82 dB. Estimativas.
//! - corneta: 115 dB a 1 m. Estimativa.
//! - fundo do campo, um exército parado ou andando: 55 dB. Estimativa.
//! - cada homem lutando: 80 dB a 1 m (grito e choque de armas). Estimativa.
//! - entender a fala: sinal 5 dB acima do barulho; perceber um toque: 5 dB abaixo. Estimativas.
//!
//! O capitão (ou o segundo, se o capitão não pode) recebe a ordem e grita; quem o ouve passa a seguir
//! a ordem; quem não ouve pode recebê-la de um vizinho da mesma companhia (passar a palavra), se o
//! barulho deixa. O mensageiro corre até o fundo da companhia e conta aos que estão ali; a palavra
//! sobe até o capitão. No meio da luta ninguém ouve ninguém.

use crate::comando::NENHUM;
use crate::Batalha;

pub const VOZ_1M: f32 = 3.162e8;
pub const VOZ_VIZINHO_1M: f32 = 1.585e8;
pub const CORNETA_1M: f32 = 3.162e11;
pub const FUNDO: f32 = 3.162e5;
pub const LUTADOR_1M: f32 = 1.0e8;
pub const LIMIAR_FALA: f32 = 3.162;
pub const LIMIAR_TOQUE: f32 = 0.3162;
/// Velocidade do som, m/s.
pub const SOM: f32 = 343.0;
/// Mensageiro a pé, correndo, m/s. Estimativa.
pub const V_MENSAGEIRO: f32 = 4.5;
/// Chance por segundo de o mensageiro morrer com inimigo a menos de cerca de 10 m. Estimativa.
pub const RISCO_MENSAGEIRO: f32 = 0.5;
/// Chance, a cada pensamento (0,1 s), de entender a palavra de um vizinho que a sabe. Estimativa.
pub const P_PASSA: f32 = 0.3;
/// O mensageiro conta a ordem a quem está a até isto dele, m.
pub const ALCANCE_MENSAGEIRO: f32 = 4.0;
/// Quanto dura o toque do corneteiro da companhia, s. Estimativa.
pub const DURA_TOQUE: f32 = 3.0;
/// De que distância os homens da companhia seguem o estandarte com os olhos, m, e a chance de olhar
/// a cada pensamento (0,1 s). Estimativas. O estandarte fica acima das cabeças.
pub const VE_ESTANDARTE: f32 = 40.0;
pub const P_OLHA: f32 = 0.2;
/// De que distância alguém pega o estandarte de quem caiu ou fugiu, m. Estimativa.
pub const PEGA_ESTANDARTE: f32 = 2.0;
/// Avisos guardados para o jogador.
pub const AVISOS_GUARDADOS: usize = 64;

/// O corneteiro que soube de uma ordem de linha a repete por este tempo, s, para companhias até esta
/// distância, m: as vizinhas e as seguintes, para um corneteiro caído não cortar a cadeia. Estimativas.
pub const DURA_REPASSE: f32 = 8.0;
pub const ALCANCE_REPASSE: f32 = 50.0;
/// Potência do sinal a `d2` metros quadrados da fonte.
pub fn a_distancia(fonte_1m: f32, d2: f32) -> f32 {
    fonte_1m / d2.max(1.0)
}

/// O que um sinal leva: só o movimento (corneta) ou a forma, com o movimento se ele também mudou
/// (mensageiro). `num` é a ordem em que o general mandou.
#[derive(Clone, Debug)]
pub struct Recado {
    pub ordem: crate::comando::Ordem,
    pub num: u32,
    pub movimento: bool,
    pub forma: bool,
    /// Não avisa o jogador companhia por companhia (ordem dada a uma linha inteira).
    pub mudo: bool,
}

/// Um toque de corneta a caminho do comandante de uma companhia.
#[derive(Clone, Debug)]
pub struct Toque {
    pub chega: f32,
    pub companhia: u16,
    pub recado: Recado,
    pub de_x: f32,
    pub de_y: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Viagem {
    ACaminho,
    Chegou,
    Morto,
}

/// Um mensageiro correndo do general até o fundo de uma companhia. Ainda sem corpo: não ocupa espaço
/// nem bate em ninguém (limite).
#[derive(Clone, Debug)]
pub struct Mensageiro {
    pub x: f32,
    pub y: f32,
    pub companhia: u16,
    pub recado: Recado,
    pub estado: Viagem,
}

impl Batalha {
    pub fn tempo(&self) -> f32 {
        self.passo as f32 * crate::DT
    }

    /// Aviso sobre uma companhia do jogador (azul). As do inimigo ele não fica sabendo.
    pub(crate) fn avisar_de(&mut self, c: usize, texto: &str) {
        if self.companhias[c].lado == 0 {
            self.avisar(format!("companhia {}: {texto}", c + 1));
        }
    }

    fn avisar(&mut self, texto: String) {
        let t = self.tempo();
        self.avisos.push(format!("{t:.1} s: {texto}"));
        self.avisos_total += 1;
        if self.avisos.len() > AVISOS_GUARDADOS {
            self.avisos.remove(0);
        }
    }

    /// Os avisos dados depois dos primeiros `vistos` (dos que ainda estão guardados).
    pub fn avisos_desde(&self, vistos: usize) -> &[String] {
        let novos = self.avisos_total.saturating_sub(vistos).min(self.avisos.len());
        &self.avisos[self.avisos.len() - novos..]
    }

    /// Há ordem do general ainda no ar ou na mão de um mensageiro para esta companhia.
    pub fn ordem_a_caminho(&self, c: usize) -> bool {
        self.toques.iter().any(|t| t.companhia as usize == c)
            || self.mensageiros.iter().any(|m| m.companhia as usize == c && m.estado == Viagem::ACaminho)
    }

    /// O recado chegou a alguém da companhia: vira uma versão nova, a mais nova conhecida lá mais só
    /// o que o recado traz. Assim a corneta não entrega a forma que ainda vai com o mensageiro.
    fn receber(&mut self, c: usize, r: &Recado) -> u16 {
        let comp = &mut self.companhias[c];
        // Toque repetido do que já chegou: quem ouve fica em dia, sem ordem nova.
        if r.num <= comp.num_movimento.max(comp.num_forma) && (r.ordem.ensaiada || r.mudo) {
            return (comp.ordens.len() - 1) as u16;
        }
        let mut o = *comp.ultima();
        (o.giro, o.interrompe, o.ensaiada) = (0.0, false, r.ordem.ensaiada);
        if r.movimento && r.num > comp.num_movimento {
            comp.num_movimento = r.num;
            (o.v, o.esforco, o.empurra, o.persegue, o.anda) = (r.ordem.v, r.ordem.esforco, r.ordem.empurra, r.ordem.persegue, r.ordem.anda);
            // O general assumiu: deixa de só acompanhar. Quem avança passa a ser da linha da frente.
            comp.acompanha = false;
            comp.espera_vizinhos = false;
            if o.v > 0.0 {
                comp.linha = 0;
                comp.entra = r.ordem.ensaiada;
            } else if r.ordem.ensaiada && o.v < 0.0 {
                comp.linha = 1;
            }
        }
        if r.ordem.interrompe && r.num > comp.num_interrompe {
            comp.num_interrompe = r.num;
            o.interrompe = true;
        }
        if r.forma {
            if r.num > comp.num_forma {
                comp.num_forma = r.num;
                (o.filas, o.espaco, o.abre) = (r.ordem.filas, r.ordem.espaco, r.ordem.abre);
            }
            if r.num >= comp.num_interrompe {
                o.giro = r.ordem.giro;
            }
        }
        self.nova_ordem(c, o)
    }

    /// Um mensageiro se perdeu: sem outro a caminho, a próxima ordem de forma parte da que vale lá.
    fn forma_perdida(&mut self, c: usize) {
        if !self.mensageiros.iter().any(|m| m.companhia as usize == c && m.estado == Viagem::ACaminho) {
            let comp = &mut self.companhias[c];
            let u = *comp.ultima();
            (comp.mandada.filas, comp.mandada.espaco, comp.mandada.abre) = (u.filas, u.espaco, u.abre);
        }
    }

    /// O general do lado da companhia manda a ordem: por corneta se só muda andar, empurrar ou
    /// perseguir; por mensageiro se muda a forma. Devolve o meio, ou erro se o general não pode.
    pub fn ordenar(&mut self, c: usize, ordem: crate::comando::Ordem) -> Result<&'static str, &'static str> {
        let lado = self.companhias[c].lado as usize;
        let g = self.general[lado];
        if g == NENHUM || !self.apto(g as usize) {
            return Err("o general não pode mandar");
        }
        let g = g as usize;
        let anterior = self.companhias[c].mandada;
        // A corneta toca para o capitão (ou para o segundo, se o capitão não pode).
        let simples = ordem.ensaiada || ordem.filas == anterior.filas && ordem.espaco == anterior.espaco && ordem.giro == 0.0;
        let movimento = simples
            || (ordem.v, ordem.esforco, ordem.empurra, ordem.persegue)
                != (anterior.v, anterior.esforco, anterior.empurra, anterior.persegue);
        let comp = &mut self.companhias[c];
        comp.destino = None;
        comp.mandadas += 1;
        comp.mandada = crate::comando::Ordem { giro: 0.0, interrompe: false, anda: 0.0, ensaiada: false, v: if ordem.anda > 0.0 { 0.0 } else { ordem.v }, ..ordem };
        let mudo = self.mudo || ordem.ensaiada;
        let recado = Recado { ordem, num: comp.mandadas, movimento, forma: !simples || ordem.ensaiada, mudo };
        if simples {
            let alvo = self.comandante(c).unwrap_or(self.companhias[c].capitao as usize);
            let (dx, dy) = (self.x[alvo] - self.x[g], self.y[alvo] - self.y[g]);
            let d = (dx * dx + dy * dy).sqrt();
            self.companhias[c].pendente = mudo.then(|| recado.clone());
            self.toques.push(Toque { chega: self.tempo() + d / SOM, companhia: c as u16, recado, de_x: self.x[g], de_y: self.y[g] });
            if !mudo {
                self.avisar_de(c, "corneta tocada");
            }
            Ok("corneta")
        } else {
            self.mensageiros.push(Mensageiro { x: self.x[g], y: self.y[g], companhia: c as u16, recado, estado: Viagem::ACaminho });
            if !mudo {
                self.avisar_de(c, "mensageiro saiu");
            }
            Ok("mensageiro")
        }
    }

    /// Dentro de cada companhia: o corneteiro que aprende uma ordem toca para os outros; o estandarte
    /// de quem não pode mais levá-lo passa para o companheiro firme mais perto, ou se perde.
    /// Corneta em cadeia: o corneteiro que soube de uma ordem de linha a repete para as companhias próximas
    /// do mesmo lado que ainda não a receberam. César conta que um vale impediu as outras legiões de ouvir
    /// o toque (Guerra das Gálias 7.47); o repasse de companhia em companhia é escolha nossa.
    fn repassar(&mut self, c: usize) {
        let k = self.companhias[c].corneteiro;
        if k == NENHUM || !self.apto(k as usize) {
            return;
        }
        let (de_x, de_y) = (self.x[k as usize], self.y[k as usize]);
        let agora = self.tempo();
        let novos: Vec<Toque> = self
            .companhias
            .iter()
            .enumerate()
            .filter(|(v, comp)| *v != c && comp.lado == self.companhias[c].lado)
            .filter_map(|(v, comp)| {
                let d2 = (comp.ox - de_x).powi(2) + (comp.oy - de_y).powi(2);
                let recado = comp.pendente.clone().filter(|_| d2 < ALCANCE_REPASSE * ALCANCE_REPASSE)?;
                Some(Toque { chega: agora + d2.sqrt() / SOM, companhia: v as u16, recado, de_x, de_y })
            })
            .collect();
        self.toques.extend(novos);
    }

    fn sinais_da_companhia(&mut self) {
        let agora = self.tempo();
        for c in 0..self.companhias.len() {
            let k = self.companhias[c].corneteiro;
            if k != NENHUM && self.apto(k as usize) && self.ordem_versao[k as usize] > self.companhias[c].toque_versao {
                self.companhias[c].toque_versao = self.ordem_versao[k as usize];
                self.companhias[c].toque_ate = agora + DURA_TOQUE;
                if self.companhias[c].linha_versao > 0 && self.ordem_versao[k as usize] >= self.companhias[c].linha_versao {
                    self.companhias[c].linha_versao = 0;
                    self.companhias[c].repassa_ate = agora + DURA_REPASSE;
                }
            }
            if self.companhias[c].repassa_ate > agora && self.passo % crate::HZ as u64 == 0 {
                self.repassar(c);
            }
            let e = self.companhias[c].estandarte;
            if e != NENHUM && !self.apto(e as usize) {
                let novo = (0..self.homens())
                    .filter(|&i| self.companhia[i] as usize == c && self.apto(i) && self.posto[i] == crate::comando::SOLDADO)
                    .filter(|&i| i as u32 != self.companhias[c].corneteiro)
                    .map(|i| {
                        let (dx, dy) = self.rel(e as usize, i);
                        (i, dx * dx + dy * dy)
                    })
                    .filter(|&(_, d2)| d2 < PEGA_ESTANDARTE * PEGA_ESTANDARTE)
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                self.companhias[c].estandarte = novo.map_or(NENHUM, |(i, _)| i as u32);
            }
        }
    }

    /// Toques que chegam e mensageiros que correm, uma vez por passo (depois do resumo do campo).
    pub(crate) fn sinais_passo(&mut self) {
        self.sinais_da_companhia();
        let agora = self.tempo();
        let mut toques = std::mem::take(&mut self.toques);
        toques.retain(|t| {
            if t.chega > agora {
                return true;
            }
            // O capitão, o segundo e o corneteiro da companhia esperam o toque; quem ouve fica sabendo.
            let c = t.companhia as usize;
            let comp = &self.companhias[c];
            let mut ouviram = Vec::new();
            let mut quem = Vec::new();
            for (nome, k) in [("capitão", comp.capitao), ("segundo", comp.segundo), ("corneteiro", comp.corneteiro)] {
                if k == NENHUM {
                    continue;
                }
                let k = k as usize;
                if !self.apto(k) {
                    continue;
                }
                let (dx, dy) = (self.x[k] - t.de_x, self.y[k] - t.de_y);
                if a_distancia(CORNETA_1M, dx * dx + dy * dy) >= LIMIAR_TOQUE * self.campo.ruido_em(self.x[k], self.y[k]) {
                    ouviram.push(k);
                    quem.push(nome);
                }
            }
            if !ouviram.is_empty() {
                let v = self.receber(c, &t.recado);
                if t.recado.mudo && self.companhias[c].pendente.as_ref().is_some_and(|p| p.num <= t.recado.num) {
                    self.companhias[c].pendente = None;
                    self.companhias[c].linha_versao = v;
                }
                for &k in &ouviram {
                    self.ordem_versao[k] = v;
                }
            }
            let texto = match quem.is_empty() {
                true => "ninguém ouviu a corneta (barulho, ou quem devia ouvir caiu)".to_string(),
                false => format!("corneta ouvida por {}", quem.join(", ")),
            };
            if !t.recado.mudo {
                self.avisar_de(c, &texto);
            }
            false
        });
        self.toques = toques;

        for m in 0..self.mensageiros.len() {
            if self.mensageiros[m].estado != Viagem::ACaminho {
                continue;
            }
            let c = self.mensageiros[m].companhia as usize;
            let comp = &self.companhias[c];
            let o = comp.ordem();
            // Alvo: o fundo da companhia, um pouco atrás da última fileira.
            let fileiras = (comp.homens as f32 / o.filas.max(1) as f32).ceil();
            let tras = fileiras * o.espaco + 2.0;
            let (ax, ay) = (comp.ox - comp.fx * tras, comp.oy - comp.fy * tras);
            let (mx, my) = (self.mensageiros[m].x, self.mensageiros[m].y);
            let (dx, dy) = (ax - mx, ay - my);
            let d = (dx * dx + dy * dy).sqrt();
            let lado = comp.lado as usize;
            if d <= V_MENSAGEIRO * crate::DT {
                self.mensageiros[m].x = ax;
                self.mensageiros[m].y = ay;
                self.mensageiros[m].estado = Viagem::Chegou;
                let mut contou = Vec::new();
                for i in 0..self.homens() {
                    if self.companhia[i] as usize == c && self.apto(i) {
                        let (ex, ey) = (self.x[i] - ax, self.y[i] - ay);
                        let d2 = ex * ex + ey * ey;
                        if d2 < ALCANCE_MENSAGEIRO * ALCANCE_MENSAGEIRO {
                            contou.push(i);
                        }
                    }
                }
                if contou.is_empty() {
                    self.forma_perdida(c);
                } else {
                    let r = self.mensageiros[m].recado.clone();
                    let v = self.receber(c, &r);
                    for &i in &contou {
                        self.ordem_versao[i] = v;
                    }
                }
                let contou = contou.len();
                if !self.mensageiros[m].recado.mudo {
                    self.avisar_de(c, &format!("mensageiro chegou e contou a {contou}"));
                }
                continue;
            }
            self.mensageiros[m].x += dx / d * V_MENSAGEIRO * crate::DT;
            self.mensageiros[m].y += dy / d * V_MENSAGEIRO * crate::DT;
            let perto = self.campo.vista(self.mensageiros[m].x, self.mensageiros[m].y)[1 - lado].em_pe;
            if perto > 0 {
                let mut s = ficha::sorteio::Sorteio::novo(self.semente ^ 0x4D45_5353 ^ ((m as u64) << 32) ^ self.passo);
                if s.unif() < RISCO_MENSAGEIRO * crate::DT {
                    self.mensageiros[m].estado = Viagem::Morto;
                    self.forma_perdida(c);
                    self.avisar_de(c, "o mensageiro morreu no caminho");
                }
            }
        }
    }
}
