//! Batalha sem gráfico. Passo fixo, semente, resultado igual com qualquer número de núcleos.
//!
//! Regra do determinismo: cada homem calcula o próprio estado novo lendo só o estado do subpasso
//! anterior (nunca o novo de um vizinho), e os vizinhos são percorridos sempre na mesma ordem.
//!
//! 1b.1: corpo de dois círculos (ombros) com massa, giro, compressão com amortecimento, atrito entre
//! corpos e pernas de força limitada.
//! 1b.2: queda quando o empurrão passa do que as pernas e um passo seguram; caído vira corpo deitado
//! que se pode pisar e em que se tropeça; sufocamento pela pressão no peito; quem só anda respeita o
//! espaço livre à frente. A vontade (para onde andar, se empurra, com quanto esforço) ainda é fixa por
//! cenário; a mente entra na 1c.

pub mod combate;
pub mod cenario;
pub mod comando;
pub mod doutrina;
pub mod general;
pub mod sinal;
pub mod corpo;
mod grade;
pub mod mente;

use corpo::*;
use ficha::Homem;
use grade::{Grade, CELULA};
use combate::Acao;
use mente::{Campo, Pensamento};
#[cfg(feature = "paralelo")]
use rayon::prelude::*;

/// Passos por segundo da simulação.
pub const HZ: u32 = 30;
/// Subpassos por passo, para o contato duro ficar estável (120 Hz).
pub const SUBPASSOS: u32 = 4;
pub const DT: f32 = 1.0 / HZ as f32;
const H: f32 = DT / SUBPASSOS as f32;
/// Célula da grade de caídos: alcance de um corpo deitado (meia altura + raio) mais o de quem pisa.
const CELULA_CAIDOS: f32 = 1.3;

pub const EM_PE: u8 = 0;
pub const CAIDO: u8 = 1;
pub const CONSCIENTE: u8 = 0;
pub const DESMAIADO: u8 = 1;
pub const MORTO: u8 = 2;
pub const MOTIVO_NENHUM: u8 = 0;
pub const MOTIVO_SUFOCADO: u8 = 1;

/// Parede reta. O lado permitido é onde (p − ponto) · normal ≥ 0.
#[derive(Clone, Copy)]
pub struct Parede {
    pub px: f32,
    pub py: f32,
    pub nx: f32,
    pub ny: f32,
    /// Se a força contra esta parede entra na medida `contra_parede`.
    pub medida: bool,
}

#[derive(Clone, Copy, Default)]
struct Novo {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    fx: f32,
    fy: f32,
    w: f32,
    pressao: f32,
    parede: f32,
    compressao: f32,
    uso: f32,
    carga_peito: f32,
    falta_ar: f32,
    deseq: f32,
    tempo_livre: f32,
    postura: u8,
    condicao: u8,
    motivo: u8,
}

/// Rastejar com uma perna inútil, m/s, e giro no chão, 1/s. Estimativas.
const V_RASTEJO: f32 = 0.2;
const GIRO_RASTEJO: f32 = 0.4;

#[derive(Default)]
pub struct Batalha {
    pub passo: u64,
    pub semente: u64,
    pub fichas: Vec<Homem>,
    // Estado de batalha, um vetor por grandeza (SoA).
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    /// Em pé: para onde está virado. Caído: direção do corpo no chão, dos pés à cabeça.
    pub fx: Vec<f32>,
    pub fy: Vec<f32>,
    /// Velocidade de giro, rad/s.
    pub w: Vec<f32>,
    pub lado: Vec<u8>,
    pub postura: Vec<u8>,
    pub condicao: Vec<u8>,
    pub motivo: Vec<u8>,
    /// Soma das forças de contato que o homem sofre, N (último subpasso).
    pub pressao: Vec<f32>,
    /// Força que aperta o peito (frente contra trás, lados com peso menor, ou gente em cima), N.
    pub carga_peito: Vec<f32>,
    /// Fração da dose letal de sufocamento acumulada (1 = morte).
    pub falta_ar: Vec<f32>,
    /// Força dele contra as paredes medidas, N (último subpasso).
    pub contra_parede: Vec<f32>,
    /// Maior compressão do corpo dele, m (último subpasso).
    pub compressao: Vec<f32>,
    deseq: Vec<f32>,
    tempo_livre: Vec<f32>,
    /// Medo de 0 a 1 e se está fugindo (1c).
    pub medo: Vec<f32>,
    /// Desgaste do ânimo, 0 a 1: o que a batalha já tirou dele (`mente.rs`).
    pub desgaste: Vec<f32>,
    pub fuga: Vec<u8>,
    /// Já fugiu alguma vez nesta batalha.
    pub fugiu: Vec<bool>,
    /// Recuando para fora do alcance, sem fugir (pulso de luta).
    pub recuo: Vec<u8>,
    /// Cansaço de 0 a 1 e fração da força disponível das pernas usada no último subpasso.
    pub cansaco: Vec<f32>,
    uso_perna: Vec<f32>,
    /// Ordem recebida (do cenário, até a etapa 2): para onde e com que esforço, e se empurra.
    pub ordem_vx: Vec<f32>,
    pub ordem_vy: Vec<f32>,
    pub ordem_esforco: Vec<f32>,
    pub ordem_empurra: Vec<bool>,
    /// Índices dos amigos na batalha (u32::MAX = vazio).
    amigos: Vec<[u32; 4]>,
    /// Fileira na formação inicial (0 = frente).
    pub fila: Vec<u16>,
    /// Companhia de cada homem (`u16::MAX` para o general), as companhias e o general de cada lado
    /// (`comando::NENHUM` se não há).
    pub companhia: Vec<u16>,
    pub companhias: Vec<comando::Companhia>,
    pub general: [u32; 2],
    /// Última troca de linhas mandada por lado, e quando (s).
    pub ultima_troca: [Option<(doutrina::Troca, f32)>; 2],
    /// Generais que comandam sozinhos, por lado (`general.rs`); `None`: só quem está de fora manda.
    pub planos: [Option<general::Plano>; 2],
    /// Posto de cada homem (`comando::SOLDADO`, `OFICIAL` ou `GENERAL`).
    pub posto: Vec<u8>,
    /// Lugar de cada homem na companhia (fileira × filas + fila, da esquerda) e a versão da ordem da
    /// companhia que ele conhece.
    pub lugar: Vec<u16>,
    pub ordem_versao: Vec<u16>,
    soma_companhia: Vec<(f64, f64, u32)>,
    /// Ordens a caminho (2c) e avisos para o jogador.
    pub toques: Vec<sinal::Toque>,
    pub mensageiros: Vec<sinal::Mensageiro>,
    pub avisos: Vec<String>,
    pub avisos_total: usize,
    /// Ordens dadas agora não avisam companhia por companhia.
    pub mudo: bool,
    /// Tropa de cada homem (`cenario`), alcance da arma e quanto está virado olhando em volta, rad.
    pub tropa: Vec<u8>,
    pub alcance: Vec<f32>,
    pub olha: Vec<f32>,
    /// Inimigo firme perto: arma em guarda.
    pub alerta: Vec<bool>,
    /// Meio dos homens firmes de cada lado.
    centro_firme: [(f32, f32); 2],
    // Combate (1d).
    /// Guarda, estocada ou recuperação, e o tempo que falta.
    pub acao: Vec<u8>,
    acao_t: Vec<f32>,
    /// Direção da estocada em curso.
    golpe_x: Vec<f32>,
    golpe_y: Vec<f32>,
    /// Inimigo escolhido pela mente: se quer estocar e para onde.
    quer_golpe: Vec<bool>,
    mira_x: Vec<f32>,
    mira_y: Vec<f32>,
    /// Gravidade da ferida por região (cabeça, tronco, braço esq., braço dir., perna esq., perna dir.).
    pub ferida: Vec<[f32; combate::REGIOES]>,
    /// Sangramento (L/s) e sangue perdido (L).
    pub sangra: Vec<f32>,
    pub sangue_perdido: Vec<f32>,
    /// Dor e raiva de 0 a 1.
    pub dor: Vec<f32>,
    pub raiva: Vec<f32>,
    /// Estocadas dadas e golpes que feriram, por homem; feridas em companheiros, no total.
    pub estocadas: Vec<u32>,
    pub acertos: Vec<u32>,
    pub fogo_amigo: u64,
    // Vontade do momento: sai da mente (1c) ou, sem mente, é a própria ordem.
    pub alvo_vx: Vec<f32>,
    pub alvo_vy: Vec<f32>,
    pub esforco: Vec<f32>,
    /// Empurra quem está à frente (luta) ou só anda respeitando o espaço livre.
    pub empurra: Vec<bool>,
    // Derivados da ficha.
    massa: Vec<f32>,
    inercia: Vec<f32>,
    raio: Vec<f32>,
    ombro: Vec<f32>,
    perna: Vec<f32>,
    altura: Vec<f32>,
    pub paredes: Vec<Parede>,
    /// Liga queda, sufocamento e cansaço (desligado só no teste de transmissão da força).
    pub fisiologia: bool,
    /// Liga a mente (1c). Desligada, a vontade é a ordem do cenário (testes da 1b).
    pub mente: bool,
    /// Liga o combate (1d).
    pub combate: bool,
    /// Tempo acumulado em ms por parte do passo: mente, corpo, combate (só fora do navegador).
    pub tempos_ms: [f64; 3],
    /// Comprimento do campo em y quando periódico (0 = não é).
    pub periodo_y: f32,
    grade: Grade,
    grade_caidos: Grade,
    lista_caidos: Vec<u32>,
    lista_em_pe: Vec<u32>,
    campo: Campo,
    pensamentos: Vec<Pensamento>,
    acoes: Vec<Acao>,
    novo: Vec<Novo>,
}

impl Batalha {
    fn vazia(semente: u64) -> Self {
        Batalha { semente, fisiologia: true, mente: true, combate: true, general: [comando::NENHUM; 2], ..Default::default() }
    }

    #[allow(clippy::too_many_arguments)]
    fn por(&mut self, f: Homem, x: f32, y: f32, frente: (f32, f32), lado: u8, alvo: (f32, f32), esforco: f32, empurra: bool) {
        let m = f.massa_total_kg();
        let (a, b) = (f.corpo.ombros_m * 0.5, f.corpo.peito_m * 0.5);
        self.massa.push(m);
        self.inercia.push(m * (a * a + b * b) / 4.0);
        self.raio.push(b);
        self.ombro.push((a - b).max(0.0));
        self.perna.push(forca_perna_max(f.tracos.forca).min(ATRITO_CHAO * m * G));
        self.altura.push(f.corpo.altura_m);
        self.alcance.push(combate::alcance_de(&f.equipamento));
        self.tropa.push(cenario::GENERICA);
        self.olha.push(0.0);
        self.alerta.push(false);
        self.fichas.push(f);
        self.x.push(x);
        self.y.push(y);
        self.vx.push(0.0);
        self.vy.push(0.0);
        self.fx.push(frente.0);
        self.fy.push(frente.1);
        self.w.push(0.0);
        self.lado.push(lado);
        self.postura.push(EM_PE);
        self.condicao.push(CONSCIENTE);
        self.motivo.push(MOTIVO_NENHUM);
        for v in [
            &mut self.pressao,
            &mut self.carga_peito,
            &mut self.falta_ar,
            &mut self.contra_parede,
            &mut self.compressao,
            &mut self.deseq,
            &mut self.tempo_livre,
            &mut self.medo,
            &mut self.desgaste,
            &mut self.cansaco,
            &mut self.uso_perna,
        ] {
            v.push(0.0);
        }
        self.fuga.push(0);
        self.fugiu.push(false);
        self.recuo.push(0);
        self.amigos.push([u32::MAX; 4]);
        self.fila.push(0);
        self.companhia.push(u16::MAX);
        self.posto.push(comando::SOLDADO);
        self.lugar.push(0);
        self.ordem_versao.push(0);
        self.acao.push(combate::GUARDA);
        self.quer_golpe.push(false);
        for v in [
            &mut self.acao_t,
            &mut self.golpe_x,
            &mut self.golpe_y,
            &mut self.mira_x,
            &mut self.mira_y,
            &mut self.sangra,
            &mut self.sangue_perdido,
            &mut self.dor,
            &mut self.raiva,
        ] {
            v.push(0.0);
        }
        self.ferida.push([0.0; combate::REGIOES]);
        self.estocadas.push(0);
        self.acertos.push(0);
        self.ordem_vx.push(alvo.0);
        self.ordem_vy.push(alvo.1);
        self.ordem_esforco.push(esforco);
        self.ordem_empurra.push(empurra);
        self.alvo_vx.push(alvo.0);
        self.alvo_vy.push(alvo.1);
        self.esforco.push(esforco);
        self.empurra.push(empurra);
    }

