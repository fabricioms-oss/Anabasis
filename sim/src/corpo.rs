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
