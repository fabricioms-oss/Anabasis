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
/// O bloco de fora está formado quando os homens dele estão, em média, a menos disto do lugar, m
/// (desvio de lado mais um terço do desvio de fundo).
pub const FORMADA_M: f32 = 1.5;
/// Quem está a mais de 2 m do lugar (mudança de forma) anda até isto, m/s, além da ordem. Estimativa.
pub const V_EVOLUCAO: f32 = 1.5;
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
    /// Para que lado abrem os blocos de trás quando a frente alarga: -1 esquerda, 1 direita, 0 os dois.
    pub abre: i8,
    /// Para depois de andar isto, m (0: sem limite).
    pub anda: f32,
    /// Manobra ensaiada: a corneta basta, mesmo mudando a forma.
    pub ensaiada: bool,
}

impl Ordem {
    /// Alargada por blocos inteiros de 10 filas.
    pub fn em_blocos(&self) -> bool {
        self.filas as usize > FILAS_POR_COMPANHIA && (self.filas as usize).is_multiple_of(FILAS_POR_COMPANHIA)
    }
}

/// Lugar a ocupar: meio da primeira fileira, frente e tamanho, m. `andou`: a companhia já está a caminho.
#[derive(Clone, Copy, Debug)]
pub struct Destino {
    pub x: f32,
    pub y: f32,
    pub fx: f32,
    pub fy: f32,
    pub largura: f32,
    pub fundo: f32,
    pub andou: bool,
    /// Chegou ou já luta: a marca some aqui, s. Infinito enquanto falta.
    pub ate: f32,
    pub(crate) de: (f32, f32),
}

impl Destino {
    pub(crate) fn novo(c: &Companhia, adiante: f32, largura: f32, fundo: f32) -> Self {
        Destino { x: c.ox + c.fx * adiante, y: c.oy + c.fy * adiante, fx: c.fx, fy: c.fy, largura, fundo, andou: false, ate: f32::INFINITY, de: (c.ox, c.oy) }
    }

    /// Quanto já andou para o lugar e quanto falta, m.
    pub(crate) fn caminho(&self, c: &Companhia) -> (f32, f32) {
        let ao_longo = |x: f32, y: f32| x * self.fx + y * self.fy;
        (ao_longo(c.ox - self.de.0, c.oy - self.de.1), ao_longo(self.x - c.ox, self.y - c.oy))
    }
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
    /// Tropa (`cenario`), linha de batalha (0 é a da frente) e se guarda sozinha a distância da linha à frente.
    pub tropa: u8,
    pub linha: u8,
    pub acompanha: bool,
    /// Entrando no lugar de outra linha: só avança com o corredor livre.
    pub entra: bool,
    /// Parou sozinha para esperar os manípulos ao lado (não por ordem do general).
    pub espera_vizinhos: bool,
    /// De onde começou a ordem de andar uma distância.
    pub partiu: (f32, f32),
    /// Companhias para quem repete o toque quando aprende a manobra ensaiada (`doutrina.rs`).
    pub chama: Vec<(u16, crate::sinal::Recado)>,
    /// Ordem dada à linha inteira que ainda não chegou aqui: os corneteiros vizinhos que a ouviram a repetem.
    pub pendente: Option<crate::sinal::Recado>,
    /// Versão que trouxe a última ordem de linha e até quando o corneteiro a repete para os vizinhos.
    pub linha_versao: u16,
    pub repassa_ate: f32,
    /// Lugar que esta companhia vai ocupar numa troca de linhas (`doutrina.rs`).
    pub destino: Option<Destino>,
}

impl Companhia {
    /// Já andou o que a ordem mandava?
    pub fn chegou(&self, o: &Ordem) -> bool {
        let d = (self.ox - self.partiu.0) * self.fx + (self.oy - self.partiu.1) * self.fy;
        o.anda > 0.0 && d * o.v.signum() >= o.anda
    }

    /// Velocidade da ordem agora: zero se já andou a distância.
    pub fn v_agora(&self, o: &Ordem) -> f32 {
        if self.chegou(o) { 0.0 } else { o.v }
    }