    /// Dois blocos iguais frente a frente, 20 m entre as linhas (se encontram em cerca de 8 s).
    /// Andam a 1,3 m/s com esforço 0,6, sem ordem de empurrar em massa. Cada bloco é dividido em companhias com capitão e
    /// segundo, e cada lado tem um general parado atrás do centro (2 homens a mais que `homens`).
    pub fn nova(homens: usize, semente: u64) -> Self {
        Self::nova_a(homens, semente, 20.0)
    }

    /// A mesma cena com `vao` metros entre as linhas.
    pub fn nova_a(homens: usize, semente: u64, vao: f32) -> Self {
        let meio_vao = vao * 0.5;
        let por_lado = homens / 2;
        let largura = ((por_lado as f32).sqrt() * 2.0).ceil() as usize; // bloco mais largo que fundo
        let espaco = 0.9;
        let mut b = Batalha::vazia(semente);
        for i in 0..homens {
            let f = Homem::gerar(i as u64, semente);
            let lado = if i < por_lado { 0 } else { 1 };
            let k = if lado == 0 { i } else { i - por_lado };
            let col = (k % largura) as f32;
            let fila = (k / largura) as f32;
            let x = (col - largura as f32 / 2.0) * espaco;
            let s = if lado == 0 { 1.0 } else { -1.0 };
            let y = -s * (meio_vao + fila * espaco);
            b.por(f, x, y, (0.0, s), lado, (0.0, 1.3 * s), 0.6, false);
            *b.fila.last_mut().expect("homem") = (k / largura) as u16;
        }
        b.fazer_amigos(0, por_lado, largura);
        b.fazer_amigos(por_lado, homens - por_lado, largura);
        b.formar_companhias(0, por_lado, largura);
        b.formar_companhias(por_lado, homens - por_lado, largura);
        let fundo = |n: usize| meio_vao + n.div_ceil(largura) as f32 * espaco + comando::GENERAL_ATRAS;
        b.por_general(0, homens as u64, semente, -fundo(por_lado), (0.0, 1.0));
        b.por_general(1, homens as u64 + 1, semente, fundo(homens - por_lado), (0.0, -1.0));
        b
    }

    /// Dois blocos frente a frente, 20 m entre as linhas: lado 0 (azul) com `larg_a` × `fundo_a`,
    /// lado 1 (vermelho) com `larg_b` × `fundo_b`, centrados em x = 0. Mesma vontade da cena padrão,
    /// com companhias e um general por lado.
    pub fn frente(larg_a: usize, fundo_a: usize, larg_b: usize, fundo_b: usize, semente: u64) -> Self {
        Self::frente_a(larg_a, fundo_a, larg_b, fundo_b, semente, 20.0)
    }

    /// A mesma cena com `vao` metros entre as linhas.
    pub fn frente_a(larg_a: usize, fundo_a: usize, larg_b: usize, fundo_b: usize, semente: u64, vao: f32) -> Self {
        let meio_vao = vao * 0.5;
        let espaco = 0.9;
        let mut b = Batalha::vazia(semente);
        let mut id = 0u64;
        for (lado, larg, fundo) in [(0u8, larg_a, fundo_a), (1u8, larg_b, fundo_b)] {
            let s = if lado == 0 { 1.0 } else { -1.0 };
            for k in 0..larg * fundo {
                let (col, fila) = ((k % larg) as f32, k / larg);
                let x = (col - larg as f32 / 2.0) * espaco;
                let y = -s * (meio_vao + fila as f32 * espaco);
                b.por(Homem::gerar(id, semente), x, y, (0.0, s), lado, (0.0, 1.3 * s), 0.6, false);
                *b.fila.last_mut().expect("homem") = fila as u16;
                id += 1;
            }
        }
        b.fazer_amigos(0, larg_a * fundo_a, larg_a);
        b.fazer_amigos(larg_a * fundo_a, larg_b * fundo_b, larg_b);
        b.formar_companhias(0, larg_a * fundo_a, larg_a);
        b.formar_companhias(larg_a * fundo_a, larg_b * fundo_b, larg_b);
        let atras = |fundo: usize| meio_vao + fundo as f32 * espaco + comando::GENERAL_ATRAS;
        b.por_general(0, id, semente, -atras(fundo_a), (0.0, 1.0));
        b.por_general(1, id + 1, semente, atras(fundo_b), (0.0, -1.0));
        b
    }

    /// Troca a ordem inicial de todos para empurrar em massa (só para testes e medidas).
    pub fn mandar_empurrar(&mut self) {
        self.ordem_empurra.fill(true);
        self.empurra.fill(true);
        for c in &mut self.companhias {
            c.ordens[0].empurra = true;
            c.mandada.empurra = true;
        }
    }

    /// Laços nascem na formação: cada vizinho de fila ou de coluna vira amigo com chance de 60%
    /// (estimativa). Guardados na ficha (ids) e aqui (índices).
    fn fazer_amigos(&mut self, base: usize, por_lado: usize, largura: usize) {
        for i in base..base + por_lado {
            let k = i - base;
            let (col, fila) = (k % largura, k / largura);
            let mut s = ficha::sorteio::Sorteio::novo(self.semente ^ 0xA5A5_0000 ^ i as u64);
            let mut n = 0;
            let candidatos = [
                (col.wrapping_sub(1), fila),
                (col + 1, fila),
                (col, fila.wrapping_sub(1)),
                (col, fila + 1),
            ];
            for (c, f) in candidatos {
                let j = base + f * largura + c;
                if c >= largura || f == usize::MAX || j >= base + por_lado || j >= self.homens() || s.unif() >= 0.6 {
                    continue;
                }
                self.amigos[i][n] = j as u32;
                let id = self.fichas[j].id;
                self.fichas[i].amigos.push(id);
                n += 1;
            }
        }
    }

    /// Bloco parado de `largura` × `fundo` homens, todos com a mesma disciplina, virados para +y.
    /// Para o teste de contágio do medo.
    pub fn bloco(largura: usize, fundo: usize, semente: u64, disciplina: f32) -> Self {
        let mut b = Batalha::vazia(semente);
        let espaco = 0.9;
        for k in 0..largura * fundo {
            let mut f = Homem::gerar(k as u64, semente);
            f.tracos.disciplina = disciplina;
            let (col, fila) = ((k % largura) as f32, (k / largura) as f32);
            b.por(f, (col - largura as f32 / 2.0) * espaco, -fila * espaco, (0.0, 1.0), 0, (0.0, 0.0), 0.3, false);
        }
        b.fazer_amigos(0, largura * fundo, largura);
        b
    }

    /// Corredor com `largura` homens lado a lado e `fileiras` de fundo, empurrando contra uma parede
    /// em y = 0. Paredes laterais sem atrito. Todos querem avançar com o mesmo esforço.
    pub fn coluna(fileiras: usize, largura: usize, semente: u64, esforco: f32) -> Self {
        let passo_lado = 0.50;
        let meia = largura as f32 * passo_lado * 0.5;
        let mut b = Batalha {
            paredes: vec![
                Parede { px: 0.0, py: 0.0, nx: 0.0, ny: -1.0, medida: true },
                Parede { px: -meia, py: 0.0, nx: 1.0, ny: 0.0, medida: false },
                Parede { px: meia, py: 0.0, nx: -1.0, ny: 0.0, medida: false },
            ],
            mente: false,
            combate: false,
            ..Batalha::vazia(semente)
        };
        for f in 0..fileiras {
            for k in 0..largura {
                let id = (f * largura + k) as u64;
                let x = (k as f32 - (largura as f32 - 1.0) * 0.5) * passo_lado;
                let y = -(0.15 + 0.30 * f as f32);
                b.por(Homem::gerar(id, semente), x, y, (0.0, 1.0), 0, (0.0, 1.3), esforco, true);
            }
        }
        b
    }

    /// Corredor periódico de 4 m × 20 m com `densidade` homens por m², todos andando a 1,34 m/s
    /// (velocidade livre de Weidmann) sem empurrar. Espaçamento parecido nas duas direções, como numa
    /// multidão livre, e não em filas.
    pub fn corredor(densidade: f32, semente: u64) -> Self {
        let (largura, comprimento) = (4.0f32, 20.0f32);
        let faixas = ((largura * densidade.sqrt()).round() as usize).clamp(1, 8);
        let passo_lado = largura / faixas as f32;
        let por_faixa = ((densidade * largura * comprimento) / faixas as f32).round().max(1.0) as usize;
        let espaco = comprimento / por_faixa as f32;
        let meia = largura * 0.5;
        let mut b = Batalha {
            paredes: vec![
                Parede { px: -meia, py: 0.0, nx: 1.0, ny: 0.0, medida: false },
                Parede { px: meia, py: 0.0, nx: -1.0, ny: 0.0, medida: false },
            ],
            periodo_y: comprimento,
            mente: false,
            combate: false,
            ..Batalha::vazia(semente)
        };
        for k in 0..faixas {
            for f in 0..por_faixa {
                let id = (k * por_faixa + f) as u64;
                let x = -meia + passo_lado * (k as f32 + 0.5);
                let y = espaco * (f as f32 + if k % 2 == 0 { 0.25 } else { 0.75 });
                b.por(Homem::gerar(id, semente), x, y, (0.0, 1.0), 0, (0.0, 1.34), 1.0, false);
            }
        }
        b
    }

    pub fn homens(&self) -> usize {
        self.x.len()
    }

    /// Avança um passo (SUBPASSOS subpassos). Usa o conjunto de núcleos ativo do rayon.
    fn montar_caidos(&mut self) {
        self.lista_caidos.clear();
        for i in 0..self.homens() {
            if self.postura[i] == CAIDO {
                self.lista_caidos.push(i as u32);
            }
        }
        if self.lista_caidos.is_empty() {
            self.grade_caidos.montar(&[], &[], &[], CELULA_CAIDOS, 0.0);
        } else {
            let lista = std::mem::take(&mut self.lista_caidos);
            self.grade_caidos.montar(&self.x, &self.y, &lista, CELULA_CAIDOS, self.periodo_y);
            self.lista_caidos = lista;
        }
    }

    /// Cada homem pensa (medo, fuga, para onde e com quanto esforço) lendo o passo anterior.
    fn pensar_todos(&mut self) {
        let mut campo = std::mem::take(&mut self.campo);
        campo.montar(self);
        self.campo = campo;
        if !self.companhias.is_empty() {
            self.generais_passo();
            self.doutrina_passo();
            self.sinais_passo();
        }
        let mut ps = std::mem::take(&mut self.pensamentos);
        let b = &*self;
        #[cfg(feature = "paralelo")]
        (0..b.homens()).into_par_iter().map(|i| b.pensar(i)).collect_into_vec(&mut ps);
        #[cfg(not(feature = "paralelo"))]
        {
            ps.clear();
            ps.extend((0..b.homens()).map(|i| b.pensar(i)));
        }
        for (i, p) in ps.iter().enumerate() {
            self.alvo_vx[i] = p.alvo_vx;
            self.alvo_vy[i] = p.alvo_vy;
            self.esforco[i] = p.esforco;
            self.empurra[i] = p.empurra;
            self.medo[i] = p.medo;
            self.desgaste[i] = p.desgaste;
            self.fuga[i] = p.fuga;
            self.fugiu[i] |= p.fuga != 0;
            self.recuo[i] = p.recuo;
            self.olha[i] = p.olha;
            self.alerta[i] = p.alerta;
            self.quer_golpe[i] = p.quer_golpe;
            self.mira_x[i] = p.mira_x;
            self.mira_y[i] = p.mira_y;
            if p.aprende > self.ordem_versao[i] {
                self.ordem_versao[i] = p.aprende;
            }
        }
        self.pensamentos = ps;
    }

