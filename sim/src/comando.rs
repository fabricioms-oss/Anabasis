//! Etapa 2: cadeia de comando (2a) e ordens (2b).
//!
//! 2a. Cada lado tem um general, um homem de verdade parado atrás do centro do exército, e cada
//! companhia (um bloco de filas da formação) tem um capitão e um segundo, também homens da formação.
//! Fonte: Políbio 6.24 descreve dois centuriões por manípulo; com os dois presentes, o primeiro
//! comanda a metade direita e o segundo a esquerda; se um falta, o outro comanda o todo, para que a
//! unidade nunca fique sem chefe; e o optio, o segundo em comando, ficava atrás da última fileira e
//! mantinha os homens em formação. Aqui o capitão fica na primeira fileira, na ponta direita, e o
//! segundo na última fileira, na ponta esquerda, longe do barulho da frente. Se o capitão cai,
//! desmaia, morre ou foge, o segundo comanda; sem os dois, a companhia segue a última ordem que tinha.
//!
//! 2b. Cada homem tem um lugar na companhia (fila e fileira). A companhia é um referencial: a frente
//! (para onde olha) e o meio da primeira fileira. O referencial não manda em ninguém: a cada passo é
//! estimado pela média de onde os homens firmes estão e só então anda, gira ou para conforme a ordem.
//! Cada homem quer a velocidade da ordem mais uma correção pequena para o seu lugar. Com a ordem de
//! empurrar, só o desvio de lado é corrigido (os de trás fecham e empurram); em contato com o
//! inimigo, ninguém corrige o lugar.
//!
//! Espaços entre homens (Asclepiódoto, Tática 4): aberto, 4 côvados (cerca de 1,8 m); denso,
//! 2 côvados (0,9 m); escudos cerrados, 1 côvado (0,45 m).
//!
//! Cada companhia guarda todas as ordens que recebeu; cada homem segue a versão que conhece
//! (`ordem_versao`) e o referencial segue a do comandante (`versao`). Até a 2c, `ordenar_ja` faz
//! todos conhecerem a nova na hora; na 2c ela viaja.

use crate::{Batalha, CONSCIENTE, DT, EM_PE};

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
/// Espaços entre homens (Asclepiódoto), m.
pub const ESPACO_ABERTO: f32 = 1.8;
pub const ESPACO_DENSO: f32 = 0.9;
pub const ESPACO_CERRADO: f32 = 0.45;
/// Correção para o lugar: ganho (1/s) e velocidade máxima da correção (m/s). Estimativas.
pub const K_LUGAR: f32 = 0.5;
pub const V_AJUSTE: f32 = 0.6;
/// Fileira do estandarte (a contar de 0), com lutadores à frente dele. Estimativa.
pub const FILEIRA_ESTANDARTE: usize = 5;
/// Velocidade da ponta de fora num giro de ala, m/s. Estimativa (passo de marcha).
pub const V_GIRO: f32 = 1.0;

/// O que a companhia faz. `v` é a velocidade ao longo da frente (negativa: recua de frente para o
/// inimigo); `giro` é quanto girar a ala, em radianos (positivo: para a esquerda), em torno da ponta
/// de dentro; `filas` e `espaco` dão a forma.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ordem {
    pub v: f32,
    pub esforco: f32,
    pub empurra: bool,
    pub filas: u16,
    pub espaco: f32,
    pub giro: f32,
    pub persegue: bool,
    /// Larga o giro que ainda estiver em andamento ou a caminho (parar, recuar).
    pub interrompe: bool,
}