    pub fn ordem(&self) -> &Ordem {
        &self.ordens[self.versao as usize]
    }

    /// A ordem mais nova, conhecida ou não.
    pub fn ultima(&self) -> &Ordem {
        self.ordens.last().expect("ordem de formação")
    }

    /// Quantos blocos de 10 filas para a direita (positivo) ou esquerda fica o bloco `b` (0 é a frente).
    fn lado_do_bloco(b: usize, abre: i8) -> f32 {
        match abre {
            0 => (if b % 2 == 1 { 1.0 } else { -1.0 }) * b.div_ceil(2) as f32,
            l => l.signum() as f32 * b as f32,
        }
    }

    /// Ponta esquerda e direita da frente, m, medidas do referencial (direita positiva).
    pub fn pontas(&self, o: &Ordem) -> (f32, f32) {
        let filas = o.filas.max(1) as usize;
        if o.em_blocos() {
            let largura = FILAS_POR_COMPANHIA as f32 * o.espaco;
            let (mut e, mut d) = (0.0f32, 0.0f32);
            for b in 0..filas / FILAS_POR_COMPANHIA {
                let l = Self::lado_do_bloco(b, o.abre);
                (e, d) = (e.min(l), d.max(l));
            }
            ((e - 0.5) * largura, (d + 0.5) * largura)
        } else {
            let meia = filas as f32 * o.espaco * 0.5;
            (-meia, meia)
        }
    }