    pub fn passo(&mut self) {
        #[cfg(feature = "paralelo")]
        let t0 = std::time::Instant::now();
        // A grade guarda só quem está em pé: todos os usos dela descartam os caídos, que têm grade
        // própria. Quem se levanta no meio do passo entra na grade no passo seguinte.
        let mut lista = std::mem::take(&mut self.lista_em_pe);
        lista.clear();
        lista.extend((0..self.homens() as u32).filter(|&i| self.postura[i as usize] == EM_PE));
        self.grade.montar(&self.x, &self.y, &lista, CELULA, self.periodo_y);
        self.lista_em_pe = lista;
        self.atualizar_companhias();
        if self.mente {
            self.montar_caidos();
            self.pensar_todos();
        }
        #[cfg(feature = "paralelo")]
        let t1 = std::time::Instant::now();
        let mut novo = std::mem::take(&mut self.novo);
        for sub in 0..SUBPASSOS {
            self.montar_caidos();
            let b = &*self;
            #[cfg(feature = "paralelo")]
            (0..b.homens()).into_par_iter().map(|i| b.calcular(i, sub)).collect_into_vec(&mut novo);
            #[cfg(not(feature = "paralelo"))]
            {
                novo.clear();
                novo.extend((0..b.homens()).map(|i| b.calcular(i, sub)));
            }
            for (i, s) in novo.iter().enumerate() {
                self.x[i] = s.x;
                self.y[i] = if self.periodo_y > 0.0 {
                    s.y - self.periodo_y * (s.y / self.periodo_y).floor()
                } else {
                    s.y
                };
                self.vx[i] = s.vx;
                self.vy[i] = s.vy;
                self.fx[i] = s.fx;
                self.fy[i] = s.fy;
                self.w[i] = s.w;
                self.pressao[i] = s.pressao;
                self.contra_parede[i] = s.parede;
                self.compressao[i] = s.compressao;
                self.carga_peito[i] = s.carga_peito;
                self.falta_ar[i] = s.falta_ar;
                self.deseq[i] = s.deseq;
                self.tempo_livre[i] = s.tempo_livre;
                self.postura[i] = s.postura;
                self.condicao[i] = s.condicao;
                self.motivo[i] = s.motivo;
                self.uso_perna[i] = s.uso;
            }
        }
        self.novo = novo;
        if self.fisiologia {
            for i in 0..self.homens() {
                self.cansaco[i] = mente::cansar(self.cansaco[i], self.uso_perna[i], self.postura[i] == EM_PE);
            }
        }
        #[cfg(feature = "paralelo")]
        let t2 = std::time::Instant::now();
        if self.combate {
            let mut acoes = std::mem::take(&mut self.acoes);
            let b = &*self;
            #[cfg(feature = "paralelo")]
            (0..b.homens()).into_par_iter().map(|i| b.combater(i)).collect_into_vec(&mut acoes);
            #[cfg(not(feature = "paralelo"))]
            {
                acoes.clear();
                acoes.extend((0..b.homens()).map(|i| b.combater(i)));
            }
            self.ferir_e_sangrar(&acoes);
            self.acoes = acoes;
        }
        #[cfg(feature = "paralelo")]
        {
            let t3 = std::time::Instant::now();
            self.tempos_ms[0] += (t1 - t0).as_secs_f64() * 1000.0;
            self.tempos_ms[1] += (t2 - t1).as_secs_f64() * 1000.0;
            self.tempos_ms[2] += (t3 - t2).as_secs_f64() * 1000.0;
        }
        self.passo += 1;
    }

    /// Diferença de posição i − j, com a menor imagem quando o campo é periódico.
    fn rel(&self, i: usize, j: usize) -> (f32, f32) {
        let dx = self.x[i] - self.x[j];
        let mut dy = self.y[i] - self.y[j];
        if self.periodo_y > 0.0 {
            dy -= self.periodo_y * (dy / self.periodo_y + 0.5).floor();
        }
        (dx, dy)
    }

    /// Os dois círculos do corpo em pé, com o centro em (cx, cy).
    fn circulos(&self, i: usize, cx: f32, cy: f32) -> [(f32, f32); 2] {
        let (sx, sy) = (self.fy[i] * self.ombro[i], -self.fx[i] * self.ombro[i]);
        [(cx + sx, cy + sy), (cx - sx, cy - sy)]
    }

    /// Menor distância de (px, py) ao eixo do corpo deitado de k, com o centro em (cx, cy).
    fn dist_deitado(&self, k: usize, cx: f32, cy: f32, px: f32, py: f32) -> f32 {
        let meio = (self.altura[k] * 0.5 - CAIDO_RAIO).max(0.0);
        let (ux, uy) = (self.fx[k], self.fy[k]);
        let t = ((px - cx) * ux + (py - cy) * uy).clamp(-meio, meio);
        let (qx, qy) = (cx + ux * t - px, cy + uy * t - py);
        (qx * qx + qy * qy).sqrt()
    }

    /// Número de 0 a 1 sorteado de forma determinística por homem, passo e subpasso.
    pub(crate) fn sorte(&self, i: usize, sub: u32) -> f32 {
        let tempo = self.passo * SUBPASSOS as u64 + sub as u64;
        let mut s = ficha::sorteio::Sorteio::novo(
            self.semente ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (tempo << 20),
        );
        s.unif()
    }

    /// Quem é de uma companhia, não foge e quer andar devagar ou para trás fica de frente para onde a
    /// companhia olha (parado, ajustando o lugar ou recuando de frente).
    fn frente_parado(&self, i: usize, ux: f32, uy: f32, vd: f32) -> Option<(f32, f32)> {
        let c = self.companhia[i];
        if c == u16::MAX || self.fuga[i] != 0 {
            return None;
        }
        let comp = &self.companhias[c as usize];
        // Quem espera olha em volta: o corpo acompanha metade do giro da cabeça.
        let a = 0.5 * self.olha[i];
        let (fx, fy) = (comp.fx - a * comp.fy, comp.fy + a * comp.fx);
        let m = (fx * fx + fy * fy).sqrt();
        // Passo curto para se ajeitar é dado de frente para o inimigo, sem virar o corpo.
        (vd < 0.75 || self.recuo[i] != 0 || ux * comp.fx + uy * comp.fy < 0.0).then_some((fx / m, fy / m))
    }

    fn calcular(&self, i: usize, sub: u32) -> Novo {
        if self.postura[i] == CAIDO {
            self.calcular_caido(i, sub)
        } else {
            self.calcular_em_pe(i, sub)
        }
    }

    fn calcular_caido(&self, i: usize, sub: u32) -> Novo {
        // O corpo caído não se move: carga, respiração e levantar são calculados uma vez por passo, no
        // primeiro subpasso, com o tempo do passo inteiro; nos outros subpassos o estado fica como está.
        if sub > 0 {
            return Novo {
                x: self.x[i],
                y: self.y[i],
                fx: self.fx[i],
                fy: self.fy[i],
                pressao: self.pressao[i],
                carga_peito: self.carga_peito[i],
                falta_ar: self.falta_ar[i],
                tempo_livre: self.tempo_livre[i],
                postura: CAIDO,
                condicao: self.condicao[i],
                motivo: self.motivo[i],
                ..Default::default()
            };
        }
        let dt = SUBPASSOS as f32 * H;
        // Quem está em pé por cima pisa: cada um apoia cerca de metade do peso. Estimativa.
        let mut carga = 0.0f32;
        self.grade.vizinhos(self.x[i], self.y[i], 2, |j| {
            if j == i || self.postura[j] != EM_PE {
                return;
            }
            let (dx, dy) = self.rel(j, i);
            let alc = self.altura[i] * 0.5 + self.ombro[j] + self.raio[j];
            if dx * dx + dy * dy > alc * alc {
                return;
            }
            let (cx, cy) = (self.x[i] + dx, self.y[i] + dy);
            let em_cima = self
                .circulos(j, cx, cy)
                .iter()
                .any(|c| self.dist_deitado(i, self.x[i], self.y[i], c.0, c.1) < CAIDO_RAIO + self.raio[j]);
            if em_cima {
                carga += 0.5 * self.massa[j] * G;
            }
        });
        let (mut condicao, mut motivo, mut falta_ar) = (self.condicao[i], self.motivo[i], self.falta_ar[i]);
        if self.fisiologia {
            (condicao, motivo, falta_ar) = respirar(condicao, motivo, falta_ar, carga, dt);
        }
        let perna_boa = self.ferida[i][combate::PERNA_ESQ].max(self.ferida[i][combate::PERNA_DIR]) < combate::MEMBRO_INUTIL;
        let mut tempo_livre =
            if carga == 0.0 && condicao == CONSCIENTE && perna_boa { self.tempo_livre[i] + dt } else { 0.0 };
        let mut postura = CAIDO;
        let (mut fx, mut fy) = (self.fx[i], self.fy[i]);
        if tempo_livre >= LEVANTAR_S {
            // Levanta no meio de onde estava deitado, virado para onde quer andar.
            postura = EM_PE;
            tempo_livre = 0.0;
            let (dx, dy) = (self.alvo_vx[i], self.alvo_vy[i]);
            let d = (dx * dx + dy * dy).sqrt();
            if d > 1e-6 {
                (fx, fy) = (dx / d, dy / d);
            }
        }
        // Perna inutilizada, acordado e sem ninguém em cima: rasteja para longe da luta, de cabeça para lá.
        let (mut x, mut y) = (self.x[i], self.y[i]);
        if self.mente && postura == CAIDO && condicao == CONSCIENTE && !perna_boa && carga == 0.0 && self.companhia[i] != u16::MAX {
            let comp = &self.companhias[self.companhia[i] as usize];
            let gira = GIRO_RASTEJO * dt;
            // Gira para o lado mais curto até ficar de costas para a frente da companhia.
            let s = if fx * comp.fy - fy * comp.fx > 0.0 { gira } else { -gira };
            let s = if -(fx * comp.fx + fy * comp.fy) > 0.97 { 0.0 } else { s };
            let (nx, ny) = (fx + fy * s, fy - fx * s);
            let m = (nx * nx + ny * ny).sqrt().max(1e-3);
            (fx, fy) = (nx / m, ny / m);
            if -(fx * comp.fx + fy * comp.fy) > 0.3 {
                let v = V_RASTEJO * (1.0 - 0.7 * self.dor[i]);
                x += fx * v * dt;
                y += fy * v * dt;
            }
        }
        Novo {
            x,
            y,
            fx,
            fy,
            pressao: carga,
            carga_peito: carga,
            falta_ar,
            tempo_livre,
            postura,
            condicao,
            motivo,
            ..Default::default()
        }
    }

