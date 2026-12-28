//! Leis do corpo no degrau 1. Cada número diz de onde vem ou que é estimativa.

/// Rigidez de um corpo nos primeiros 4 cm de compressão: cerca de 7 N/mm.
/// Fontes: massagem cardíaca em pessoas vivas, 286 N a 40 mm; em cadáveres, 588 N a 40 mm
/// (SAE 2006-22-0006); tórax de cadáver em carga rápida, cerca de 27 N/mm (Icke, OSU 2012).
/// Usamos o valor de vivos.
pub const K1: f32 = 7_000.0;
pub const D1: f32 = 0.04;
/// De 4 a 8 cm o corpo endurece até cerca de 3 kN. Estimativa: costelas quebram por volta de 3 kN
/// e forças de esmagamento em multidões passam de 4,5 kN (Fruin 1993).
pub const K2: f32 = 70_000.0;
pub const D2: f32 = 0.08;
/// Além de 8 cm: osso, escudo e armadura. Estimativa, para nada atravessar nada.
pub const K3: f32 = 500_000.0;

/// Força (N) de um corpo comprimido `d` metros.
pub fn forca_compressao(d: f32) -> f32 {
    if d <= 0.0 {
        0.0
    } else if d <= D1 {
        K1 * d
    } else if d <= D2 {
        K1 * D1 + K2 * (d - D1)
    } else {
        K1 * D1 + K2 * (D2 - D1) + K3 * (d - D2)
    }
}

/// Amortecimento de um corpo, N·s/m. Estimativa: cerca de metade do crítico nos primeiros centímetros.
pub const AMORTECIMENTO: f32 = 600.0;
/// Atrito entre corpos (tecido, couro, metal). Estimativa.
pub const ATRITO_CORPO: f32 = 0.4;
/// Atrito do pé com terra firme. Kroemer e Robinson (1971) mediram calçados em pisos de 0,3, 0,6 e 1,0.
pub const ATRITO_CHAO: f32 = 0.6;
pub const G: f32 = 9.81;

/// Força horizontal máxima que as pernas fazem, N: 350 + 300 × força (média 500 N).
/// Fontes: Kroemer (1969, 1971), homens com os pés apoiados fazem pelo menos cerca de 490 N com as mãos
/// ou o ombro; Fruin (1993), 5 pessoas em pânico simulado somaram 3430 N (cerca de 690 N cada);
/// estudo de guarda-corpos do NBS, 3 pessoas empurrando somaram 609 N. Limitada também pelo atrito do pé.
pub fn forca_perna_max(forca: f32) -> f32 {
    350.0 + 300.0 * forca
}

/// Tempo para a perna levar a velocidade até a desejada, s. Estimativa.
pub const TEMPO_PERNA: f32 = 0.1;
/// Giro do corpo pelas pernas. Estimativas.
pub const TORQUE_MAX: f32 = 60.0;
pub const RIGIDEZ_GIRO: f32 = 60.0;
pub const AMORTECIMENTO_GIRO: f32 = 15.0;

// ---------- Equilíbrio e queda (1b.2) ----------

/// Empurrão que sobra depois do que as pernas seguram, dividido pelo peso (tangente da inclinação
/// equivalente), que um passo ainda salva. A ordem frente > lado > trás vem de Moglo e Smeesters (2005),
/// que mediram o maior ângulo de inclinação recuperável com um passo nas quatro direções; os valores são
/// estimativa (cerca de 27°, 20° e 15°). Sem passo, só com os pés no lugar, Hong e Robinovitch acharam
/// perto de 9°.
pub const EQ_FRENTE: f32 = 0.50;
pub const EQ_LADO: f32 = 0.36;
pub const EQ_TRAS: f32 = 0.27;
/// Desmaiado ou morto não dá passo.
pub const EQ_SEM_PERNA: f32 = 0.05;
/// Excesso acumulado (tangente × segundo) até cair: cerca de 0,25 de excesso por 0,2 s, o tempo de reagir
/// e dar o passo. Estimativa.
pub const EQ_TOLERANCIA: f32 = 0.05;
/// Ninguém cai para um lado onde está encostado em alguém ou numa parede que o segura com mais de 10% do
/// peso dele. Em 2D não há tombo de verdade; isto faz o papel do corpo que apoia. Estimativa.
pub const SUPORTE: f32 = 0.1;

/// Caído: corpo deitado, raio do tronco no chão. Estimativa.
pub const CAIDO_RAIO: f32 = 0.15;
/// Tempo sem ninguém em cima para levantar, s. Estimativa.
pub const LEVANTAR_S: f32 = 2.0;
/// Tropeço ao andar por cima de um caído: chance por segundo a 1,3 m/s, só acima de 0,5 m/s. Estimativa.
pub const TROPECO_TAXA: f32 = 0.5;
pub const TROPECO_VMIN: f32 = 0.5;

// ---------- Sufocamento (1b.2) ----------

/// Abaixo disto o peito ainda respira. Estimativa entre a força que um homem de meia-idade deixa de
/// conseguir resistir (242 N, citado pela UBC a partir de estudos biomecânicos) e a carga que voluntários
/// acharam intolerável em poucos segundos (média 418 N, de 116 a 774 N, Hopkins et al.).
pub const PEITO_MIN: f32 = 250.0;
/// Tempo até a morte com força constante no peito: lei de potência pelos dois pontos citados por Still
/// e pela UBC, 6227 N por 15 s e 1112 N por 4 a 6 min. Com expoente 1,75, 1112 N dá 5,1 min.
pub const PEITO_REF: f32 = 6227.0;
pub const T_REF: f32 = 15.0;

/// Fração da dose letal acumulada por segundo. Expoente 1,75 feito só com raízes (determinístico).
pub fn taxa_sufocamento(f: f32) -> f32 {
    if f <= PEITO_MIN {
        return 0.0;
    }
    let r = f / PEITO_REF;
    let s = r.sqrt();
    r * s * s.sqrt() / T_REF
}

/// Desmaio na metade da dose, acorda abaixo de 0,3, morte em 1. Recupera 1/60 da dose por segundo
/// quando respira. Estimativas.
pub const DESMAIO: f32 = 0.5;
pub const ACORDA: f32 = 0.3;
pub const RECUPERA: f32 = 1.0 / 60.0;
/// Peso da pressão dos lados no peito. Relatos de esmagamento: quem foi comprimido de frente e de trás
/// parou de respirar, quem foi comprimido dos lados escapou (Ngai et al., citado pela UNDRR). Estimativa.
pub const LATERAL_PEITO: f32 = 0.3;

// ---------- Andar em multidão (1b.2) ----------

/// Quem só anda (não empurra) não pisa mais rápido do que o espaço à frente permite:
/// velocidade ≤ (distância ao da frente − ESPACO_MIN) / T. T = 0,5 s é o tempo líquido constante entre
/// pedestres que reproduz o diagrama de Weidmann com densidade máxima de 5,4 por m² (Johansson,
/// arXiv 0908.3118). ESPACO_MIN = 1/√5,4 = 0,43 m é a distância entre centros nessa densidade máxima.
pub const INTERVALO_T: f32 = 0.5;
pub const ESPACO_MIN: f32 = 0.43;