    /// Onde fica, no chão, o lugar número `k` com a forma da ordem `o`.
    pub fn lugar(&self, k: u16, o: &Ordem) -> (f32, f32) {
        let filas = o.filas.max(1) as usize;
        let k = k as usize;
        let (col, fileira) = if o.em_blocos() {
            // Alargar dobrando: a frente fica onde está; as fileiras de trás saem em blocos inteiros para
            // o lado e avançam até a frente (dobrar a frente à custa do fundo, Asclepiódoto 10).
            let fundo = (self.homens as usize).div_ceil(filas).max(1);
            let (c, r) = (k % FILAS_POR_COMPANHIA, k / FILAS_POR_COMPANHIA);
            let bloco = (r / fundo).min(filas / FILAS_POR_COMPANHIA - 1);
            let passo = Self::lado_do_bloco(bloco, o.abre) * FILAS_POR_COMPANHIA as f32;
            (c as f32 - (FILAS_POR_COMPANHIA as f32 - 1.0) * 0.5 + passo, (r - bloco * fundo) as f32)
        } else {
            ((k % filas) as f32 - (filas as f32 - 1.0) * 0.5, (k / filas) as f32)
        };
        let lado = col * o.espaco;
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
        comp.partiu = (comp.ox, comp.oy);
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
        let mut meio = [(0.0f64, 0.0f64, 0u32); 2];
        // Companhia em blocos: a referência é o bloco da frente, que não sai do lugar quando ela alarga.
        let mut frente = vec![(0.0f64, 0.0f64, 0u32); nc];
        for i in 0..self.homens() {
            let c = self.companhia[i];
            if c == u16::MAX || !self.apto(i) {
                continue;
            }
            let comp = &self.companhias[c as usize];
            let m = &mut meio[comp.lado as usize & 1];
            (m.0, m.1, m.2) = (m.0 + self.x[i] as f64, m.1 + self.y[i] as f64, m.2 + 1);
            let (lx, ly) = comp.lugar(self.lugar[i], comp.ordem());
            let (px, py) = ((self.x[i] - (lx - comp.ox)) as f64, (self.y[i] - (ly - comp.oy)) as f64);
            let s = &mut soma[c as usize];
            (s.0, s.1, s.2) = (s.0 + px, s.1 + py, s.2 + 1);
            let o = comp.ordem();
            // A tropa dos cenários usa sempre a metade da frente, para não andar de lado ao dobrar.
            let filas = if comp.tropa != 0 { 2 * FILAS_POR_COMPANHIA } else { o.filas as usize };
            if (o.em_blocos() || comp.tropa != 0) && (self.lugar[i] as usize) < (comp.homens as usize).div_ceil(filas) * FILAS_POR_COMPANHIA {
                let s = &mut frente[c as usize];
                (s.0, s.1, s.2) = (s.0 + px, s.1 + py, s.2 + 1);
            }
        }
        for (l, m) in meio.iter().enumerate().filter(|(_, m)| m.2 > 0) {
            self.centro_firme[l] = ((m.0 / m.2 as f64) as f32, (m.1 / m.2 as f64) as f32);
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
                    let (giro, fica) = (o.giro, if o.interrompe { 0.0 } else { 1.0 });
                    comp.giro_resta = giro + fica * comp.giro_resta;
                    let (o, a) = (comp.ordens[comp.versao as usize], comp.ordens[comp.versao as usize - 1]);
                    if o.anda != a.anda || o.v != a.v {
                        comp.partiu = (comp.ox, comp.oy);
                    }
                }
            }
        }
        for (c, &(sx, sy, n)) in soma.iter().enumerate() {
            let comp = &mut self.companhias[c];
            // Só serve de referência se sobrou gente nele.
            let (sx, sy, n) = if frente[c].2 >= 20 { frente[c] } else { (sx, sy, n) };
            if n > 0 {
                comp.ox = (sx / n as f64) as f32;
                comp.oy = (sy / n as f64) as f32;
            }
            let o = *comp.ordem();
            if comp.giro_resta != 0.0 {
                let (esq, dir) = comp.pontas(&o);
                let largura = (dir - esq).max(o.espaco);
                let d = (V_GIRO / largura * DT).min(comp.giro_resta.abs()) * comp.giro_resta.signum();
                // Ponta de dentro: girar para a esquerda pivota na ponta esquerda (esquerda = (-fy, fx)).
                let meia = if comp.giro_resta > 0.0 { -esq } else { -dir };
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
            // Sem ninguém firme não há companhia para andar.
            let v = if n > 0 { comp.v_agora(&o) } else { 0.0 };
            comp.ox += comp.fx * v * DT;
            comp.oy += comp.fy * v * DT;
        }
        self.soma_companhia = soma;
        if self.passo.is_multiple_of(crate::HZ as u64) {
            for c in 0..nc {
                self.talvez_dividir(c);
            }
        }
    }

    /// Alargada em dois blocos e já formada, a companhia vira duas: o capitão fica com o bloco da frente,
    /// e o segundo leva o de fora, com o corneteiro (dois centuriões por manípulo, cada um com a sua
    /// metade: Políbio 6.24). Cada parte escolhe outro segundo na última fileira.
    fn talvez_dividir(&mut self, c: usize) {
        let comp = &self.companhias[c];
        let o = *comp.ordem();
        if o.filas as usize != 2 * FILAS_POR_COMPANHIA || comp.segundo == NENHUM || (comp.tropa != 0 && comp.tropa != crate::cenario::AFRICANO) || !self.apto(comp.segundo as usize) {
            return;
        }
        let corte = (comp.homens as usize).div_ceil(o.filas as usize) * FILAS_POR_COMPANHIA;
        let (mut erro, mut n) = (0.0f64, 0u32);
        for i in (0..self.homens()).filter(|&i| self.companhia[i] as usize == c && self.apto(i) && self.lugar[i] as usize >= corte) {
            let (lx, ly) = comp.lugar(self.lugar[i], &o);
            let (dx, dy) = (lx - self.x[i], ly - self.y[i]);
            // De lado conta mais: à frente, o bloco livre adianta uns metros do que já luta.
            erro += ((dx * comp.fy - dy * comp.fx).abs() + (dx * comp.fx + dy * comp.fy).abs() / 3.0) as f64;
            n += 1;
        }
        if n < 20 || erro > FORMADA_M as f64 * n as f64 {
            return;
        }
        let nova = self.companhias.len();
        let mut b = comp.clone();
        let lado = Companhia::lado_do_bloco(1, o.abre) * FILAS_POR_COMPANHIA as f32 * o.espaco;
        (b.ox, b.oy) = (comp.ox + comp.fy * lado, comp.oy - comp.fx * lado);
        let simples = Ordem { filas: FILAS_POR_COMPANHIA as u16, giro: 0.0, interrompe: false, abre: 0, ..o };
        for i in 0..self.homens() {
            if self.companhia[i] as usize == c && self.lugar[i] as usize >= corte {
                self.companhia[i] = nova as u16;
                self.lugar[i] -= corte as u16;
                self.ordem_versao[i] = 0;
            }
        }
        b.homens = b.homens.saturating_sub(corte as u32);
        b.capitao = b.segundo;
        b.estandarte = NENHUM;
        (b.ordens, b.mandada, b.versao, b.toque_versao, b.giro_resta) = (vec![simples], simples, 0, 0, 0.0);
        (b.mandadas, b.num_movimento, b.num_forma, b.num_interrompe) = (0, 0, 0, 0);
        self.companhias.push(b);
        // Quem ficou: a mesma ordem, em 10 filas. Todos os que conhecem a versão atual conhecem a nova.
        let comp = &mut self.companhias[c];
        comp.homens = corte as u32;
        comp.corneteiro = NENHUM;
        comp.segundo = NENHUM;
        let v = comp.versao as usize;
        (comp.ordens[v].filas, comp.ordens[v].abre) = (FILAS_POR_COMPANHIA as u16, 0);
        for o in comp.ordens.iter_mut().skip(v + 1) {
            if o.filas as usize == 2 * FILAS_POR_COMPANHIA {
                (o.filas, o.abre) = (FILAS_POR_COMPANHIA as u16, 0);
            }
        }
        if comp.mandada.filas as usize == 2 * FILAS_POR_COMPANHIA {
            (comp.mandada.filas, comp.mandada.abre) = (FILAS_POR_COMPANHIA as u16, 0);
        }
        for k in [c, nova] {
            let capitao = self.companhias[k].capitao;
            let ultimo = (0..self.homens())
                .filter(|&i| self.companhia[i] as usize == k && self.apto(i) && i as u32 != capitao && self.posto[i] == SOLDADO)
                .max_by_key(|&i| (self.lugar[i] as usize / FILAS_POR_COMPANHIA, std::cmp::Reverse(self.lugar[i])));
            if let Some(i) = ultimo {
                self.companhias[k].segundo = i as u32;
                self.posto[i] = OFICIAL;
            }
        }
        self.soma_companhia.push((0.0, 0.0, n));
        self.avisar_de(c, &format!("o segundo formou a ponta de fora como companhia {}", nova + 1));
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
        // Mudança de forma: quem vai para o lado e para a frente sai primeiro para o lado; quem volta para
        // trás desce primeiro. Assim os blocos passam inteiros, sem se atravessar.
        let (adiante, lateral) = (cx * comp.fx + cy * comp.fy, cx * comp.fy - cy * comp.fx);
        let longe = 1.5 * K_LUGAR;
        if (o.em_blocos() || o.ensaiada) && adiante.abs() > longe && lateral.abs() > longe {
            if adiante > 0.0 {
                (cx, cy) = (comp.fy * lateral, -comp.fx * lateral);
            } else {
                (cx, cy) = (comp.fx * adiante, comp.fy * adiante);
            }
        }
        let m = (cx * cx + cy * cy).sqrt();
        let teto = if (o.em_blocos() || o.ensaiada) && m > 2.0 * K_LUGAR { V_EVOLUCAO } else { V_AJUSTE };
        if m > teto {
            cx *= teto / m;
            cy *= teto / m;
        }
        Some(OrdemDoHomem {
            frente: (comp.fx, comp.fy),
            v: comp.v_agora(o),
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
                abre: 0,
                anda: 0.0,
                ensaiada: false,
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
                tropa: 0,
                linha: 0,
                acompanha: false,
                entra: false,
                espera_vizinhos: false,
                partiu: (0.0, 0.0),
                chama: Vec::new(),
                pendente: None,
                linha_versao: 0,
                repassa_ate: 0.0,
                destino: None,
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
        // Com esforço: sem ele as pernas não freiam e um esbarrão o faz deslizar para fora do campo.
        self.por(f, 0.0, y, frente, lado, (0.0, 0.0), 0.5, false);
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