    fn calcular_em_pe(&self, i: usize, sub: u32) -> Novo {
        let (xi, yi, vxi, vyi, wi) = (self.x[i], self.y[i], self.vx[i], self.vy[i], self.w[i]);
        let (fxi, fyi) = (self.fx[i], self.fy[i]);
        let ri = self.raio[i];
        let ci = self.circulos(i, xi, yi);
        let alcance_i = self.ombro[i] + ri;
        let (mut gx_t, mut gy_t, mut tq) = (0.0f32, 0.0f32, 0.0f32);
        let (mut pressao, mut parede, mut compressao) = (0.0f32, 0.0f32, 0.0f32);
        // Peito: forças que empurram para trás (vindas da frente), para a frente, e dos dois lados.
        let (mut p_frente, mut p_tras, mut p_dir, mut p_esq) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        // Espaço livre à frente, na direção em que quer andar.
        let (ax_d, ay_d) = (self.alvo_vx[i], self.alvo_vy[i]);
        let vd = (ax_d * ax_d + ay_d * ay_d).sqrt();
        let (ux, uy) = if vd > 1e-6 { (ax_d / vd, ay_d / vd) } else { (fxi, fyi) };
        let mut livre = f32::MAX;

        let mut soma_forca = |gx: f32, gy: f32, rix: f32, riy: f32, fnorm: f32| {
            gx_t += gx;
            gy_t += gy;
            tq += rix * gy - riy * gx;
            pressao += fnorm;
            let frente = gx * fxi + gy * fyi;
            let lado = gx * fyi - gy * fxi;
            if frente < 0.0 {
                p_frente -= frente
            } else {
                p_tras += frente
            }
            if lado < 0.0 {
                p_dir -= lado
            } else {
                p_esq += lado
            }
        };

        // Contato com outros corpos em pé.
        self.grade.vizinhos(xi, yi, 1, |j| {
            if j == i || self.postura[j] != EM_PE {
                return;
            }
            let (dx, dy) = self.rel(i, j);
            let (xj, yj) = (xi - dx, yi - dy);
            let alc = alcance_i + self.ombro[j] + self.raio[j];
            // Espaço livre: vizinho à frente, na mesma faixa.
            let adiante = -(dx * ux + dy * uy);
            let lateral = (dx * uy - dy * ux).abs();
            if adiante > 0.0 && lateral < ESPACO_MIN {
                livre = livre.min(adiante - ESPACO_MIN);
            }
            if dx * dx + dy * dy >= alc * alc {
                return;
            }
            let rj = self.raio[j];
            let soma = ri + rj;
            for a in ci {
                for b in self.circulos(j, xj, yj) {
                    let (ex, ey) = (a.0 - b.0, a.1 - b.1);
                    let e2 = ex * ex + ey * ey;
                    if e2 >= soma * soma {
                        continue;
                    }
                    let e = e2.sqrt();
                    let (nx, ny) = if e > 1e-6 {
                        (ex / e, ey / e)
                    } else if i < j {
                        (1.0, 0.0)
                    } else {
                        (-1.0, 0.0)
                    };
                    let delta = soma - e;
                    let (pcx, pcy) = (a.0 - nx * (ri - delta * 0.5), a.1 - ny * (ri - delta * 0.5));
                    let (rix, riy) = (pcx - xi, pcy - yi);
                    let (rjx, rjy) = (pcx - xj, pcy - yj);
                    let (vrx, vry) = (
                        (vxi - wi * riy) - (self.vx[j] - self.w[j] * rjy),
                        (vyi + wi * rix) - (self.vy[j] + self.w[j] * rjx),
                    );
                    // Dois corpos em série: cada um comprime metade.
                    let vn = vrx * nx + vry * ny;
                    let fnorm = (forca_compressao(delta * 0.5) - AMORTECIMENTO * 0.5 * vn).max(0.0);
                    let (tx, ty) = (-ny, nx);
                    let vt = vrx * tx + vry * ty;
                    let lim = ATRITO_CORPO * fnorm;
                    let ft = -(AMORTECIMENTO * 0.5 * vt).clamp(-lim, lim);
                    soma_forca(nx * fnorm + tx * ft, ny * fnorm + ty * ft, rix, riy, fnorm);
                    compressao = compressao.max(delta * 0.5);
                }
            }
        });

        // Paredes, sem atrito.
        for p in &self.paredes {
            for a in ci {
                let dist = (a.0 - p.px) * p.nx + (a.1 - p.py) * p.ny;
                let delta = ri - dist;
                if delta <= 0.0 {
                    continue;
                }
                let (rix, riy) = (a.0 - p.nx * dist - xi, a.1 - p.ny * dist - yi);
                let vn = (vxi - wi * riy) * p.nx + (vyi + wi * rix) * p.ny;
                let fnorm = (forca_compressao(delta) - AMORTECIMENTO * vn).max(0.0);
                soma_forca(p.nx * fnorm, p.ny * fnorm, rix, riy, fnorm);
                compressao = compressao.max(delta);
                if p.medida {
                    parede += fnorm;
                }
            }
        }
        let (ext_x, ext_y) = (gx_t, gy_t);

        // Pernas. Consciente: leva à velocidade desejada, com força limitada pelo esforço, pelo músculo
        // e pelo atrito; quem só anda não pisa mais rápido que o espaço livre permite.
        // Desmaiado ou morto em pé: os pés só seguram pelo atrito.
        let m = self.massa[i];
        let consciente = self.condicao[i] == CONSCIENTE;
        let ferida_perna = self.ferida[i][combate::PERNA_ESQ].max(self.ferida[i][combate::PERNA_DIR]);
        let perna = self.perna[i] * (1.0 - mente::PERDA_MAX * self.cansaco[i]) * (1.0 - ferida_perna);
        let (alvo, lim) = if consciente {
            let mut alvo = (ax_d, ay_d);
            if !self.empurra[i] && livre < f32::MAX {
                let teto = (livre / INTERVALO_T).max(0.0);
                if vd > teto {
                    alvo = (ux * teto, uy * teto);
                }
            }
            (alvo, self.esforco[i] * perna)
        } else {
            ((0.0, 0.0), ATRITO_CHAO * m * G)
        };
        let (ax, ay) = ((alvo.0 - vxi) * m / TEMPO_PERNA, (alvo.1 - vyi) * m / TEMPO_PERNA);
        let a2 = ax * ax + ay * ay;
        let (px, py) = if a2 > lim * lim {
            let k = lim / a2.sqrt();
            (ax * k, ay * k)
        } else {
            (ax, ay)
        };
        gx_t += px;
        gy_t += py;
        let uso = if consciente && perna > 0.0 { (px * px + py * py).sqrt() / perna } else { 0.0 };
        // Giro: virar para onde quer andar; quem recua continua de frente para o inimigo.
        let (ox, oy) = (self.ordem_vx[i], self.ordem_vy[i]);
        let vo = (ox * ox + oy * oy).sqrt();
        let na_companhia = self.companhia[i] != u16::MAX;
        let (ux, uy, vira) = if self.recuo[i] != 0 && vd > 1e-6 && !na_companhia {
            (-ux, -uy, true) // recua de costas: a frente fica contra quem ele deixa
        } else if self.recuo[i] != 0 && vo > 1e-6 && !na_companhia {
            (ox / vo, oy / vo, true)
        } else if let Some((cfx, cfy)) = self.frente_parado(i, ux, uy, vd) {
            (cfx, cfy, true)
        } else {
            (ux, uy, vd > 1e-6)
        };
        if consciente && vira {
            let seno = fxi * uy - fyi * ux;
            let erro = if fxi * ux + fyi * uy >= 0.0 {
                seno
            } else if seno >= 0.0 {
                1.0
            } else {
                -1.0
            };
            tq += (RIGIDEZ_GIRO * erro - AMORTECIMENTO_GIRO * wi).clamp(-TORQUE_MAX, TORQUE_MAX);
        }

        // Peito e sufocamento.
        let carga_peito = p_frente.min(p_tras) + LATERAL_PEITO * p_dir.min(p_esq);
        let (mut condicao, mut motivo, mut falta_ar) = (self.condicao[i], self.motivo[i], self.falta_ar[i]);
        let mut deseq = self.deseq[i];
        let mut cai: Option<(f32, f32)> = None;
        if self.fisiologia {
            (condicao, motivo, falta_ar) = respirar(condicao, motivo, falta_ar, carga_peito, H);

            // Equilíbrio: o empurrão que sobra depois do que as pernas seguram.
            let fext = (ext_x * ext_x + ext_y * ext_y).sqrt();
            let segura = if consciente { perna } else { 0.0 };
            let sobra = fext - segura;
            let mut excesso = 0.0;
            if sobra > 0.0 {
                let (dx, dy) = (ext_x / fext, ext_y / fext);
                let frente = dx * fxi + dy * fyi;
                let lim = if !consciente {
                    EQ_SEM_PERNA
                } else if frente >= 0.0 {
                    EQ_LADO + (EQ_FRENTE - EQ_LADO) * frente
                } else {
                    EQ_LADO + (EQ_TRAS - EQ_LADO) * -frente
                };
                // Apoio do lado para onde cairia.
                let (sx, sy) = (fyi, -fxi);
                let lado = dx * sx + dy * sy;
                let apoio = p_frente * frente.max(0.0)
                    + p_tras * (-frente).max(0.0)
                    + p_dir * lado.max(0.0)
                    + p_esq * (-lado).max(0.0);
                excesso = if apoio > SUPORTE * m * G { 0.0 } else { sobra / (m * G) - lim };
                if excesso > 0.0 {
                    deseq += excesso * H;
                    if deseq > EQ_TOLERANCIA {
                        cai = Some((dx, dy));
                    }
                }
            }
            if excesso <= 0.0 {
                deseq = (deseq - H * EQ_TOLERANCIA * 5.0).max(0.0);
            }

            // Tropeço em quem está no chão.
            if cai.is_none() {
                let v = (vxi * vxi + vyi * vyi).sqrt();
                if v > TROPECO_VMIN {
                    let mut pisando = false;
                    self.grade_caidos.vizinhos(xi, yi, 1, |k| {
                        if pisando {
                            return;
                        }
                        let (dx, dy) = self.rel(k, i);
                        let alc = self.altura[k] * 0.5 + alcance_i;
                        if dx * dx + dy * dy > alc * alc {
                            return;
                        }
                        let (cx, cy) = (xi + dx, yi + dy);
                        pisando = ci.iter().any(|c| self.dist_deitado(k, cx, cy, c.0, c.1) < CAIDO_RAIO + ri);
                    });
                    if pisando && self.sorte(i, sub) < TROPECO_TAXA * (v / 1.3) * H {
                        cai = Some((vxi / v, vyi / v));
                    }
                }
            }
        }

        if let Some((dx, dy)) = cai {
            // Cai na direção do empurrão: os pés ficam, o corpo deita à frente deles.
            let meio = self.altura[i] * 0.5;
            return Novo {
                x: xi + dx * meio,
                y: yi + dy * meio,
                fx: dx,
                fy: dy,
                pressao,
                carga_peito,
                falta_ar,
                postura: CAIDO,
                condicao,
                motivo,
                ..Default::default()
            };
        }

        // Integração (Euler semi-implícito).
        let nvx = vxi + gx_t / m * H;
        let nvy = vyi + gy_t / m * H;
        let nw = wi + tq / self.inercia[i] * H;
        let (gx, gy) = (fxi - fyi * nw * H, fyi + fxi * nw * H);
        let n = (gx * gx + gy * gy).sqrt();
        Novo {
            x: xi + nvx * H,
            y: yi + nvy * H,
            vx: nvx,
            vy: nvy,
            fx: gx / n,
            fy: gy / n,
            w: nw,
            pressao,
            parede,
            compressao,
            carga_peito,
            falta_ar,
            deseq,
            uso,
            tempo_livre: 0.0,
            postura: EM_PE,
            condicao,
            motivo,
        }
    }

    /// Impressão digital do estado: muda se qualquer bit de posição, velocidade, giro ou estado mudar.
    pub fn digital(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut mistura = |b: u8| {
            h ^= b as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        };
        for v in [&self.x, &self.y, &self.vx, &self.vy, &self.fx, &self.fy, &self.w, &self.falta_ar, &self.medo, &self.desgaste, &self.cansaco, &self.sangue_perdido] {
            for f in v.iter() {
                for b in f.to_bits().to_le_bytes() {
                    mistura(b);
                }
            }
        }
        for v in [&self.postura, &self.condicao, &self.fuga, &self.acao, &self.recuo] {
            for &b in v.iter() {
                mistura(b);
            }
        }
        h
    }

    fn vmax(&self) -> f32 {
        (0..self.homens())
            .map(|i| (self.vx[i] * self.vx[i] + self.vy[i] * self.vy[i]).sqrt())
            .fold(0.0, f32::max)
    }

    /// Quantos têm alguma ferida.
    pub fn feridos(&self) -> usize {
        self.ferida.iter().filter(|f| f.iter().any(|&g| g > 0.0)).count()
    }

    /// Quantos estão recuando (pulso de luta).
    pub fn recuando(&self) -> usize {
        self.recuo.iter().filter(|&&r| r != 0).count()
    }

    /// Quantos estão fugindo.
    pub fn fugindo(&self) -> usize {
        self.fuga.iter().filter(|&&f| f != 0).count()
    }

    /// Quantos estão caídos, desmaiados e mortos.
    pub fn contagem(&self) -> (usize, usize, usize) {
        let caidos = self.postura.iter().filter(|&&p| p == CAIDO).count();
        let desmaiados = self.condicao.iter().filter(|&&c| c == DESMAIADO).count();
        let mortos = self.condicao.iter().filter(|&&c| c == MORTO).count();
        (caidos, desmaiados, mortos)
    }
}

/// Atualiza a falta de ar pela carga no peito e muda a condição (desmaio, volta, morte).
fn respirar(condicao: u8, motivo: u8, falta_ar: f32, carga: f32, dt: f32) -> (u8, u8, f32) {
    if condicao == MORTO {
        return (condicao, motivo, falta_ar);
    }
    let taxa = taxa_sufocamento(carga);
    let f = if taxa > 0.0 { falta_ar + taxa * dt } else { (falta_ar - RECUPERA * dt).max(0.0) };
    if f >= 1.0 {
        (MORTO, MOTIVO_SUFOCADO, f)
    } else if f >= DESMAIO || (condicao == DESMAIADO && f >= ACORDA) {
        (DESMAIADO, motivo, f)
    } else {
        (CONSCIENTE, motivo, f)
    }
}

/// Roda `passos` passos com `nucleos` núcleos e devolve a impressão digital.
#[cfg(feature = "paralelo")]
pub fn rodar(homens: usize, passos: u64, nucleos: usize, semente: u64) -> u64 {
    let pool = rayon::ThreadPoolBuilder::new().num_threads(nucleos).build().expect("núcleos");
    pool.install(|| {
        let mut b = Batalha::nova(homens, semente);
        for _ in 0..passos {
            b.passo();
        }
        b.digital()
    })
}

