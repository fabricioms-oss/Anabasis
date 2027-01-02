//! Cenários como dados: que tropa, com que equipamento, em que lugar e com que forma. Corpo, mente e
//! ordens são os mesmos em qualquer época.
//!
//! Primeiro cenário: Segunda Guerra Púnica, só infantaria de linha.
//! - Legião em três linhas de manípulos: 120 hastati, 120 príncipes, 60 triários por manípulo (Políbio 6),
//!   em xadrez, com vão perto da frente de um manípulo (Taylor: vãos modestos, até a frente do manípulo).
//! - Africanos de Cartago com equipamento romano tomado (Políbio 3.87 e 3.114). Se lutavam com lança ou
//!   à romana é discutido; aqui, lança e escudo, em linha contínua.
//!
//! Escolhas nossas, não fato: 12 fileiras, 19 m entre manípulos, 25 m entre linhas, o tamanho das
//! companhias africanas e a reserva delas.

use crate::comando::{Companhia, ESPACO_DENSO};
use crate::Batalha;
use ficha::{Equipamento, Homem};

pub const GENERICA: u8 = 0;
pub const HASTATUS: u8 = 1;
pub const PRINCEPS: u8 = 2;
pub const TRIARIUS: u8 = 3;
pub const AFRICANO: u8 = 4;

pub fn nome(tropa: u8) -> &'static str {
    match tropa {
        HASTATUS => "hastati",
        PRINCEPS => "príncipes",
        TRIARIUS => "triários",
        AFRICANO => "africanos",
        _ => "infantaria",
    }
}

/// Equipamento e quanto somar aos traços (treino, disciplina, coragem) sorteados. Os romanos se dividiam
/// por idade: os mais novos à frente, os veteranos atrás (Políbio 6.21). Somas: estimativa.
fn tropa(t: u8) -> (Equipamento, [f32; 3]) {
    match t {
        HASTATUS => (Equipamento::legionario(), [0.0, 0.05, 0.0]),
        PRINCEPS => (Equipamento::legionario(), [0.1, 0.12, 0.08]),
        TRIARIUS => (Equipamento::triario(), [0.2, 0.25, 0.2]),
        AFRICANO => (Equipamento::africano(), [0.12, 0.12, 0.08]),
        _ => (Equipamento::infantaria_generica(), [0.0; 3]),
    }
}

/// Uma companhia no campo: `x` é o meio da frente e `y` a primeira fileira.
struct Unidade {
    lado: u8,
    tropa: u8,
    linha: u8,
    x: f32,
    y: f32,
    fundo: usize,
}

pub const MANIPULOS: usize = 30;
pub const PASSO_MANIPULO: f32 = 19.0;
pub const ENTRE_LINHAS: f32 = 25.0;

impl Batalha {
    /// Roma (azul) contra Cartago (vermelho), 9 mil de cada lado, `vao` metros entre as linhas.
    pub fn punica(semente: u64, vao: f32) -> Self {
        Self::punica_de(semente, vao, MANIPULOS)
    }

    /// A mesma batalha com `manipulos` por linha: um trecho da frente, para testes.
    pub fn punica_de(semente: u64, vao: f32, manipulos: usize) -> Self {
        let mut us = Vec::new();
        let e = ESPACO_DENSO;
        let y0 = -vao * 0.5;
        // Os vãos se fecham para a direita: um quarto de passo à esquerda deixa a linha fechada no centro.
        for (linha, tropa, fundo, desloca) in [(0u8, HASTATUS, 12usize, 0.0f32), (1, PRINCEPS, 12, 0.5), (2, TRIARIUS, 6, 0.0)] {
            for m in 0..manipulos {
                let x = (m as f32 - (manipulos as f32 - 1.0) * 0.5 + desloca - 0.25) * PASSO_MANIPULO;
                let y = y0 - linha as f32 * (12.0 * e + ENTRE_LINHAS);
                us.push(Unidade { lado: 0, tropa, linha, x, y, fundo });
            }
        }
        // 58 companhias em linha contínua e 8 de reserva, quatro atrás de cada ala.
        let passo = 10.0 * e + 0.9;
        let frente = (manipulos as f32 * PASSO_MANIPULO / passo) as usize + 1;
        let meio = (frente as f32 - 1.0) * 0.5;
        for m in 0..frente {
            us.push(Unidade { lado: 1, tropa: AFRICANO, linha: 0, x: (m as f32 - meio) * passo, y: -y0, fundo: 14 });
        }
        let reserva = (frente / 7).max(2);
        for m in 0..reserva {
            let dentro = 1.5 + (m / 2) as f32;
            let k = if m % 2 == 0 { -meio + dentro } else { meio - dentro };
            us.push(Unidade { lado: 1, tropa: AFRICANO, linha: 1, x: k * passo, y: -y0 + 14.0 * e + ENTRE_LINHAS, fundo: 14 });
        }
        Self::montar(&us, semente)
    }