#[derive(Clone, Debug)]
pub struct Companhia {
    pub lado: u8,
    pub capitao: u32,
    pub segundo: u32,
    /// Quem leva o estandarte (algumas fileiras atrás da frente, no meio) e o corneteiro (última
    /// fileira, no meio, perto do segundo). `NENHUM`: perdido.
    pub estandarte: u32,
    pub corneteiro: u32,
    /// A última ordem que o corneteiro tocou para a companhia, e até quando o toque dura, s.
    pub toque_versao: u16,
    pub toque_ate: f32,
    /// Todas as ordens recebidas; a primeira é a de formação, a última é a mais nova.
    pub ordens: Vec<Ordem>,
    /// O que o general já mandou, tenha chegado ou não: a próxima ordem dele parte daqui.
    pub mandada: Ordem,
    /// Quantas ordens o general já mandou, e o número da última que mexeu no movimento, na forma e
    /// da última que interrompeu o giro, entre as que chegaram. Ordem velha não desfaz a nova.
    pub mandadas: u32,
    pub num_movimento: u32,
    pub num_forma: u32,
    pub num_interrompe: u32,
    /// A ordem que o comandante conhece; é ela que move o referencial.
    pub versao: u16,
    /// Referencial: meio da primeira fileira e frente.
    pub ox: f32,
    pub oy: f32,
    pub fx: f32,
    pub fy: f32,
    /// Quanto do giro da ordem ainda falta, em radianos.
    pub giro_resta: f32,
    /// Homens da companhia na formação.
    pub homens: u32,
}

impl Companhia {
    pub fn ordem(&self) -> &Ordem {
        &self.ordens[self.versao as usize]
    }

    /// A ordem mais nova, conhecida ou não.
    pub fn ultima(&self) -> &Ordem {
        self.ordens.last().expect("ordem de formação")
    }

    /// Onde fica, no chão, o lugar número `k` com a forma da ordem `o`.
    pub fn lugar(&self, k: u16, o: &Ordem) -> (f32, f32) {
        let filas = o.filas.max(1) as usize;
        let (col, fileira) = ((k as usize % filas) as f32, (k as usize / filas) as f32);
        let lado = (col - (filas as f32 - 1.0) * 0.5) * o.espaco;
        let tras = fileira * o.espaco;
        // Direita de quem olha para (fx, fy) é (fy, -fx).
        (self.ox + self.fy * lado - self.fx * tras, self.oy - self.fx * lado - self.fy * tras)
    }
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

    /// Acrescenta uma ordem à companhia e devolve a versão dela. Quem a conhece é outra questão (2c).
    pub fn nova_ordem(&mut self, c: usize, ordem: Ordem) -> u16 {
        self.companhias[c].ordens.push(ordem);
        (self.companhias[c].ordens.len() - 1) as u16
    }

    /// Provisório até a 2c: a ordem chega na hora ao comandante e a todos os homens da companhia.
    pub fn ordenar_ja(&mut self, c: usize, ordem: Ordem) {
        let v = self.nova_ordem(c, ordem);
        let comp = &mut self.companhias[c];
        comp.versao = v;
        comp.mandada = Ordem { giro: 0.0, interrompe: false, ..ordem };
        comp.giro_resta = ordem.giro;
        for i in 0..self.homens() {
            if self.companhia[i] as usize == c {
                self.ordem_versao[i] = v;
            }
        }
    }

