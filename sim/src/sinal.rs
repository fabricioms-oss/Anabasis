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

/// Potência do sinal a `d2` metros quadrados da fonte.
pub fn a_distancia(fonte_1m: f32, d2: f32) -> f32 {
    fonte_1m / d2.max(1.0)
}

/// Um toque de corneta a caminho do comandante de uma companhia.
#[derive(Clone, Debug)]
pub struct Toque {
    pub chega: f32,
    pub companhia: u16,
    pub versao: u16,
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
    pub versao: u16,
    pub estado: Viagem,
}

impl Batalha {
    pub fn tempo(&self) -> f32 {
        self.passo as f32 * crate::DT
    }

    fn avisar(&mut self, texto: String) {
        let t = self.tempo();
        self.avisos.push(format!("{t:.1} s: {texto}"));
        if self.avisos.len() > 6 {
            self.avisos.remove(0);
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
        let anterior = *self.companhias[c].ultima();
        // A corneta toca para o capitão (ou para o segundo, se o capitão não pode).
        let simples = ordem.filas == anterior.filas && ordem.espaco == anterior.espaco && ordem.giro == 0.0;
        let v = self.nova_ordem(c, ordem);
        if simples {
            let alvo = self.comandante(c).unwrap_or(self.companhias[c].capitao as usize);
            let (dx, dy) = (self.x[alvo] - self.x[g], self.y[alvo] - self.y[g]);
            let d = (dx * dx + dy * dy).sqrt();
            self.toques.push(Toque { chega: self.tempo() + d / SOM, companhia: c as u16, versao: v, de_x: self.x[g], de_y: self.y[g] });
            self.avisar(format!("companhia {}: corneta tocada", c + 1));
            Ok("corneta")
        } else {
            self.mensageiros.push(Mensageiro { x: self.x[g], y: self.y[g], companhia: c as u16, versao: v, estado: Viagem::ACaminho });
            self.avisar(format!("companhia {}: mensageiro saiu", c + 1));
            Ok("mensageiro")
        }
    }

    /// Toques que chegam e mensageiros que correm, uma vez por passo (depois do resumo do campo).
    pub(crate) fn sinais_passo(&mut self) {
        let agora = self.tempo();
        let mut toques = std::mem::take(&mut self.toques);
        toques.retain(|t| {
            if t.chega > agora {
                return true;
            }
            // Qualquer um dos dois oficiais que ouvir o toque passa a saber a ordem.
            let c = t.companhia as usize;
            let comp = &self.companhias[c];
            let mut ouviram = 0;
            for k in [comp.capitao, comp.segundo].into_iter().filter(|&k| k != NENHUM).map(|k| k as usize) {
                if !self.apto(k) {
                    continue;
                }
                let (dx, dy) = (self.x[k] - t.de_x, self.y[k] - t.de_y);
                if a_distancia(CORNETA_1M, dx * dx + dy * dy) >= LIMIAR_TOQUE * self.campo.ruido_em(self.x[k], self.y[k]) {
                    if t.versao > self.ordem_versao[k] {
                        self.ordem_versao[k] = t.versao;
                    }
                    ouviram += 1;
                }
            }
            let texto = match ouviram {
                0 => "corneta não ouvida pelos oficiais (barulho ou sem oficial)",
                1 => "um oficial ouviu a corneta",
                _ => "os dois oficiais ouviram a corneta",
            };
            self.avisar(format!("companhia {}: {texto}", c + 1));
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
                let v = self.mensageiros[m].versao;
                let mut contou = 0;
                for i in 0..self.homens() {
                    if self.companhia[i] as usize == c && self.apto(i) {
                        let (ex, ey) = (self.x[i] - ax, self.y[i] - ay);
                        let d2 = ex * ex + ey * ey;
                        if d2 < ALCANCE_MENSAGEIRO * ALCANCE_MENSAGEIRO && v > self.ordem_versao[i] {
                            self.ordem_versao[i] = v;
                            contou += 1;
                        }
                    }
                }
                self.avisar(format!("companhia {}: mensageiro chegou e contou a {contou}", c + 1));
                continue;
            }
            self.mensageiros[m].x += dx / d * V_MENSAGEIRO * crate::DT;
            self.mensageiros[m].y += dy / d * V_MENSAGEIRO * crate::DT;
            let perto = self.campo.vista(self.mensageiros[m].x, self.mensageiros[m].y)[1 - lado].em_pe;
            if perto > 0 {
                let mut s = ficha::sorteio::Sorteio::novo(self.semente ^ 0x4D45_5353 ^ ((m as u64) << 32) ^ self.passo);
                if s.unif() < RISCO_MENSAGEIRO * crate::DT {
                    self.mensageiros[m].estado = Viagem::Morto;
                    self.avisar(format!("companhia {}: o mensageiro morreu no caminho", c + 1));
                }
            }
        }
    }
}