/// Como `rodar`, mas devolve também o tempo de cada passo em ms e a contagem final.
#[cfg(feature = "paralelo")]
pub fn medir(homens: usize, passos: u64, nucleos: usize, semente: u64) -> (Vec<f64>, u64, (usize, usize, usize)) {
    let pool = rayon::ThreadPoolBuilder::new().num_threads(nucleos).build().expect("núcleos");
    pool.install(|| {
        let mut b = Batalha::nova(homens, semente);
        let mut ms = Vec::with_capacity(passos as usize);
        for _ in 0..passos {
            let t = std::time::Instant::now();
            b.passo();
            ms.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        (ms, b.digital(), b.contagem())
    })
}

/// Resultado do teste da coluna contra a parede.
pub struct Coluna {
    pub fileiras: usize,
    /// Força na parede por fila, média do último segundo, N.
    pub forca_frente: f32,
    /// Soma das forças de perna de uma fila: o que chegaria à frente sem perda, N.
    pub soma_pernas: f32,
    /// Tempo até a força na parede passar de 90% da final, s.
    pub t90: f32,
    /// Maior velocidade e maior compressão de um corpo no fim, m/s e m.
    pub vmax: f32,
    pub compressao_max: f32,
    /// Caídos, desmaiados e mortos no fim.
    pub contagem: (usize, usize, usize),
    /// Segundo em que o primeiro desmaiou (NaN se ninguém).
    pub primeiro_desmaio: f32,
}

pub fn medir_coluna(fileiras: usize, largura: usize, semente: u64, esforco: f32, segundos: f32, fisiologia: bool) -> Coluna {
    let mut b = Batalha::coluna(fileiras, largura, semente, esforco);
    b.fisiologia = fisiologia;
    let soma_pernas: f32 = (0..b.homens()).map(|i| b.esforco[i] * b.perna[i]).sum::<f32>() / largura as f32;
    let passos = (segundos * HZ as f32) as usize;
    let mut serie = Vec::with_capacity(passos);
    let mut primeiro_desmaio = f32::NAN;
    for p in 0..passos {
        b.passo();
        serie.push(b.contra_parede.iter().sum::<f32>() / largura as f32);
        if primeiro_desmaio.is_nan() && b.condicao.iter().any(|&c| c != CONSCIENTE) {
            primeiro_desmaio = (p + 1) as f32 / HZ as f32;
        }
    }
    let ultimo = HZ as usize;
    let forca_frente = serie[passos - ultimo..].iter().sum::<f32>() / ultimo as f32;
    let t90 = serie.iter().position(|&f| f >= 0.9 * forca_frente).unwrap_or(passos) as f32 / HZ as f32;
    Coluna {
        fileiras,
        forca_frente,
        soma_pernas,
        t90,
        vmax: b.vmax(),
        compressao_max: b.compressao.iter().copied().fold(0.0, f32::max),
        contagem: b.contagem(),
        primeiro_desmaio,
    }
}

/// Densidade real e velocidade média em y no corredor periódico, dos 10 aos 20 s.
pub fn medir_corredor(densidade: f32, semente: u64) -> (f32, f32) {
    let mut b = Batalha::corredor(densidade, semente);
    let dens_real = b.homens() as f32 / (4.0 * 20.0);
    let mut soma = 0.0f64;
    let mut n = 0u64;
    for p in 0..(20 * HZ) {
        b.passo();
        if p >= 10 * HZ {
            soma += b.vy.iter().map(|&v| v as f64).sum::<f64>();
            n += b.homens() as u64;
        }
    }
    (dens_real, (soma / n as f64) as f32)
}

/// Velocidade × densidade de Weidmann (1993), m/s. Só para comparar; não entra na simulação.
pub fn weidmann(densidade: f32) -> f32 {
    let d = densidade as f64;
    if d >= 5.4 {
        return 0.0;
    }
    (1.34 * (1.0 - (-1.913 * (1.0 / d - 1.0 / 5.4)).exp())) as f32
}

#[cfg(all(test, feature = "paralelo"))]
mod testes {
    #[test]
    fn companhias_com_capitao_na_frente_e_segundo_atras() {
        let b = Batalha::frente(100, 30, 100, 30, 7);
        assert_eq!(b.companhias.len(), 20);
        for c in &b.companhias {
            let (k, s) = (c.capitao as usize, c.segundo as usize);
            assert_eq!((b.fila[k], b.fila[s]), (0, 29));
            // Capitão à direita de quem olha para a frente: direita = (fy, -fx).
            let direita = (b.x[k] - b.x[s]) * b.fy[k] - (b.y[k] - b.y[s]) * b.fx[k];
            assert!(direita > 0.0, "capitão à esquerda do segundo");
        }
        let sem_companhia = (0..b.homens()).filter(|&i| b.companhia[i] == u16::MAX).count();
        assert_eq!(sem_companhia, 2, "só os dois generais ficam fora das companhias");
        for lado in 0..2 {
            let g = b.general[lado] as usize;
            assert_eq!((b.posto[g], b.lado[g] as usize), (comando::GENERAL, lado));
        }
    }

    #[test]
    fn segundo_assume_e_sem_comando_segue_a_ordem() {
        let mut b = Batalha::frente(20, 5, 20, 5, 3);
        let c = &b.companhias[0];
        let (k, s, ordem) = (c.capitao as usize, c.segundo as usize, *c.ordem());
        assert_eq!(b.comandante(0), Some(k));
        b.condicao[k] = MORTO;
        assert_eq!(b.comandante(0), Some(s));
        b.fuga[s] = 1;
        assert_eq!(b.comandante(0), None);
        assert_eq!(*b.companhias[0].ordem(), ordem);
        assert_eq!(b.sem_comando(), 1);
    }

    fn parar_todos(b: &mut Batalha) {
        for c in 0..b.companhias.len() {
            let mut o = *b.companhias[c].ordem();
            (o.v, o.empurra) = (0.0, false);
            b.ordenar_ja(c, o);
        }
    }

    fn rodar_s(b: &mut Batalha, s: f32) {
        for _ in 0..(s * HZ as f32) as usize {
            b.passo();
        }
    }

    fn da_companhia(b: &Batalha, c: usize) -> Vec<usize> {
        (0..b.homens()).filter(|&i| b.companhia[i] as usize == c).collect()
    }

    #[test]
    fn ordem_parar_segura_o_lugar() {
        let mut b = Batalha::frente(10, 5, 10, 5, 2);
        parar_todos(&mut b);
        let antes: Vec<(f32, f32)> = (0..b.homens()).map(|i| (b.x[i], b.y[i])).collect();
        rodar_s(&mut b, 10.0);
        let max = (0..b.homens()).map(|i| ((b.x[i] - antes[i].0).powi(2) + (b.y[i] - antes[i].1).powi(2)).sqrt()).fold(0.0f32, f32::max);
        // Parado não é estátua: cada um se ajeita em volta do lugar.
        assert!(max < 1.0, "andou {max:.2} m parado");
    }

    #[test]
    fn ordem_recuar_anda_de_costas() {
        let mut b = Batalha::frente(10, 5, 10, 5, 2);
        parar_todos(&mut b);
        let mut o = *b.companhias[0].ordem();
        o.v = -0.5;
        b.ordenar_ja(0, o);
        let homens = da_companhia(&b, 0);
        let y0: f32 = homens.iter().map(|&i| b.y[i]).sum::<f32>() / homens.len() as f32;
        rodar_s(&mut b, 10.0);
        let y1: f32 = homens.iter().map(|&i| b.y[i]).sum::<f32>() / homens.len() as f32;
        let frente: f32 = homens.iter().map(|&i| b.fy[i]).sum::<f32>() / homens.len() as f32;
        assert!(y0 - y1 > 3.5, "recuou só {:.2} m", y0 - y1);
        assert!(frente > 0.9, "virou as costas (frente média {frente:.2})");
    }

    #[test]
    fn ordem_girar_a_ala() {
        let mut b = Batalha::frente(10, 5, 10, 5, 2);
        parar_todos(&mut b);
        let mut o = *b.companhias[0].ordem();
        o.giro = std::f32::consts::FRAC_PI_2;
        b.ordenar_ja(0, o);
        rodar_s(&mut b, 25.0);
        let comp = &b.companhias[0];
        assert!(comp.fx < -0.99, "a companhia não girou para a esquerda: frente ({:.2}, {:.2})", comp.fx, comp.fy);
        let homens = da_companhia(&b, 0);
        let o = *comp.ordem();
        let frente = homens.iter().map(|&i| b.fx[i] * comp.fx + b.fy[i] * comp.fy).sum::<f32>() / homens.len() as f32;
        let erro = homens
            .iter()
            .map(|&i| {
                let (lx, ly) = comp.lugar(b.lugar[i], &o);
                ((lx - b.x[i]).powi(2) + (ly - b.y[i]).powi(2)).sqrt()
            })
            .sum::<f32>()
            / homens.len() as f32;
        assert!(frente > 0.9, "os homens não viraram junto ({frente:.2})");
        assert!(erro < 0.6, "longe do lugar: {erro:.2} m em média");
    }

    #[test]
    fn ordem_alargar_a_frente() {
        let mut b = Batalha::frente(10, 6, 10, 6, 2);
        parar_todos(&mut b);
        let mut o = *b.companhias[0].ordem();
        o.filas = 20;
        b.ordenar_ja(0, o);
        let homens = da_companhia(&b, 0);
        let largura = |b: &Batalha| {
            let (mn, mx) = homens.iter().fold((f32::MAX, f32::MIN), |(a, z), &i| (a.min(b.x[i]), z.max(b.x[i])));
            mx - mn
        };
        let antes = largura(&b);
        rodar_s(&mut b, 25.0);
        let depois = largura(&b);
        assert!(depois > 1.7 * antes, "frente de {antes:.1} m foi só para {depois:.1} m");
    }

    fn sabem(b: &Batalha, c: usize, v: u16) -> f32 {
        let h = da_companhia(b, c);
        h.iter().filter(|&&i| b.ordem_versao[i] >= v).count() as f32 / h.len() as f32
    }

    #[test]
    fn corneta_e_voz_no_silencio() {
        let mut b = Batalha::frente(20, 5, 20, 5, 4);
        let mut o = *b.companhias[0].ultima();
        o.v = 0.0;
        assert_eq!(b.ordenar(0, o), Ok("corneta"));
        let v = b.companhias[0].ordens.len() as u16;
        rodar_s(&mut b, 3.0);
        let cap = b.companhias[0].capitao as usize;
        assert_eq!(b.ordem_versao[cap], v, "o capitão não ouviu a corneta");
        assert!(sabem(&b, 0, v) > 0.9, "só {:.0}% sabem em 3 s", 100.0 * sabem(&b, 0, v));
        assert!(sabem(&b, 1, v) == 0.0, "a ordem vazou para outra companhia");
    }

    /// Alargar e logo avançar: a corneta leva só o avançar; a forma espera o mensageiro.
    #[test]
    fn corneta_nao_entrega_a_forma_do_mensageiro() {
        let mut b = Batalha::frente(20, 5, 20, 5, 4);
        parar_todos(&mut b);
        let mut o = b.companhias[0].mandada;
        o.filas += 4;
        assert_eq!(b.ordenar(0, o), Ok("mensageiro"));
        let mut o = b.companhias[0].mandada;
        o.v = 0.3;
        assert_eq!(b.ordenar(0, o), Ok("corneta"));
        rodar_s(&mut b, 2.0);
        assert_eq!(b.mensageiros[0].estado, sinal::Viagem::ACaminho);
        assert_eq!((b.companhias[0].ordem().v, b.companhias[0].ordem().filas), (0.3, 10));
        rodar_s(&mut b, 18.0);
        assert_eq!((b.companhias[0].ordem().v, b.companhias[0].ordem().filas), (0.3, 14));
    }

    /// Girar e logo avançar: gira e avança. Girar e logo parar: não gira.
    #[test]
    fn girar_e_depois_andar_ou_parar() {
        for (v, interrompe) in [(0.3, false), (0.0, true)] {
            let mut b = Batalha::frente(20, 5, 20, 5, 4);
            parar_todos(&mut b);
            let mut o = b.companhias[0].mandada;
            o.giro = std::f32::consts::FRAC_PI_4;
            b.ordenar(0, o).expect("general");
            let mut o = b.companhias[0].mandada;
            (o.v, o.interrompe) = (v, interrompe);
            assert_eq!(b.ordenar(0, o), Ok("corneta"));
            rodar_s(&mut b, 25.0);
            let comp = &b.companhias[0];
            assert_eq!(comp.ordem().v, v);
            assert_eq!(comp.fy < 0.95, !interrompe, "v {v}: frente {:.2}, {:.2}", comp.fx, comp.fy);
        }
    }

    /// Com o giro já em andamento, avançar não o apaga e parar o interrompe.
    #[test]
    fn corneta_no_meio_do_giro() {
        for interrompe in [false, true] {
            let mut b = Batalha::frente(20, 5, 20, 5, 4);
            parar_todos(&mut b);
            let mut o = b.companhias[0].mandada;
            o.giro = std::f32::consts::FRAC_PI_2;
            b.ordenar_ja(0, o);
            rodar_s(&mut b, 2.0);
            let mut o = b.companhias[0].mandada;
            (o.v, o.interrompe) = (if interrompe { 0.0 } else { 0.2 }, interrompe);
            b.ordenar(0, o).expect("general");
            rodar_s(&mut b, 2.0);
            assert_eq!(b.companhias[0].giro_resta == 0.0, interrompe);
        }
    }

    /// Todo aviso é entregue uma vez, mesmo depois de encher a memória de avisos.
    #[test]
    fn avisos_nao_se_perdem() {
        let mut b = Batalha::frente(20, 5, 20, 5, 4);
        let (mut vistos, mut lidos) = (0, 0);
        for k in 0..100 {
            let mut o = b.companhias[0].mandada;
            o.v = if k % 2 == 0 { 0.0 } else { 0.3 };
            b.ordenar(0, o).expect("general");
            assert_eq!(b.avisos_desde(vistos).len(), 1, "aviso {k}");
            lidos += b.avisos_desde(vistos).len();
            vistos = b.avisos_total;
        }
        assert_eq!((lidos, b.avisos.len()), (100, sinal::AVISOS_GUARDADOS));
    }

    /// Capitão e segundo mortos: o corneteiro ouve o general e repete o toque para a companhia.
    #[test]
    fn corneteiro_repete_o_toque() {
        let mut b = Batalha::frente(20, 12, 20, 12, 4);
        parar_todos(&mut b);
        for k in [b.companhias[0].capitao, b.companhias[0].segundo, b.companhias[0].estandarte] {
            b.condicao[k as usize] = MORTO;
        }
        b.companhias[0].estandarte = comando::NENHUM;
        let mut o = b.companhias[0].mandada;
        o.v = 0.3;
        b.ordenar(0, o).expect("general");
        let v = b.companhias[0].ordens.len() as u16;
        rodar_s(&mut b, 2.0);
        assert!(sabem(&b, 0, v) > 0.8, "só {:.0}% sabem", 100.0 * sabem(&b, 0, v));
        assert!(sabem(&b, 1, v) == 0.0, "vazou para a vizinha");
    }

    /// O estandarte ensina com os olhos, e passa de mão quando quem o leva morre.
    #[test]
    fn estandarte_ensina_e_passa_de_mao() {
        let mut b = Batalha::frente(20, 12, 20, 12, 4);
        parar_todos(&mut b);
        let antigo = b.companhias[0].estandarte as usize;
        for k in [b.companhias[0].capitao, b.companhias[0].segundo, b.companhias[0].corneteiro, antigo as u32] {
            b.condicao[k as usize] = MORTO;
        }
        rodar_s(&mut b, 0.1);
        let novo = b.companhias[0].estandarte as usize;
        assert!(novo != antigo && b.apto(novo) && b.companhia[novo] == 0);
        let mut o = *b.companhias[0].ultima();
        o.persegue = false;
        let v = b.nova_ordem(0, o);
        b.ordem_versao[novo] = v;
        rodar_s(&mut b, 4.0);
        assert!(sabem(&b, 0, v) > 0.8, "só {:.0}% sabem", 100.0 * sabem(&b, 0, v));
    }

    /// A ponta da linha alarga só para fora: a frente não sai do lugar, os de trás ocupam os lugares
    /// novos ao lado, e a vizinha não é invadida.
    #[test]
    fn ponta_alarga_para_fora() {
        let mut b = Batalha::frente(30, 24, 20, 5, 4);
        parar_todos(&mut b);
        let c = (0..3).find(|&c| b.ponta(c) == 1).expect("ponta direita");
        let antes: Vec<(f32, f32)> = (0..b.homens()).map(|i| (b.x[i], b.y[i])).collect();
        let o = b.ordem_de_largura(c, 20);
        b.ordenar_ja(c, o);
        rodar_s(&mut b, 45.0);
        // Formada, a parte de fora vira companhia do segundo.
        assert_eq!(b.companhias.len(), 6, "não dividiu");
        let (mut erro, mut n, mut mexeu, mut fora) = (0.0f32, 0, 0.0f32, 0);
        for i in 0..b.homens() {
            let k = b.companhia[i] as usize;
            if k != c && k != 5 {
                continue;
            }
            let comp = &b.companhias[k];
            let (lx, ly) = comp.lugar(b.lugar[i], comp.ordem());
            erro += ((lx - b.x[i]).powi(2) + (ly - b.y[i]).powi(2)).sqrt();
            n += 1;
            fora += (k == 5) as usize;
            if b.fila[i] == 0 {
                mexeu = mexeu.max((b.x[i] - antes[i].0).abs());
            }
        }
        assert_eq!((n, fora), (240, 120));
        assert!(b.comandante(c).is_some() && b.comandante(5).is_some() && b.companhias[5].segundo != comando::NENHUM);
        assert!(b.companhias[5].ox > b.companhias[c].ox + 8.0);
        assert!(erro / (n as f32) < 0.6, "longe do lugar: {:.2} m em média", erro / n as f32);
        assert!(mexeu < 0.6, "a frente andou {mexeu:.2} m para o lado");
        assert_eq!(b.contagem().0, 0, "alguém caiu na manobra");
    }

    /// O general automático abre a ponta e passa da linha inimiga; sem ele nada muda.
    #[test]
    fn general_automatico_abre_a_ponta() {
        let mut b = Batalha::frente_a(40, 24, 40, 24, 4, 100.0);
        b.comandar_sozinho(1);
        rodar_s(&mut b, 30.0);
        assert!((0..b.companhias.len()).any(|c| b.companhias[c].lado == 1 && b.companhias[c].ordens.len() > 1));
        assert!((0..b.companhias.len()).all(|c| b.companhias[c].lado == 1 || b.companhias[c].ordens.len() == 1));
        assert_eq!(b.avisos_total, 0, "o jogador ouviu as ordens do inimigo");
    }

    #[test]
    fn mensageiro_leva_ordem_de_forma() {
        let mut b = Batalha::frente(20, 5, 20, 5, 4);
        parar_todos(&mut b);
        let mut o = *b.companhias[0].ultima();
        o.giro = std::f32::consts::FRAC_PI_4;
        assert_eq!(b.ordenar(0, o), Ok("mensageiro"));
        let v = b.companhias[0].ordens.len() as u16;
        rodar_s(&mut b, 3.0);
        assert!(sabem(&b, 0, v) == 0.0, "a ordem chegou antes do mensageiro");
        rodar_s(&mut b, 17.0);
        assert_eq!(b.mensageiros[0].estado, sinal::Viagem::Chegou);
        assert!(sabem(&b, 0, v) > 0.8, "só {:.0}% sabem em 20 s", 100.0 * sabem(&b, 0, v));
        let comp = &b.companhias[0];
        assert!(comp.fy < 0.95, "a companhia não começou a girar (frente {:.2}, {:.2})", comp.fx, comp.fy);
    }

    #[test]
    fn barulho_da_luta_cala_a_voz() {
        let mut b = Batalha::frente(100, 10, 100, 10, 4);
        rodar_s(&mut b, 15.0);
        let frente = (0..b.homens()).find(|&i| b.lado[i] == 0 && b.fila[i] == 0 && b.apto(i)).expect("alguém na frente");
        let r_frente = b.campo.ruido_em(b.x[frente], b.y[frente]);
        let g = b.general[0] as usize;
        let r_general = b.campo.ruido_em(b.x[g], b.y[g]);
        assert!(r_frente > 1e9, "barulho na frente {r_frente:.2e} (menos de 90 dB)");
        assert!(r_general < r_frente / 30.0, "o general ouve {r_general:.2e}, a frente {r_frente:.2e}");
        assert!(sinal::a_distancia(sinal::VOZ_1M, 25.0) < sinal::LIMIAR_FALA * r_frente, "na frente a voz a 5 m ainda se entende");
    }

    #[test]
    fn com_medo_nao_aceita_avancar() {
        let mut b = Batalha::frente(20, 5, 20, 5, 4);
        parar_todos(&mut b);
        for i in 0..b.homens() {
            b.fichas[i].tracos.disciplina = 0.9;
            if b.companhia[i] == 0 {
                b.medo[i] = 0.8;
            }
        }
        for c in [0, 1] {
            let mut o = *b.companhias[c].ultima();
            o.v = 0.8;
            b.ordenar(c, o).expect("general");
        }
        let v = b.companhias[0].ordens.len() as u16;
        rodar_s(&mut b, 4.0);
        assert!(sabem(&b, 0, v) < 0.3, "{:.0}% com medo aceitaram avançar", 100.0 * sabem(&b, 0, v));
        assert!(sabem(&b, 1, v) > 0.8, "só {:.0}% calmos aceitaram", 100.0 * sabem(&b, 1, v));
    }

    #[test]
    fn general_fica_atras_e_firme() {
        let mut b = Batalha::frente(40, 10, 40, 10, 5);
        for _ in 0..30 * HZ {
            b.passo();
        }
        for lado in 0..2 {
            let g = b.general[lado] as usize;
            assert!(b.apto(g), "general do lado {lado} não está firme aos 30 s");
        }
    }

    use super::*;

    #[test]
    fn mesmo_resultado_com_1_2_e_8_nucleos() {
        // 450 passos = 15 s: as linhas se encontram por volta de 8 s e se empurram.
        let um = rodar(2000, 450, 1, 1415);
        assert_eq!(um, rodar(2000, 450, 2, 1415));
        assert_eq!(um, rodar(2000, 450, 8, 1415));
    }

    #[test]
    fn semente_muda_o_resultado() {
        assert_ne!(rodar(500, 300, 1, 1), rodar(500, 300, 1, 2));
    }

    #[test]
    fn forca_da_coluna_chega_a_frente() {
        for fileiras in [1, 10, 50] {
            let c = medir_coluna(fileiras, 6, 1415, 1.0, 15.0, false);
            let razao = c.forca_frente / c.soma_pernas;
            assert!((0.9..=1.1).contains(&razao), "{fileiras} fileiras: razão {razao}");
            assert!(c.vmax < 3.0, "{fileiras} fileiras: instável, vmax {}", c.vmax);
        }
    }

    #[test]
    fn frente_da_coluna_funda_cede() {
        let rasa = medir_coluna(1, 6, 1415, 1.0, 15.0, true);
        assert_eq!(rasa.contagem, (0, 0, 0), "1 fileira não deveria sufocar");
        let funda = medir_coluna(50, 6, 1415, 1.0, 15.0, true);
        let (_, desmaiados, mortos) = funda.contagem;
        assert!(desmaiados + mortos >= 6, "50 fileiras: a frente deveria ceder");
    }

    #[test]
    fn mente_evita_o_domino() {
        let sem = medir_cena(4000, 20, 20, false)[0].1;
        let com = medir_cena(4000, 20, 20, true)[0].1;
        assert!(com * 4 < sem, "caídos com mente {com}, sem mente {sem}");
    }

    #[test]
    fn disciplina_segura_o_contagio() {
        let baixa = medir_contagio(0.1, 1415);
        let alta = medir_contagio(0.9, 1415);
        assert!(baixa > 3 * alta, "fugiram {baixa} com disciplina baixa e {alta} com alta");
    }

    #[test]
    fn duelo_fere() {
        let com_ferida = (1..=20).filter(|&s| !medir_duelo(s, 60).0.is_nan()).count();
        assert!(com_ferida >= 15, "só {com_ferida} de 20 duelos tiveram ferida em 60 s");
    }

    #[test]
    fn so_a_frente_luta_e_fogo_amigo_e_raro() {
        let mut b = Batalha::nova(4000, 1415);
        for _ in 0..(40 * HZ) {
            b.passo();
        }
        let (mut frente, mut n_frente, mut fundo, mut n_fundo) = (0u64, 0u64, 0u64, 0u64);
        for i in 0..b.homens() {
            if b.fila[i] == 0 {
                frente += b.estocadas[i] as u64;
                n_frente += 1;
            } else if b.fila[i] >= 7 {
                fundo += b.estocadas[i] as u64;
                n_fundo += 1;
            }
        }
        let (taxa_frente, taxa_fundo) = (frente as f32 / n_frente as f32, fundo as f32 / n_fundo.max(1) as f32);
        assert!(taxa_frente > 3.0 * taxa_fundo, "frente {taxa_frente} por homem, fundo {taxa_fundo}");
        let acertos: u64 = b.acertos.iter().map(|&a| a as u64).sum();
        assert!(acertos > 0 && b.fogo_amigo * 10 < acertos, "fogo amigo {} de {acertos}", b.fogo_amigo);
    }

    #[test]
    fn cansaco_segue_rohmert() {
        let serie = medir_cansaco(15);
        let pico = serie.iter().copied().fold(0.0, f32::max);
        let metade = serie.iter().position(|&f| f < 0.5 * pico).expect("força deveria cair") + 1;
        assert!((3..=8).contains(&metade), "força caiu à metade em {metade} s");
    }
}

/// Contágio: num bloco parado de 30 × 20, os 24 homens do canto de trás à esquerda começam em pânico.
/// Devolve quantos chegaram a fugir em 20 s.
pub fn medir_contagio(disciplina: f32, semente: u64) -> usize {
    let (largura, fundo) = (30, 20);
    let mut b = Batalha::bloco(largura, fundo, semente, disciplina);
    for fila in fundo - 4..fundo {
        for col in 0..6 {
            let i = fila * largura + col;
            b.medo[i] = 1.0;
            b.fuga[i] = 1;
        }
    }
    let mut fugiu = vec![false; b.homens()];
    for _ in 0..(20 * HZ) {
        b.passo();
        for (i, f) in b.fuga.iter().enumerate() {
            fugiu[i] |= *f != 0;
        }
    }
    fugiu.iter().filter(|&&f| f).count()
}

/// Um homem empurrando uma parede com toda a força, sem mente: força na parede a cada segundo, N.
pub fn medir_cansaco(segundos: usize) -> Vec<f32> {
    let mut b = Batalha::coluna(1, 1, 1415, 1.0);
    let mut serie = Vec::with_capacity(segundos);
    for _ in 0..segundos {
        for _ in 0..HZ {
            b.passo();
        }
        serie.push(b.contra_parede[0]);
    }
    serie
}

/// Cena padrão: a cada `cada` segundos, (tempo, caídos, desmaiados, mortos, fugindo, medo médio, cansaço médio).
pub fn medir_cena(homens: usize, segundos: usize, cada: usize, mente: bool) -> Vec<(usize, usize, usize, usize, usize, f32, f32)> {
    let mut b = Batalha::nova(homens, 1415);
    b.mandar_empurrar();
    b.mente = mente;
    let mut linhas = Vec::new();
    for s in 1..=segundos {
        for _ in 0..HZ {
            b.passo();
        }
        if s % cada == 0 {
            let (c, d, m) = b.contagem();
            let n = b.homens() as f32;
            linhas.push((s, c, d, m, b.fugindo(), b.medo.iter().sum::<f32>() / n, b.cansaco.iter().sum::<f32>() / n));
        }
    }
    linhas
}

impl Batalha {
    /// Dois homens frente a frente a 1,8 m, parados, prontos para lutar.
    pub fn duelo(semente: u64) -> Self {
        let mut b = Batalha::vazia(semente);
        b.por(Homem::gerar(0, semente), 0.0, -0.9, (0.0, 1.0), 0, (0.0, 0.0), 0.5, false);
        b.por(Homem::gerar(1, semente), 0.0, 0.9, (0.0, -1.0), 1, (0.0, 0.0), 0.5, false);
        b
    }

    /// Por lado: (em pé e conscientes, feridos, mortos, fugindo).
    pub fn por_lado(&self) -> [(usize, usize, usize, usize); 2] {
        let mut r = [(0, 0, 0, 0); 2];
        for i in 0..self.homens() {
            let l = &mut r[self.lado[i] as usize & 1];
            if self.postura[i] == EM_PE && self.condicao[i] == CONSCIENTE {
                l.0 += 1;
            }
            if self.ferida[i].iter().any(|&g| g > 0.0) {
                l.1 += 1;
            }
            if self.condicao[i] == MORTO {
                l.2 += 1;
            }
            if self.fuga[i] != 0 {
                l.3 += 1;
            }
        }
        r
    }
}

/// Duelo: segundos até a primeira ferida (NaN se nenhuma), mortos de cada lado e quem ficou em pé, em `segundos`.
pub fn medir_duelo(semente: u64, segundos: usize) -> (f32, [usize; 2], [bool; 2]) {
    let mut b = Batalha::duelo(semente);
    let mut primeira = f32::NAN;
    for p in 0..segundos * HZ as usize {
        b.passo();
        if primeira.is_nan() && b.feridos() > 0 {
            primeira = (p + 1) as f32 / HZ as f32;
        }
    }
    let l = b.por_lado();
    (primeira, [l[0].2, l[1].2], [l[0].0 > 0, l[1].0 > 0])
}

/// Resultado de uma batalha da bateria (1f).
pub struct Resultado {
    /// Lado que ficou firme quando o outro quebrou (None: ninguém quebrou no tempo).
    pub vencedor: Option<u8>,
    /// Segundo em que o primeiro lado quebrou.
    pub t_quebra: f32,
    pub homens: [usize; 2],
    pub mortos: [usize; 2],
    /// Mortos que já tinham fugido (morreram na fuga ou depois dela).
    pub mortos_na_fuga: [usize; 2],
    /// Mortos por motivo: sufocado, sangramento, golpe.
    pub motivos: [[usize; 3]; 2],
    /// Firmes (em pé, conscientes, sem fugir) no fim.
    pub firmes: [usize; 2],
    /// Do lado que quebrou: espalhamento em x (desvio) dos 50 primeiros a fugir, e largura da frente dele.
    pub espalhamento_inicio: f32,
    pub largura_frente: f32,
    /// Fração do lado que quebrou fugindo 10 s antes, na hora e 10 s depois da quebra.
    pub fuga_antes_na_depois: [f32; 3],
    pub segundos: f32,
}

/// Um lado quebra quando os firmes caem abaixo de 40% do que eram. Estimativa do que é "quebrar".
pub const QUEBRA: f32 = 0.4;

/// Roda até um lado quebrar e mais 30 s (a fuga e a perseguição), ou até `max_s`.
pub const DEPOIS_DA_QUEBRA: f32 = 120.0;

pub fn medir_batalha(mut b: Batalha, max_s: f32) -> Resultado {
    let homens = {
        let mut h = [0usize; 2];
        for &l in &b.lado {
            h[l as usize & 1] += 1;
        }
        h
    };
    let largura = |b: &Batalha, lado: u8| {
        let (mut x0, mut x1) = (f32::MAX, f32::MIN);
        for i in 0..b.homens() {
            if b.lado[i] == lado {
                x0 = x0.min(b.x[i]);
                x1 = x1.max(b.x[i]);
            }
        }
        x1 - x0
    };
    let larguras = [largura(&b, 0), largura(&b, 1)];
    let firmes = |b: &Batalha| {
        let mut f = [0usize; 2];
        for i in 0..b.homens() {
            if b.postura[i] == EM_PE && b.condicao[i] == CONSCIENTE && b.fuga[i] == 0 {
                f[b.lado[i] as usize & 1] += 1;
            }
        }
        f
    };
    let mut ordem_fuga: [Vec<f32>; 2] = [Vec::new(), Vec::new()];
    let mut ja_fugiu = vec![false; b.homens()];
    let mut serie_fuga: Vec<[f32; 2]> = Vec::new();
    let (mut quebrou, mut t_quebra, mut fim) = (None, f32::NAN, max_s);
    let passos = (max_s * HZ as f32) as usize;
    let mut t = 0.0;
    for p in 0..passos {
        b.passo();
        t = (p + 1) as f32 / HZ as f32;
        for i in 0..b.homens() {
            if b.fuga[i] != 0 && !ja_fugiu[i] {
                ja_fugiu[i] = true;
                let l = b.lado[i] as usize & 1;
                if ordem_fuga[l].len() < 50 {
                    ordem_fuga[l].push(b.x[i]);
                }
            }
        }
        if (p + 1) % HZ as usize == 0 {
            let mut fr = [0f32; 2];
            for i in 0..b.homens() {
                if b.fuga[i] != 0 {
                    fr[b.lado[i] as usize & 1] += 1.0;
                }
            }
            serie_fuga.push([fr[0] / homens[0] as f32, fr[1] / homens[1] as f32]);
            if quebrou.is_none() {
                let f = firmes(&b);
                for l in 0..2 {
                    if (f[l] as f32) < QUEBRA * homens[l] as f32 {
                        quebrou = Some(l as u8);
                        t_quebra = t;
                        fim = t + DEPOIS_DA_QUEBRA;
                        break;
                    }
                }
            }
        }
        if t >= fim {
            break;
        }
    }
    let mut mortos = [0usize; 2];
    let mut mortos_na_fuga = [0usize; 2];
    let mut motivos = [[0usize; 3]; 2];
    for i in 0..b.homens() {
        if b.condicao[i] == MORTO {
            let l = b.lado[i] as usize & 1;
            mortos[l] += 1;
            if b.fugiu[i] {
                mortos_na_fuga[l] += 1;
            }
            let m = b.motivo[i] as usize;
            if (1..=3).contains(&m) {
                motivos[l][m - 1] += 1;
            }
        }
    }
    let (espalhamento_inicio, largura_frente, fuga_antes_na_depois) = match quebrou {
        Some(l) => {
            let l = l as usize;
            let xs = &ordem_fuga[l];
            let n = xs.len().max(1) as f32;
            let media = xs.iter().sum::<f32>() / n;
            let desvio = (xs.iter().map(|x| (x - media) * (x - media)).sum::<f32>() / n).sqrt();
            let k = t_quebra as usize;
            let em = |s: isize| serie_fuga.get(((k as isize + s).max(1) - 1) as usize).map(|f| f[l]).unwrap_or(f32::NAN);
            (desvio, larguras[l], [em(-10), em(0), em(10)])
        }
        None => (f32::NAN, f32::NAN, [f32::NAN; 3]),
    };
    Resultado {
        vencedor: quebrou.map(|l| 1 - l),
        t_quebra,
        homens,
        mortos,
        mortos_na_fuga,
        motivos,
        firmes: firmes(&b),
        espalhamento_inicio,
        largura_frente,
        fuga_antes_na_depois,
        segundos: t,
    }
}

impl Batalha {
    /// Memória estimada da batalha, em bytes (vetores do estado e fichas).
    pub fn memoria_estimada(&self) -> usize {
        let n = self.homens();
        let por_homem = 4 * 40 + 8 + 4 * 4 + 4 * combate::REGIOES + 8 * 4;
        let fichas: usize = self
            .fichas
            .iter()
            .map(|f| std::mem::size_of::<Homem>() + f.nome.capacity() + f.amigos.capacity() * 8 + f.equipamento.nome.capacity())
            .sum();
        n * por_homem + fichas + n * (std::mem::size_of::<Novo>() + std::mem::size_of::<Pensamento>() + std::mem::size_of::<Acao>())
    }
}

/// Debandada local: 100 × 30 contra 100 × 30, com um trecho de 20 filas do azul no meio da linha muito
/// pouco disciplinado e pouco corajoso. Fração dos azuis que já fugiram, por distância (na largada) até
/// o trecho fraco, aos 30, 60, 90 e 120 s.
pub fn medir_setor(semente: u64) -> String {
    let mut b = Batalha::frente(100, 30, 100, 30, semente);
    const FAIXAS: [(f32, f32, &str); 4] = [(0.0, 9.0, "fraco"), (9.0, 18.0, "0-9m"), (18.0, 27.0, "9-18m"), (27.0, 99.0, "18m+")];
    let mut faixa = vec![usize::MAX; b.homens()];
    let mut total = [0usize; 4];
    for i in 0..b.homens() {
        if b.lado[i] != 0 {
            continue;
        }
        let ax = b.x[i].abs();
        let k = FAIXAS.iter().position(|&(a, z, _)| ax >= a && ax < z).unwrap();
        faixa[i] = k;
        total[k] += 1;
        if k == 0 {
            b.fichas[i].tracos.disciplina = 0.05;
            b.fichas[i].tracos.coragem = 0.2;
        }
    }
    let mut linha = format!("setor semente={semente} |");
    for t in [30u64, 60, 90, 120] {
        while b.passo < t * 30 {
            b.passo();
        }
        let mut fugiu = [0usize; 4];
        for i in 0..b.homens() {
            if faixa[i] != usize::MAX && b.fugiu[i] {
                fugiu[faixa[i]] += 1;
            }
        }
        linha += &format!(" {t}s:");
        for k in 0..4 {
            linha += &format!(" {}={:.2}", FAIXAS[k].2, fugiu[k] as f32 / total[k] as f32);
        }
        linha += " |";
    }
    linha
}

/// Envolvimento: fundo 50 × 40 (azul) contra largo 200 × 10 (vermelho). Aos 30, 60, 90 e 120 s: frente,
/// fundura e largura do bloco azul firme (percentis 2 e 98) e quantos vermelhos firmes estão colados aos
/// flancos dele (até 2 m) ou atrás dele.
pub fn medir_envolvimento(semente: u64) -> String {
    let mut b = Batalha::frente(50, 40, 200, 10, semente);
    let mut linha = format!("envolve semente={semente}");
    let firme = |b: &Batalha, i: usize| b.postura[i] == EM_PE && b.condicao[i] == CONSCIENTE && b.fuga[i] == 0;
    for t in [30u64, 60, 90, 120] {
        while b.passo < t * 30 {
            b.passo();
        }
        let (mut xs, mut ys) = (vec![], vec![]);
        for i in 0..b.homens() {
            if b.lado[i] == 0 && firme(&b, i) {
                xs.push(b.x[i]);
                ys.push(b.y[i]);
            }
        }
        if xs.is_empty() {
            break;
        }
        xs.sort_by(f32::total_cmp);
        ys.sort_by(f32::total_cmp);
        let q = |v: &Vec<f32>, f: f32| v[((v.len() - 1) as f32 * f) as usize];
        let (x0, x1, yf, yt) = (q(&xs, 0.02), q(&xs, 0.98), q(&ys, 0.98), q(&ys, 0.02));
        let (mut flanco, mut atras) = (0, 0);
        for i in 0..b.homens() {
            if b.lado[i] == 1 && firme(&b, i) {
                let (x, y) = (b.x[i], b.y[i]);
                if y < yf - 1.0 && y > yt && (x > x0 - 2.0 && x < x0 || x > x1 && x < x1 + 2.0) {
                    flanco += 1;
                }
                if y < yt && x > x0 - 2.0 && x < x1 + 2.0 {
                    atras += 1;
                }
            }
        }
        linha += &format!(
            " | {t}s: frente {yf:.0} m, fundura {:.0} m, largura {:.0} m, colados ao flanco {flanco}, atrás {atras}",
            yf - yt,
            x1 - x0
        );
    }
    linha
}

/// 2f. Chegada: 200 × 6 contra 200 × 6, todos parados; o general azul manda uma ordem a cada
/// companhia azul, por corneta (andar devagar) ou por mensageiro (girar um pouco). Para cada companhia,
/// a distância do general ao capitão e o tempo até 90% da companhia saber.
pub fn medir_chegada(semente: u64) -> Vec<String> {
    let mut linhas = Vec::new();
    for meio in ["corneta", "mensageiro"] {
        let mut b = Batalha::frente(200, 6, 200, 6, semente);
        for c in 0..b.companhias.len() {
            let mut o = *b.companhias[c].ordem();
            (o.v, o.empurra) = (0.0, false);
            b.ordenar_ja(c, o);
        }
        let g = b.general[0] as usize;
        let mut alvos = Vec::new();
        let azuis: Vec<usize> = (0..b.companhias.len()).filter(|&c| b.companhias[c].lado == 0).collect();
        for c in azuis {
            let mut o = *b.companhias[c].ultima();
            if meio == "corneta" {
                o.v = 0.3;
            } else {
                o.giro = 0.3;
            }
            b.ordenar(c, o).expect("general");
            let k = b.companhias[c].capitao as usize;
            let (dx, dy) = (b.x[k] - b.x[g], b.y[k] - b.y[g]);
            let membros: Vec<usize> = (0..b.homens()).filter(|&i| b.companhia[i] as usize == c).collect();
            alvos.push((c, b.companhias[c].ordens.len() as u16, (dx * dx + dy * dy).sqrt(), membros, f32::NAN));
        }
        for p in 0..60 * HZ as usize {
            b.passo();
            let t = (p + 1) as f32 / HZ as f32;
            for a in alvos.iter_mut().filter(|a| a.4.is_nan()) {
                let sabem = a.3.iter().filter(|&&i| b.ordem_versao[i] >= a.1).count();
                if sabem * 10 >= a.3.len() * 9 {
                    a.4 = t;
                }
            }
        }
        let mut linha = format!("chegada meio={meio} |");
        for a in &alvos {
            linha += &format!(" {:.0} m: {:.1} s |", a.2, a.4);
        }
        linhas.push(linha);
    }
    linhas
}

/// Empilhamento: 100 × 30 contra 100 × 30. A cada 30 s, entre os firmes a até 6 m de um inimigo firme,
/// a distância até o companheiro mais perto à frente e ao lado (mediana, m; procura até 1,5 m), e
/// quantos têm alguém da frente a menos de 0,45 m (o espaço cerrado de Asclepiódoto).
pub fn medir_fileiras(semente: u64, empurra: bool) -> Vec<String> {
    let mut b = Batalha::frente(100, 30, 100, 30, semente);
    if empurra {
        b.mandar_empurrar();
    }
    let mut linhas = Vec::new();
    for t in 1..=4 {
        for _ in 0..30 * HZ {
            b.passo();
        }
        let (mut frente, mut lado) = (Vec::new(), Vec::new());
        let (mut zona, mut passou) = (0, 0);
        for i in (0..b.homens()).filter(|&i| b.apto(i)) {
            let (mut df, mut dl, mut perto, mut atras) = (f32::MAX, f32::MAX, false, false);
            for j in (0..b.homens()).filter(|&j| j != i && b.apto(j)) {
                let (dx, dy) = ((b.x[j] - b.x[i]).abs(), (b.y[j] - b.y[i]) * if b.lado[i] == 0 { 1.0 } else { -1.0 });
                if b.lado[j] != b.lado[i] {
                    perto |= dx * dx + dy * dy < 36.0;
                    atras |= dy < -0.5 && dx * dx + dy * dy < 9.0;
                } else if dy > 0.0 && dx < 0.3 {
                    df = df.min(dy);
                } else if dy.abs() < 0.3 {
                    dl = dl.min(dx);
                }
            }
            if perto {
                zona += 1;
                passou += atras as usize;
                if df < 1.5 {
                    frente.push(df);
                }
                if dl < 1.5 {
                    lado.push(dl);
                }
            }
        }
        frente.sort_by(f32::total_cmp);
        lado.sort_by(f32::total_cmp);
        let med = |v: &Vec<f32>| v.get(v.len() / 2).copied().unwrap_or(f32::NAN);
        let colados = frente.iter().filter(|&&d| d < 0.45).count();
        linhas.push(format!(
            "fileiras semente={semente} empurra={empurra} t={} s | a até 6 m do inimigo: {zona} | com inimigo atrás {passou} | à frente {:.2} m, ao lado {:.2} m | colados no da frente {:.0}%",
            t * 30, med(&frente), med(&lado), 100.0 * colados as f32 / zona.max(1) as f32
        ));
    }
    linhas
}

/// 2f. Giro de ala: 50 × 40 (azul) contra 200 × 10 (vermelho). Com `com_ordem`, o general vermelho
/// manda cada companhia que passa ao lado da frente azul girar 90° para dentro, sem parar de avançar,
/// quando ela já passou 5 m da primeira fileira azul (olhado a cada segundo, nos primeiros 60 s).
pub fn medir_giro(semente: u64, com_ordem: bool) -> String {
    let mut b = Batalha::frente(50, 40, 200, 10, semente);
    let mut mandadas = 0;
    let meia = 50.0 * 0.9 * 0.5 + 5.0;
    let mut ja = vec![false; b.companhias.len()];
    for p in 0..60 * HZ as usize {
        b.passo();
        if !com_ordem || (p + 1) % HZ as usize != 0 {
            continue;
        }
        // Frente azul: o mais adiantado dos firmes azuis.
        let frente_azul = (0..b.homens()).filter(|&i| b.lado[i] == 0 && b.apto(i)).map(|i| b.y[i]).fold(f32::MIN, f32::max);
        for c in 0..b.companhias.len() {
            let comp = &b.companhias[c];
            if ja[c] || comp.lado != 1 || comp.ox.abs() < meia || comp.oy > frente_azul - 5.0 {
                continue;
            }
            let mut o = *comp.ultima();
            // O vermelho olha para -y: a esquerda dele é +x. Quem está em +x gira para a direita.
            o.giro = if comp.ox > 0.0 { -std::f32::consts::FRAC_PI_2 } else { std::f32::consts::FRAC_PI_2 };
            o.v = 1.0;
            ja[c] = true;
            if b.ordenar(c, o).is_ok() {
                mandadas += 1;
            }
        }
    }
    let r = medir_batalha(b, 180.0);
    format!(
        "giro semente={semente} ordem={com_ordem} companhias={mandadas} | vence={} quebra_s={:.0} | firmes azul {} vermelho {} | mortos azul {} vermelho {}",
        match r.vencedor {
            Some(0) => "azul",
            Some(_) => "vermelho",
            None => "ninguém",
        },
        r.t_quebra + 60.0,
        r.firmes[0],
        r.firmes[1],
        r.mortos[0],
        r.mortos[1]
    )
}

/// 2f. Perseguição contida: 100 × 30 contra 100 × 30. Quando um lado quebra (firmes abaixo de 40%),
/// com `conter` o general do vencedor manda todas as suas companhias parar e não perseguir. Mede,
/// nos 30 s seguintes, os mortos do vencido e quantos firmes do vencedor ficaram a mais de 15 m do
/// lugar na companhia.
pub fn medir_contencao(semente: u64, conter: bool) -> String {
    let mut b = Batalha::frente(100, 30, 100, 30, semente);
    let total = [b.lado.iter().filter(|&&l| l == 0).count(), b.lado.iter().filter(|&&l| l == 1).count()];
    let mortos = |b: &Batalha, l: u8| (0..b.homens()).filter(|&i| b.lado[i] == l && b.condicao[i] == MORTO).count();
    let mut quebra = None;
    for p in 0..240 * HZ as usize {
        b.passo();
        if (p + 1) % HZ as usize == 0 {
            for l in 0..2u8 {
                let f = (0..b.homens()).filter(|&i| b.lado[i] == l && b.apto(i)).count();
                if (f as f32) < QUEBRA * total[l as usize] as f32 {
                    quebra = Some((l, (p + 1) as f32 / HZ as f32));
                }
            }
            if quebra.is_some() {
                break;
            }
        }
    }
    let Some((vencido, t)) = quebra else {
        return format!("contencao semente={semente} conter={conter} | ninguém quebrou em 240 s");
    };
    let vencedor = 1 - vencido;
    if conter {
        for c in 0..b.companhias.len() {
            if b.companhias[c].lado == vencedor {
                let mut o = *b.companhias[c].ultima();
                (o.v, o.empurra, o.persegue) = (0.0, false, false);
                let _ = b.ordenar(c, o);
            }
        }
    }
    let antes = mortos(&b, vencido);
    for _ in 0..30 * HZ {
        b.passo();
    }
    let longe = (0..b.homens())
        .filter(|&i| b.lado[i] == vencedor && b.apto(i) && b.companhia[i] != u16::MAX)
        .filter(|&i| {
            let comp = &b.companhias[b.companhia[i] as usize];
            let (lx, ly) = comp.lugar(b.lugar[i], &comp.ordens[b.ordem_versao[i] as usize]);
            let (dx, dy) = (lx - b.x[i], ly - b.y[i]);
            dx * dx + dy * dy > 225.0
        })
        .count();
    let sabem = (0..b.homens())
        .filter(|&i| b.lado[i] == vencedor && b.apto(i) && b.companhia[i] != u16::MAX)
        .filter(|&i| {
            let comp = &b.companhias[b.companhia[i] as usize];
            !comp.ordens[b.ordem_versao[i] as usize].persegue
        })
        .count();
    format!(
        "contencao semente={semente} conter={conter} | quebra {:.0} s ({}) | vencido morre {} em 30 s | vencedor: {} firmes a mais de 15 m do lugar, {} sabem 'não perseguir'",
        t,
        if vencido == 0 { "azul" } else { "vermelho" },
        mortos(&b, vencido) - antes,
        longe,
        sabem
    )
}

/// Escala: ms por passo, ms médio por parte (mente, corpo, combate) e memória estimada, com `nucleos`.
#[cfg(feature = "paralelo")]
pub fn medir_escala(homens: usize, passos: u64, nucleos: usize) -> (Vec<f64>, [f64; 3], usize) {
    let pool = rayon::ThreadPoolBuilder::new().num_threads(nucleos).build().expect("núcleos");
    pool.install(|| {
        let mut b = Batalha::nova(homens, 1415);
        let mut ms = Vec::with_capacity(passos as usize);
        for _ in 0..passos {
            let t = std::time::Instant::now();
            b.passo();
            ms.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        let n = passos as f64;
        (ms, [b.tempos_ms[0] / n, b.tempos_ms[1] / n, b.tempos_ms[2] / n], b.memoria_estimada())
    })
}