    /// A cada passo: estima onde cada companhia está (média dos firmes menos o lugar de cada um) e
    /// move o referencial conforme a ordem do comandante: gira a ala em torno da ponta de dentro e
    /// anda ao longo da frente.
    pub(crate) fn atualizar_companhias(&mut self) {
        let nc = self.companhias.len();
        if nc == 0 {
            return;
        }
        let mut soma = std::mem::take(&mut self.soma_companhia);
        soma.clear();
        soma.resize(nc, (0.0, 0.0, 0));
        for i in 0..self.homens() {
            let c = self.companhia[i];
            if c == u16::MAX || !self.apto(i) {
                continue;
            }
            let comp = &self.companhias[c as usize];
            let (lx, ly) = comp.lugar(self.lugar[i], comp.ordem());
            let s = &mut soma[c as usize];
            s.0 += (self.x[i] - (lx - comp.ox)) as f64;
            s.1 += (self.y[i] - (ly - comp.oy)) as f64;
            s.2 += 1;
        }
        // O referencial segue a ordem que o comandante conhece; cada ordem nova soma o giro dela ao
        // que falta (andar não apaga o giro); parar e recuar o interrompem.
        for c in 0..nc {
            if let Some(k) = self.comandante(c) {
                let v = self.ordem_versao[k];
                let comp = &mut self.companhias[c];
                while comp.versao < v {
                    comp.versao += 1;
                    let o = comp.ordem();
                    let (giro, interrompe) = (o.giro, o.interrompe);
                    comp.giro_resta = giro + if interrompe { 0.0 } else { comp.giro_resta };
                }
            }
        }
        for (c, &(sx, sy, n)) in soma.iter().enumerate() {
            let comp = &mut self.companhias[c];
            if n > 0 {
                comp.ox = (sx / n as f64) as f32;
                comp.oy = (sy / n as f64) as f32;
            }
            let o = *comp.ordem();
            if comp.giro_resta != 0.0 {
                let largura = (o.filas.max(1) as f32 * o.espaco).max(o.espaco);
                let d = (V_GIRO / largura * DT).min(comp.giro_resta.abs()) * comp.giro_resta.signum();
                // Ponta de dentro: girar para a esquerda pivota na ponta esquerda (esquerda = (-fy, fx)).
                let meia = largura * 0.5 * comp.giro_resta.signum();
                let (px, py) = (comp.ox - comp.fy * meia, comp.oy + comp.fx * meia);
                // Rotação por um ângulo pequeno, só com + − × ÷ e raiz (determinismo).
                let (sen, cos) = (d, (1.0 - d * d).max(0.0).sqrt());
                let gira = |x: f32, y: f32| (x * cos - y * sen, x * sen + y * cos);
                let (rx, ry) = gira(comp.ox - px, comp.oy - py);
                (comp.ox, comp.oy) = (px + rx, py + ry);
                let (fx, fy) = gira(comp.fx, comp.fy);
                let m = (fx * fx + fy * fy).sqrt();
                (comp.fx, comp.fy) = (fx / m, fy / m);
                comp.giro_resta -= d;
                if comp.giro_resta.abs() < 1e-6 {
                    comp.giro_resta = 0.0;
                }
            }
            comp.ox += comp.fx * o.v * DT;
            comp.oy += comp.fy * o.v * DT;
        }
        self.soma_companhia = soma;
    }

    /// Para a mente, de quem é de uma companhia: frente da ordem, velocidade (com sinal), esforço,
    /// empurrar, perseguir e a correção para o lugar.
    pub(crate) fn ordem_da_companhia(&self, i: usize) -> Option<OrdemDoHomem> {
        let c = self.companhia[i];
        if c == u16::MAX {
            return None;
        }
        let comp = &self.companhias[c as usize];
        let o = &comp.ordens[self.ordem_versao[i] as usize];
        let (lx, ly) = comp.lugar(self.lugar[i], o);
        let (mut cx, mut cy) = ((lx - self.x[i]) * K_LUGAR, (ly - self.y[i]) * K_LUGAR);
        if o.empurra {
            // Com a ordem de empurrar, só o desvio de lado: os de trás fecham e empurram.
            let ao_longo = cx * comp.fx + cy * comp.fy;
            cx -= comp.fx * ao_longo;
            cy -= comp.fy * ao_longo;
        }
        let m = (cx * cx + cy * cy).sqrt();
        if m > V_AJUSTE {
            cx *= V_AJUSTE / m;
            cy *= V_AJUSTE / m;
        }
        Some(OrdemDoHomem {
            frente: (comp.fx, comp.fy),
            v: o.v,
            esforco: o.esforco,
            empurra: o.empurra,
            persegue: o.persegue,
            espaco: o.espaco,
            correcao: (cx, cy),
        })
    }