    fn montar(us: &[Unidade], semente: u64) -> Self {
        let mut b = Batalha::vazia(semente);
        let mut id = 0u64;
        for u in us {
            let s = if u.lado == 0 { 1.0 } else { -1.0 };
            let (equipamento, soma) = tropa(u.tropa);
            let base = b.homens();
            for k in 0..10 * u.fundo {
                let (col, fila) = (k % 10, k / 10);
                let mut f = Homem::gerar(id, semente);
                f.equipamento = equipamento.clone();
                f.tracos.treino = (f.tracos.treino + soma[0]).clamp(0.0, 1.0);
                f.tracos.disciplina = (f.tracos.disciplina + soma[1]).clamp(0.0, 1.0);
                f.tracos.coragem = (f.tracos.coragem + soma[2]).clamp(0.0, 1.0);
                let x = u.x + (col as f32 - 4.5) * ESPACO_DENSO;
                let y = u.y - s * fila as f32 * ESPACO_DENSO;
                let v = if u.linha == 0 { 1.3 * s } else { 0.0 };
                b.por(f, x, y, (0.0, s), u.lado, (0.0, v), 0.6, false);
                *b.fila.last_mut().expect("homem") = fila as u16;
                *b.tropa.last_mut().expect("homem") = u.tropa;
                id += 1;
            }
            b.fazer_amigos(base, 10 * u.fundo, 10);
            b.formar_companhias(base, 10 * u.fundo, 10);
            let c: &mut Companhia = b.companhias.last_mut().expect("companhia");
            c.tropa = u.tropa;
            c.linha = u.linha;
            c.acompanha = u.linha > 0;
        }
        for lado in 0..2u8 {
            let s = if lado == 0 { 1.0 } else { -1.0 };
            let fundo = us.iter().filter(|u| u.lado == lado).map(|u| -s * u.y + u.fundo as f32 * ESPACO_DENSO).fold(0.0, f32::max);
            b.por_general(lado, id + lado as u64, semente, -s * (fundo + crate::comando::GENERAL_ATRAS), (0.0, s));
        }
        b
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::HZ;

    fn media_y(b: &Batalha, tropa: u8) -> f32 {
        let v: Vec<f32> = (0..b.homens()).filter(|&i| b.tropa[i] == tropa && b.apto(i)).map(|i| b.y[i]).collect();
        v.iter().sum::<f32>() / v.len().max(1) as f32
    }
    fn firmes(b: &Batalha, tropa: u8) -> f32 {
        let n = (0..b.homens()).filter(|&i| b.tropa[i] == tropa).count();
        (0..b.homens()).filter(|&i| b.tropa[i] == tropa && b.apto(i)).count() as f32 / n as f32
    }

    /// Três linhas romanas em xadrez; no choque só a da frente luta e fecha os vãos.
    #[test]
    fn linhas_de_tras_esperam_fora_da_luta() {
        let mut b = Batalha::punica_de(3, 60.0, 5);
        let xs = |b: &Batalha, l: u8| b.companhias.iter().filter(|c| c.lado == 0 && c.linha == l).map(|c| c.ox).collect::<Vec<_>>();
        let (h, p) = (xs(&b, 0), xs(&b, 1));
        assert!((p[0] - h[0] - PASSO_MANIPULO * 0.5).abs() < 0.1, "xadrez");
        for _ in 0..50 * HZ {
            b.passo();
        }
        assert!(b.companhias.iter().filter(|c| c.tropa == HASTATUS).all(|c| c.ordem().filas == 20), "vãos fechados");
        assert!(media_y(&b, HASTATUS) - media_y(&b, PRINCEPS) > 15.0);
        assert!(media_y(&b, PRINCEPS) - media_y(&b, TRIARIUS) > 15.0);
        assert!(firmes(&b, PRINCEPS) > 0.99 && firmes(&b, TRIARIUS) > 0.99);
        // Quem espera não é estátua: está fora do lugar exato e parte olha em volta.
        let v: Vec<usize> = (0..b.homens()).filter(|&i| b.tropa[i] == PRINCEPS).collect();
        let fora = v
            .iter()
            .filter(|&&i| {
                let c = &b.companhias[b.companhia[i] as usize];
                let (x, y) = c.lugar(b.lugar[i], c.ordem());
                (b.x[i] - x).powi(2) + (b.y[i] - y).powi(2) > 0.01
            })
            .count();
        assert!(fora * 2 > v.len(), "fora do lugar {fora} de {}", v.len());
        assert!(v.iter().filter(|&&i| b.olha[i].abs() > 0.3).count() * 10 > v.len());
    }

    /// Trocar as linhas em plena luta: a da frente sai pelos vãos e a segunda toma o lugar dela.
    #[test]
    fn linha_da_frente_sai_e_a_segunda_entra() {
        let mut b = Batalha::punica_de(3, 60.0, 5);
        for _ in 0..50 * HZ {
            b.passo();
        }
        assert_eq!(b.trocar_linhas(0), Ok(crate::doutrina::Troca { entra: PRINCEPS, sai: HASTATUS, repetida: false }));
        for _ in 0..60 * HZ {
            b.passo();
        }
        assert!(media_y(&b, PRINCEPS) > media_y(&b, HASTATUS) + 8.0, "p {} h {}", media_y(&b, PRINCEPS), media_y(&b, HASTATUS));
        assert!(firmes(&b, HASTATUS) > 0.6 && firmes(&b, PRINCEPS) > 0.7, "h {} p {}", firmes(&b, HASTATUS), firmes(&b, PRINCEPS));
    }

    /// Um esbarrão não tira o general do campo.
    #[test]
    fn general_empurrado_freia() {
        let mut b = Batalha::punica_de(3, 200.0, 3);
        let i = (0..b.homens()).find(|&i| b.posto[i] == crate::comando::GENERAL && b.lado[i] == 0).expect("general");
        b.vy[i] = -2.0;
        let y = b.y[i];
        for _ in 0..10 * HZ {
            b.passo();
        }
        assert!((b.y[i] - y).abs() < 2.0, "deslizou {:.1} m", y - b.y[i]);
    }

    /// Perna inutilizada, acordado no chão: rasteja para trás.
    #[test]
    fn ferido_na_perna_rasteja_para_tras() {
        let mut b = Batalha::punica_de(3, 200.0, 3);
        let i = (0..b.homens()).find(|&i| b.tropa[i] == TRIARIUS && b.lugar[i] == 55).expect("última fileira");
        b.ferida[i][crate::combate::PERNA_ESQ] = 0.9;
        b.postura[i] = crate::CAIDO;
        let y = b.y[i];
        for _ in 0..20 * HZ {
            b.passo();
        }
        assert!(b.postura[i] == crate::CAIDO && b.y[i] < y - 0.8, "andou {}", y - b.y[i]);
    }

    /// Na frente inteira, a corneta do general não chega às pontas: chega de corneteiro em corneteiro. E tocar
    /// de novo no meio da troca não chama outra linha.
    #[test]
    fn corneta_em_cadeia_chega_as_pontas() {
        let mut b = Batalha::punica(7, 20.0);
        for _ in 0..25 * HZ {
            b.passo();
        }
        let t = b.trocar_linhas(0).unwrap();
        let marcas = |b: &Batalha| b.companhias.iter().filter(|c| c.destino.is_some()).count();
        assert_eq!(marcas(&b), MANIPULOS);
        // Como se a corneta do general só alcançasse o meio da linha.
        b.toques.retain(|t| b.companhias[t.companhia as usize].ox.abs() < 60.0);
        for _ in 0..2 * HZ {
            b.passo();
        }
        assert_eq!(b.trocar_linhas(0).unwrap(), crate::doutrina::Troca { repetida: true, ..t });
        b.toques.retain(|t| b.companhias[t.companhia as usize].ox.abs() < 60.0);
        for _ in 0..10 * HZ {
            b.passo();
        }
        let n = b.companhias.iter().filter(|c| c.tropa == PRINCEPS && c.ordens.iter().any(|o| o.ensaiada)).count();
        assert!(n >= 28, "{n} de {MANIPULOS}");
        assert!(b.companhias.iter().filter(|c| c.tropa == TRIARIUS).all(|c| c.ordens.iter().all(|o| !o.ensaiada)));
    }
}
