//! Ficha do homem. Existe fora da batalha e pode ser salva, para passar de uma batalha a outra.
//! O estado de batalha (posição, velocidade, medo do momento) fica em `sim`, nunca aqui.

use serde::{Deserialize, Serialize};

pub mod sorteio;

/// Versão do formato de arquivo. Subir quando um campo mudar de sentido.
pub const VERSAO_FORMATO: u32 = 3;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Homem {
    pub id: u64,
    pub nome: String,
    pub corpo: Corpo,
    pub tracos: Tracos,
    pub equipamento: Equipamento,
    /// Ids dos amigos. Os laços nascem na formação e passam de uma batalha para outra.
    #[serde(default)]
    pub amigos: Vec<u64>,
}

/// Medidas do corpo. São a fonte única para os três degraus.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Corpo {
    pub altura_m: f32,
    pub massa_kg: f32,
    /// Largura de ombro a ombro.
    pub ombros_m: f32,
    /// Profundidade do peito às costas.
    pub peito_m: f32,
}

/// Traços estáveis, de 0 a 1. A mente do momento (medo, raiva) fica na batalha.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tracos {
    pub forca: f32,
    pub resistencia: f32,
    pub treino: f32,
    pub disciplina: f32,
    pub coragem: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Equipamento {
    pub nome: String,
    pub lanca_m: f32,
    pub lanca_kg: f32,
    pub escudo_kg: f32,
    pub escudo_diametro_m: f32,
    pub armadura_kg: f32,
    #[serde(default)]
    pub arma: Arma,
    #[serde(default)]
    pub escudo: Escudo,
}

/// Arma de mão. `lanca_m` e `lanca_kg` valem para a arma, seja qual for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Arma {
    #[default]
    Lanca,
    Espada,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Escudo {
    #[default]
    Redondo,
    /// Escudo longo romano: 2,5 por 4 pés (Políbio 6.23), cerca de 0,75 por 1,2 m.
    Scutum,
}

impl Equipamento {
    /// Infantaria genérica a pé, sem época. Valores provisórios (estimativa), a conferir com fontes na 1b e na 1d.
    pub fn infantaria_generica() -> Self {
        Equipamento {
            nome: "infantaria genérica".into(),
            lanca_m: 2.5,
            lanca_kg: 1.5,
            escudo_kg: 6.0,
            escudo_diametro_m: 0.8,
            armadura_kg: 8.0,
            arma: Arma::Lanca,
            escudo: Escudo::Redondo,
        }
    }

    /// Hastatus ou príncipe: scutum, gládio, elmo e proteção de tronco (Políbio 6.23). O pilo ainda não
    /// existe no jogo. Pesos: estimativa.
    pub fn legionario() -> Self {
        Equipamento {
            nome: "legionário".into(),
            lanca_m: 0.75,
            lanca_kg: 1.0,
            escudo_kg: 8.0,
            escudo_diametro_m: 0.75,
            armadura_kg: 10.0,
            arma: Arma::Espada,
            escudo: Escudo::Scutum,
        }
    }

    /// Triário: como os outros, com a lança (hasta) no lugar do pilo (Políbio 6.23).
    pub fn triario() -> Self {
        Equipamento { nome: "triário".into(), lanca_m: 2.3, lanca_kg: 1.5, arma: Arma::Lanca, ..Self::legionario() }
    }

    /// Africano: lança, escudo redondo e armadura romana tomada.
    pub fn africano() -> Self {
        Equipamento { nome: "africano".into(), lanca_m: 2.4, lanca_kg: 1.5, escudo_kg: 7.0, armadura_kg: 10.0, ..Self::infantaria_generica() }
    }

    pub fn massa_kg(&self) -> f32 {
        self.lanca_kg + self.escudo_kg + self.armadura_kg
    }
}

impl Homem {
    /// Massa total que empurra e é empurrada: corpo mais equipamento.
    pub fn massa_total_kg(&self) -> f32 {
        self.corpo.massa_kg + self.equipamento.massa_kg()
    }

    /// Gera um homem a partir do id e da semente. Mesma entrada, mesmo homem, em qualquer máquina.
    /// Distribuições provisórias (estimativa), a conferir com fontes na 1b.
    pub fn gerar(id: u64, semente: u64) -> Self {
        let mut s = sorteio::Sorteio::novo(semente ^ id.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let altura_m = 1.70 + 0.07 * s.normal();
        let massa_kg = 66.0 + 70.0 * (altura_m - 1.70) + 6.0 * s.normal();
        let traco = |s: &mut sorteio::Sorteio| (0.5 + 0.15 * s.normal()).clamp(0.0, 1.0);
        Homem {
            id,
            nome: format!("Homem {id}"),
            corpo: Corpo {
                altura_m,
                massa_kg,
                ombros_m: 0.45 + 0.02 * s.normal(),
                peito_m: 0.28 + 0.015 * s.normal(),
            },
            tracos: Tracos {
                forca: traco(&mut s),
                resistencia: traco(&mut s),
                treino: traco(&mut s),
                disciplina: traco(&mut s),
                coragem: traco(&mut s),
            },
            equipamento: Equipamento::infantaria_generica(),
            amigos: Vec::new(),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Arquivo {
    versao: u32,
    homens: Vec<Homem>,
}

pub fn salvar(homens: &[Homem]) -> String {
    serde_json::to_string(&Arquivo { versao: VERSAO_FORMATO, homens: homens.to_vec() })
        .expect("ficha serializável")
}

pub fn carregar(texto: &str) -> Result<Vec<Homem>, String> {
    let a: Arquivo = serde_json::from_str(texto).map_err(|e| e.to_string())?;
    if a.versao != VERSAO_FORMATO {
        return Err(format!("formato {} não suportado (esperado {})", a.versao, VERSAO_FORMATO));
    }
    Ok(a.homens)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn salvar_e_carregar_devolve_o_mesmo() {
        let homens: Vec<Homem> = (0..50).map(|i| Homem::gerar(i, 7)).collect();
        assert_eq!(carregar(&salvar(&homens)).unwrap(), homens);
    }

    #[test]
    fn mesma_semente_mesmo_homem() {
        assert_eq!(Homem::gerar(3, 9), Homem::gerar(3, 9));
        assert_ne!(Homem::gerar(3, 9), Homem::gerar(4, 9));
    }
}