    /// Divide um bloco já posto (índices `base..base + n`, fileira por fileira, da coluna 0 à última)
    /// em companhias de `FILAS_POR_COMPANHIA` filas e escolhe o capitão (primeira fileira, ponta direita
    /// de quem olha para a frente) e o segundo (última fileira, ponta esquerda). O lugar de cada homem
    /// conta da esquerda para a direita, fileira por fileira.
    pub(crate) fn formar_companhias(&mut self, base: usize, n: usize, largura: usize) {
        let fundo = n.div_ceil(largura);
        let lado = self.lado[base];
        let (fx, fy) = (self.fx[base], self.fy[base]);
        // Direita de quem olha para (fx, fy) é (fy, -fx); a coluna cresce em x.
        let direita_cresce = fy > 0.0;
        let mut col0 = 0;
        while col0 < largura {
            let col1 = (col0 + FILAS_POR_COMPANHIA).min(largura);
            let filas = col1 - col0;
            let c = self.companhias.len();
            let (mut sx, mut sy, mut na) = (0.0f32, 0.0f32, 0.0f32);
            for fileira in 0..fundo {
                for col in col0..col1 {
                    let i = base + fileira * largura + col;
                    if i < base + n {
                        self.companhia[i] = c as u16;
                        let da_esquerda = if direita_cresce { col - col0 } else { col1 - 1 - col };
                        self.lugar[i] = (fileira * filas + da_esquerda) as u16;
                        if fileira == 0 {
                            sx += self.x[i];
                            sy += self.y[i];
                            na += 1.0;
                        }
                    }
                }
            }
            let (dir, esq) = if direita_cresce { (col1 - 1, col0) } else { (col0, col1 - 1) };
            let i = base + dir;
            self.posto[i] = OFICIAL;
            // O segundo, como o optio: na última fileira que existe nessa fila, na ponta esquerda.
            let ultima = (0..fundo).rev().find(|&f| base + f * largura + esq < base + n).unwrap_or(0);
            let seg = base + ultima * largura + esq;
            let tem_segundo = seg != i;
            if tem_segundo {
                self.posto[seg] = OFICIAL;
            }
            // O homem do meio de uma fileira, se existe e não é oficial.
            let no_meio = |f: usize| {
                let k = base + f * largura + col0 + filas / 2;
                if k < base + n && self.posto[k] == SOLDADO { k as u32 } else { NENHUM }
            };
            let v = self.ordem_vx[i] * fx + self.ordem_vy[i] * fy;
            let ordem = Ordem {
                v,
                esforco: self.ordem_esforco[i],
                empurra: self.ordem_empurra[i],
                filas: filas as u16,
                espaco: ESPACO_DENSO,
                giro: 0.0,
                persegue: true,
                interrompe: false,
            };
            self.companhias.push(Companhia {
                lado,
                capitao: i as u32,
                segundo: if tem_segundo { seg as u32 } else { NENHUM },
                estandarte: no_meio(FILEIRA_ESTANDARTE.min(fundo / 2)),
                corneteiro: no_meio(fundo - 1),
                toque_versao: 0,
                toque_ate: 0.0,
                ordens: vec![ordem],
                mandada: ordem,
                mandadas: 0,
                num_movimento: 0,
                num_forma: 0,
                num_interrompe: 0,
                versao: 0,
                ox: sx / na.max(1.0),
                oy: sy / na.max(1.0),
                fx,
                fy,
                giro_resta: 0.0,
                homens: (0..fundo).map(|f| (col0..col1).filter(|&c| base + f * largura + c < base + n).count()).sum::<usize>() as u32,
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

/// O que a ordem da companhia pede a um homem.
pub(crate) struct OrdemDoHomem {
    pub frente: (f32, f32),
    pub v: f32,
    pub esforco: f32,
    pub empurra: bool,
    pub persegue: bool,
    pub espaco: f32,
    pub correcao: (f32, f32),
}
