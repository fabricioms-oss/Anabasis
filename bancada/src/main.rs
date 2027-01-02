//! Bancada: roda a batalha sem tela e imprime uma linha por medição.
//!
//! Sem argumentos (duplo clique no Windows): confere o determinismo e mede 20 mil homens
//! com 1, 4 e todos os núcleos, depois espera Enter.
//! Com argumentos: `bancada --homens 20000 --passos 300 --nucleos 4 --semente 1415`.
//! `bancada --coluna`: coluna de 1 a 50 fileiras empurrando contra uma parede.
//! `bancada --corredor`: velocidade × densidade num corredor, comparada com Weidmann.
//! `bancada --mente`: cena padrão com e sem mente, contágio do medo e cansaço.
//! `bancada --combate`: duelos, cena padrão por 120 s, estocadas por fileira, motivos das mortes.
//! `bancada --bateria`: batalhas até um lado quebrar (neutro, profundidade, mesmo número).
//! `bancada --escala`: 5, 10, 20 e 30 mil homens, tempo por parte do passo e memória.

use std::io::BufRead;

const VERSAO: &str = match option_env!("ANABASIS_VERSAO") {
    Some(v) => v,
    None => "local",
};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let maquina = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    println!("Anabasis bancada {VERSAO}, {maquina} núcleos lógicos, passo de {} Hz", sim::HZ);

    if args.is_empty() {
        let um = sim::rodar(5000, 450, 1, 1415);
        let ok = [2, 8].iter().all(|&n| sim::rodar(5000, 450, n, 1415) == um);
        println!("determinismo 1/2/8 núcleos: {}", if ok { "ok" } else { "FALHOU" });
        for n in [1, 4, maquina] {
            println!("{}", linha(20000, 300, n, 1415));
        }
        for h in [5000, 10000, 30000] {
            println!("{}", escala(h, maquina));
        }
        println!("luta longa: 20 mil por 240 s (cerca de 1 a 2 min por linha)");
        for n in [4, maquina] {
            println!("{}", luta(n));
        }
        println!("Pressione Enter para sair.");
        let _ = std::io::stdin().lock().lines().next();
        return;
    }

    if args.iter().any(|a| a == "--coluna") {
        // Coluna de 6 homens de largura contra uma parede, esforço máximo, 15 s.
        // Primeiro só a mecânica (sem queda nem sufocamento), depois com o corpo vivo.
        for fileiras in [1, 2, 5, 10, 20, 50] {
            let c = sim::medir_coluna(fileiras, 6, 1415, 1.0, 15.0, false);
            println!(
                "coluna fileiras={} forca_frente_N={:.0} soma_pernas_N={:.0} razao={:.3} t90_s={:.2} vmax={:.3} compressao_max_cm={:.1}",
                c.fileiras,
                c.forca_frente,
                c.soma_pernas,
                c.forca_frente / c.soma_pernas,
                c.t90,
                c.vmax,
                c.compressao_max * 100.0
            );
        }
        for fileiras in [1, 2, 5, 10, 20, 50] {
            let c = sim::medir_coluna(fileiras, 6, 1415, 1.0, 60.0, true);
            let (caidos, desmaiados, mortos) = c.contagem;
            println!(
                "coluna_viva fileiras={} segundos=60 forca_frente_N={:.0} primeiro_desmaio_s={:.1} caidos={} desmaiados={} mortos={} de {}",
                c.fileiras, c.forca_frente, c.primeiro_desmaio, caidos, desmaiados, mortos, c.fileiras * 6
            );
        }
        return;
    }

    if args.iter().any(|a| a == "--mente") {
        for mente in [false, true] {
            for (t, c, d, m, f, medo, cans) in sim::medir_cena(20000, 60, 5, mente) {
                println!("cena mente={mente} t={t}s caidos={c} desmaiados={d} mortos={m} fugindo={f} medo_medio={medo:.3} cansaco_medio={cans:.3}");
            }
        }
        for disc in [0.1f32, 0.5, 0.9] {
            println!("contagio disciplina={disc} fugiram={} de 600 (24 começaram)", sim::medir_contagio(disc, 1415));
        }
        let serie = sim::medir_cansaco(30);
        let pico = serie.iter().copied().fold(0.0, f32::max);
        let metade = serie.iter().position(|&f| f < 0.5 * pico).map(|s| s + 1);
        println!("cansaco forca_por_segundo_N={:?} pico={pico:.0} cai_a_metade_em_s={metade:?}", serie.iter().map(|f| f.round() as i32).collect::<Vec<_>>());
        return;
    }

    if args.iter().any(|a| a == "--combate") {
        // Duelos em 20 sementes.
        let mut tempos = Vec::new();
        let (mut mortes, mut empates) = ([0usize; 2], 0);
        for semente in 1..=20 {
            let (t, m, de_pe) = sim::medir_duelo(semente, 60);
            if !t.is_nan() {
                tempos.push(t);
            }
            mortes[0] += m[0];
            mortes[1] += m[1];
            if de_pe[0] && de_pe[1] {
                empates += 1;
            }
        }
        tempos.sort_by(|a, b| a.total_cmp(b));
        let mediana = tempos.get(tempos.len() / 2).copied().unwrap_or(f32::NAN);
        println!("duelo 20 sementes 60 s: com ferida {} · 1a ferida mediana {mediana:.1} s · mortos azul {} vermelho {} · os dois ainda de pé em {empates}", tempos.len(), mortes[0], mortes[1]);
        // Cena padrão por 120 s.
        let mut b = sim::Batalha::nova(20000, 1415);
        for s in 1..=120 {
            for _ in 0..sim::HZ {
                b.passo();
            }
            if s % 10 == 0 {
                let l = b.por_lado();
                println!("cena t={s}s azul(de pé {} feridos {} mortos {} fugindo {}) vermelho(de pé {} feridos {} mortos {} fugindo {}) fogo_amigo={}", l[0].0, l[0].1, l[0].2, l[0].3, l[1].0, l[1].1, l[1].2, l[1].3, b.fogo_amigo);
            }
        }
        let mut por_fila = [0u64; 8];
        for i in 0..b.homens() {
            por_fila[(b.fila[i] as usize).min(7)] += b.estocadas[i] as u64;
        }
        println!("estocadas por fileira inicial (0 = frente, 7 = 7 ou mais): {por_fila:?}");
        let mut motivos = [0usize; 4];
        for i in 0..b.homens() {
            if b.condicao[i] == sim::MORTO {
                motivos[(b.motivo[i] as usize).min(3)] += 1;
            }
        }
        println!("mortos por motivo: sufocado {} sangramento {} golpe {}", motivos[1], motivos[2], motivos[3]);
        return;
    }

    if args.iter().any(|a| a == "--escala") {
        for h in [5000, 10000, 20000, 30000] {
            println!("{}", escala(h, maquina));
        }
        return;
    }

    if std::env::args().any(|a| a == "--fileiras") {
        for semente in 1..=2 {
            for empurra in [false, true] {
                for l in sim::medir_fileiras(semente, empurra) {
                    println!("{l}");
                }
            }
        }
        return;
    }
    if args.iter().any(|a| a == "--ordens") {
        for l in sim::medir_chegada(1) {
            println!("{l}");
        }
        for semente in 1..=2 {
            for com in [false, true] {
                println!("{}", sim::medir_giro(semente, com));
            }
        }
        for semente in 1..=3 {
            for conter in [false, true] {
                println!("{}", sim::medir_contencao(semente, conter));
            }
        }
        return;
    }

    if args.iter().any(|a| a == "--luta") {
        println!("{}", luta(maquina));
        return;
    }

    if args.iter().any(|a| a == "--envolve") {
        for semente in 1..=2 {
            println!("{}", sim::medir_envolvimento(semente));
        }
        return;
    }

    if args.iter().any(|a| a == "--setor") {
        for semente in 1..=3 {
            println!("{}", sim::medir_setor(semente));
        }
        return;
    }

    if args.iter().any(|a| a == "--general") {
        // General automático (vermelho, azul, nenhum, os dois), 100 × 30 contra 100 × 30, 100 m de vão, até 15 min.
        for semente in 1..=3u64 {
            for (nome, lados) in [("nenhum", &[][..]), ("vermelho", &[1][..]), ("azul", &[0][..]), ("os dois", &[0, 1][..])] {
                let mut b = sim::Batalha::frente_a(100, 30, 100, 30, semente, 100.0);
                for &l in lados {
                    b.comandar_sozinho(l);
                }
                let r = sim::medir_batalha(b, 900.0);
                println!(
                    "general semente={semente} comanda={nome} | vence={:?} quebra_s={:.0} | mortos {:?} firmes {:?}",
                    r.vencedor, r.t_quebra, r.mortos, r.firmes
                );
            }
        }
        return;
    }
    if args.iter().any(|a| a == "--punica") {
        // Roma contra Cartago, a partida do jogo. `--troca S`: Roma troca as linhas aos S segundos.
        // `--ia`: Cartago com general. `--ate S` (padrão 300).
        let numero = |nome: &str| args.iter().position(|a| a == nome).and_then(|i| args.get(i + 1)?.parse::<u64>().ok());
        let mut b = sim::Batalha::punica_de(numero("--semente").unwrap_or(1415), 100.0, numero("--manipulos").unwrap_or(30) as usize);
        if args.iter().any(|a| a == "--ia") {
            b.comandar_sozinho(1);
        }
        let ate = numero("--ate").unwrap_or(300);
        let mut seguidos: Vec<usize> = Vec::new();
        let mut no_toque: Vec<(bool, f32)> = Vec::new();
        let t0 = std::time::Instant::now();
        for t in 1..=ate {
            if numero("--troca") == Some(t) {
                no_toque = (0..b.companhias.len()).map(|c| (b.comandante(c).is_some(), b.companhias[c].oy)).collect();
                println!("troca: {:?}", b.trocar_linhas(0));
            }
            if numero("--troca2") == Some(t) {
                println!("troca 2 aos {t}: {:?}", b.trocar_linhas(0));
            }
            // `--quebra`: para quando um lado fica com menos de 40% de firmes.
            if args.iter().any(|a| a == "--quebra") {
                let lado = |l: u8| {
                    let (mut n, mut f, mut m) = (0u32, 0u32, 0u32);
                    for i in (0..b.homens()).filter(|&i| b.lado[i] == l) {
                        n += 1;
                        f += b.apto(i) as u32;
                        m += (b.condicao[i] == sim::MORTO) as u32;
                    }
                    (f as f32 / n as f32, m as f32 / n as f32)
                };
                let (r, c) = (lado(0), lado(1));
                if r.0 < 0.4 || c.0 < 0.4 || t == ate {
                    let quem = if r.0 < 0.4 { "Cartago vence" } else if c.0 < 0.4 { "Roma vence" } else { "ninguém quebra" };
                    println!("fim: {quem} aos {t} s · Roma firmes {:.2} mortos {:.3} · Cartago firmes {:.2} mortos {:.3}", r.0, r.1, c.0, c.1);
                    return;
                }
            }
            for _ in 0..sim::HZ {
                b.passo();
            }
            if let Some(t0) = numero("--troca").filter(|&t0| t >= t0 && t < t0 + 90 && (t - t0) % 5 == 4) {
                // Quem já sabe da troca, largura da frente e lugar das duas linhas que se trocam.
                let mut l = format!("troca +{:2}", t - t0 + 1);
                for tropa in [1u8, 2] {
                    let v: Vec<usize> = (0..b.homens()).filter(|&i| b.tropa[i] == tropa && b.apto(i)).collect();
                    let sabem = v.iter().filter(|&&i| b.companhias[b.companhia[i] as usize].ordens[b.ordem_versao[i] as usize].ensaiada).count();
                    let cs: Vec<_> = b.companhias.iter().filter(|c| c.tropa == tropa).collect();
                    let y = v.iter().map(|&i| b.y[i]).sum::<f32>() / v.len().max(1) as f32;
                    l += &format!(" | {} sabem {:.2} y {y:.0} ref {:.0} v {:.1} de 20 filas {}", sim::cenario::nome(tropa), sabem as f32 / v.len().max(1) as f32, cs.iter().map(|c| c.oy).sum::<f32>() / cs.len() as f32, cs.iter().map(|c| c.ordem().v).sum::<f32>() / cs.len() as f32, cs.iter().filter(|c| c.ordem().filas == 20).count());
                }
                // Linha romana por faixa de 5 m: em quantas há romano firme a até 8 m do meio da linha,
                // quanto ela ondula, e quantos africanos firmes passaram 8 m dela.
                let larg = b.companhias.iter().filter(|c| c.lado == 0).map(|c| c.ox.abs()).fold(0.0, f32::max) + 4.5;
                let n = (2.0 * larg / 5.0) as usize;
                let mut alto = vec![f32::MIN; n];
                for i in (0..b.homens()).filter(|&i| b.lado[i] == 0 && b.apto(i)) {
                    let k = ((b.x[i] + larg) / 5.0).max(0.0) as usize;
                    if k < n {
                        alto[k] = alto[k].max(b.y[i]);
                    }
                }
                let mut o = alto.clone();
                o.sort_by(f32::total_cmp);
                let meio = o[n / 2];
                let boas: Vec<f32> = alto.iter().copied().filter(|y| (y - meio).abs() < 8.0).collect();
                let onda = (boas.iter().map(|y| (y - meio).powi(2)).sum::<f32>() / boas.len() as f32).sqrt();
                let furou = (0..b.homens()).filter(|&i| b.lado[i] == 1 && b.apto(i) && b.y[i] < meio - 8.0).count();
                let foge = (0..b.homens()).filter(|&i| b.lado[i] == 0 && b.fuga[i] != 0).count();
                if args.iter().any(|a| a == "--ouviu") {
                    // Por manípulo, da esquerda para a direita, só os que tinham comandante no toque:
                    // '.' não ouviu, 'o' ouviu e não andou 8 m, '#' ouviu e andou.
                    for l in [1u8, 2] {
                        let mut v: Vec<(i32, char)> = (0..b.companhias.len())
                            .filter(|&c| b.companhias[c].tropa == l && no_toque.get(c).is_some_and(|x| x.0))
                            .map(|c| {
                                let comp = &b.companhias[c];
                                let ouviu = comp.ordens.iter().any(|o| o.ensaiada);
                                (comp.ox as i32, if !ouviu { '.' } else if (comp.oy - no_toque[c].1).abs() > 8.0 { '#' } else { 'o' })
                            })
                            .collect();
                        v.sort_by_key(|x| x.0);
                        let m: String = v.iter().map(|x| x.1).collect();
                        let n = |k: char| v.iter().filter(|x| x.1 == k).count();
                        println!("  {:10} {m}  ouviram {} andaram {} de {}", sim::cenario::nome(l), v.len() - n('.'), n('#'), v.len());
                    }
                }
                if args.iter().any(|a| a == "--companhias") {
                    for c in b.companhias.iter().filter(|c| c.tropa == 2) {
                        println!("  x {:4.0} y {:4.0} filas {} v {:.1} linha {} entra {} acompanha {} versões {}", c.ox, c.oy, c.ordem().filas, c.ordem().v, c.linha, c.entra, c.acompanha, c.ordens.len());
                    }
                }
                println!("{l} | linha {:.2} onda {onda:.1} m furaram {furou} fogem {foge}", boas.len() as f32 / n as f32);
            }
            if args.iter().any(|a| a == "--feridos") && t + 20 >= ate {
                // Um romano mancando e um rastejando, seguidos por 20 s.
                if t + 20 == ate {
                    let perna = |i: usize| b.perna_ferida(i);
                    let longe = |i: usize| (0..b.homens()).filter(|&j| b.lado[j] != b.lado[i] && b.apto(j)).all(|j| (b.x[i] - b.x[j]).hypot(b.y[i] - b.y[j]) > 3.0);
                    seguidos = (0..b.homens()).filter(|&i| b.apto(i) && perna(i) > 0.2 && b.vx[i].hypot(b.vy[i]) > 0.3).take(2)
                        .chain((0..b.homens()).filter(|&i| b.postura[i] == 1 && b.condicao[i] == 0 && perna(i) >= 0.5 && b.carga_peito[i] == 0.0 && longe(i)).take(3)).collect();
                }
                if (ate - t) % 10 == 0 {
                    for &i in &seguidos {
                        println!("  t {t} homem {i} tropa {} em ({:.1}, {:.1}) v {:.2} perna {:.2} caído {} fuga {}", b.tropa[i], b.x[i], b.y[i], b.vx[i].hypot(b.vy[i]), b.perna_ferida(i), b.postura[i], b.fuga[i]);
                    }
                }
            }
            if t == ate && args.iter().any(|a| a == "--bolas") {
                // Quem tem 12 ou mais companheiros em pé a até 1 m: amontoado. Por companhia.
                let mut por = std::collections::BTreeMap::new();
                let mut tot = 0;
                for i in (0..b.homens()).filter(|&i| b.postura[i] == 0) {
                    let n = (0..b.homens()).filter(|&j| b.postura[j] == 0 && (b.x[i] - b.x[j]).powi(2) + (b.y[i] - b.y[j]).powi(2) < 1.0).count();
                    if n > 7 {
                        tot += 1;
                        por.entry(b.companhia[i]).or_insert((0, i)).0 += 1;
                    }
                }
                println!("amontoados {tot}");
                let misto = (0..b.homens()).filter(|&i| b.tropa[i] == 3 && b.apto(i)).filter(|&i| (0..b.homens()).any(|j| b.tropa[j] == 1 && b.apto(j) && (b.x[i] - b.x[j]).hypot(b.y[i] - b.y[j]) < 1.2)).count();
                println!("triários com hastati a menos de 1,2 m: {misto}");
                for (c, (n, i)) in por.iter().filter(|(c, v)| **c != u16::MAX && v.0 > 8) {
                    let k = &b.companhias[*c as usize];
                    println!("  c {c} tropa {} n {n} em ({:.0},{:.0}) ref ({:.0},{:.0}) f ({:.1},{:.1}) giro {:.1} ordem {:?} fuga {} recuo {} alvo ({:.1},{:.1}) versoes {}", k.tropa, b.x[*i], b.y[*i], k.ox, k.oy, k.fx, k.fy, k.giro_resta, (k.ordem().v, k.ordem().filas, k.ordem().espaco), b.fuga[*i], b.recuo[*i], b.alvo_vx[*i], b.alvo_vy[*i], k.ordens.len());
                }
            }
            if t % 30 == 0 {
                let conta = |f: &dyn Fn(usize) -> bool| (0..b.homens()).filter(|&i| f(i)).count();
                let mut l = format!("punica t={t:4} ms/passo={:.1}", t0.elapsed().as_secs_f32() * 1000.0 / (t * sim::HZ as u64) as f32);
                for tropa in 1..=4u8 {
                    let da = |i: usize| b.tropa[i] == tropa;
                    let n = conta(&da).max(1);
                    let y = (0..b.homens()).filter(|&i| da(i) && b.apto(i)).map(|i| b.y[i]).sum::<f32>() / conta(&|i| da(i) && b.apto(i)).max(1) as f32;
                    let g = (0..b.homens()).filter(|&i| da(i)).map(|i| b.desgaste[i]).sum::<f32>() / n as f32;
                    l += &format!(
                        " | {} firmes {:.2} mortos {:.3} fuga {:.2} gasto {g:.2} y {y:.0}",
                        sim::cenario::nome(tropa),
                        conta(&|i| da(i) && b.apto(i)) as f32 / n as f32,
                        conta(&|i| da(i) && b.condicao[i] == sim::MORTO) as f32 / n as f32,
                        conta(&|i| da(i) && b.fuga[i] != 0) as f32 / n as f32
                    );
                }
                let abertas = b.companhias.iter().filter(|c| c.ordem().filas == 20).count();
                let max = |v: &[f32]| v.iter().fold(f32::MIN, |a, &x| a.max(x));
                let min = |v: &[f32]| v.iter().fold(f32::MAX, |a, &x| a.min(x));
                println!("{l} | fechadas {abertas} | campo {:.0} × {:.0} m", max(&b.x) - min(&b.x), max(&b.y) - min(&b.y));
            }
        }
        return;
    }
    if args.iter().any(|a| a == "--partida") {
        // A batalha do jogo (20 mil, 100 m entre as linhas), sem nenhuma ordem, até quebrar ou 90 min.
        let r = sim::medir_batalha(sim::Batalha::nova_a(20000, 1415, 100.0), 5400.0);
        println!(
            "partida 20 mil | vence={:?} quebra_s={:.0} | mortos {:?} (na fuga {:?}) firmes {:?} | fugindo -10s/0/+10s {:?}",
            r.vencedor, r.t_quebra, r.mortos, r.mortos_na_fuga, r.firmes, r.fuga_antes_na_depois
        );
        return;
    }

    if args.iter().any(|a| a == "--bateria" || a == "--animo") {
        type Caso = (&'static str, usize, usize, usize, usize, std::ops::RangeInclusive<u64>);
        let animo = args.iter().any(|a| a == "--animo");
        let casos: [Caso; 3] = if animo {
            [
                ("neutro 60x20 contra 60x20", 60, 20, 60, 20, 1..=6),
                ("fundo 60x40 contra raso 60x10", 60, 40, 60, 10, 1..=4),
                ("mesmo número: fundo 40x30 contra largo 120x10", 40, 30, 120, 10, 1..=4),
            ]
        } else {
            [
            ("neutro 100x30 contra 100x30", 100, 30, 100, 30, 1..=8),
            ("fundo 100x40 contra raso 100x10", 100, 40, 100, 10, 1..=4),
            ("mesmo número: fundo 50x40 contra largo 200x10", 50, 40, 200, 10, 1..=4),
            ]
        };
        // `--ate S` muda a duração máxima (240 s); `--sementes N` corta o número de sementes por caso.
        let numero = |nome: &str| args.iter().position(|a| a == nome).and_then(|i| args.get(i + 1)?.parse::<u64>().ok());
        let ate = numero("--ate").unwrap_or(if animo { 5400 } else { 240 }) as f32;
        let corte = numero("--sementes").unwrap_or(u64::MAX);
        for (nome, la, fa, lb, fb, sementes) in casos {
            for semente in sementes.filter(|&s| s <= corte) {
                let r = sim::medir_batalha(sim::Batalha::frente(la, fa, lb, fb, semente), ate);
                let v = match r.vencedor {
                    Some(0) => "azul",
                    Some(_) => "vermelho",
                    None => "ninguém quebrou",
                };
                println!(
                    "bateria [{nome}] semente={semente} vence={v} quebra_s={:.0} fim_s={:.0} | azul {}: mortos {} (na fuga {}; sufoc {} sangr {} golpe {}) firmes {} | vermelho {}: mortos {} (na fuga {}; sufoc {} sangr {} golpe {}) firmes {} | 50 primeiros a fugir espalhados {:.1} m numa frente de {:.0} m | fugindo -10s/0/+10s {:.2}/{:.2}/{:.2}",
                    r.t_quebra, r.segundos,
                    r.homens[0], r.mortos[0], r.mortos_na_fuga[0], r.motivos[0][0], r.motivos[0][1], r.motivos[0][2], r.firmes[0],
                    r.homens[1], r.mortos[1], r.mortos_na_fuga[1], r.motivos[1][0], r.motivos[1][1], r.motivos[1][2], r.firmes[1],
                    r.espalhamento_inicio, r.largura_frente,
                    r.fuga_antes_na_depois[0], r.fuga_antes_na_depois[1], r.fuga_antes_na_depois[2]
                );
            }
        }
        return;
    }

    if args.iter().any(|a| a == "--corredor") {
        // Corredor periódico 4 × 20 m, todos andando sem empurrar.
        for d in [0.5f32, 1.0, 1.5, 2.0, 3.0, 4.0, 5.0] {
            let (real, v) = sim::medir_corredor(d, 1415);
            println!("corredor densidade={real:.2} v_sim={v:.3} v_weidmann={:.3}", sim::weidmann(real));
        }
        return;
    }

    let v = |nome: &str, padrao: u64| -> u64 {
        args.iter()
            .position(|a| a == nome)
            .and_then(|i| args.get(i + 1))
            .map(|s| s.parse().expect("número"))
            .unwrap_or(padrao)
    };
    let homens = v("--homens", 20000) as usize;
    let passos = v("--passos", 300);
    let nucleos = v("--nucleos", maquina as u64) as usize;
    let semente = v("--semente", 1415);
    println!("{}", linha(homens, passos, nucleos, semente));
}

/// A cena padrão de 20 mil por 240 s: ms por passo (mediana / p95) em cada minuto, com a luta e os caídos.
fn luta(nucleos: usize) -> String {
    let (ms, digital, (caidos, desmaiados, mortos)) = sim::medir(20000, 240 * sim::HZ as u64, nucleos, 1415);
    let mut linha = format!("luta homens=20000 nucleos={nucleos}");
    for (k, minuto) in ms.chunks(60 * sim::HZ as usize).enumerate() {
        let mut v = minuto.to_vec();
        v.sort_by(|a, b| a.total_cmp(b));
        let p = |q: usize| v[(v.len() * q / 100).min(v.len() - 1)];
        linha += &format!(" min{}={:.2}/{:.2}", k + 1, p(50), p(95));
    }
    linha + &format!(" caidos={caidos} desmaiados={desmaiados} mortos={mortos} digital={digital:016x}")
}

fn escala(homens: usize, nucleos: usize) -> String {
    let (ms, partes, mem) = sim::medir_escala(homens, 300, nucleos);
    let mut v: Vec<f64> = ms.iter().skip(10).copied().collect();
    v.sort_by(|a, b| a.total_cmp(b));
    let p = |q: usize| v[(v.len() * q / 100).min(v.len() - 1)];
    format!(
        "escala homens={homens} nucleos={nucleos} ms_mediana={:.2} ms_p95={:.2} mente={:.2} corpo={:.2} combate={:.2} memoria_estimada_MB={:.1}",
        p(50), p(95), partes[0], partes[1], partes[2], mem as f64 / 1e6
    )
}

fn linha(homens: usize, passos: u64, nucleos: usize, semente: u64) -> String {
    let (ms, digital, (caidos, desmaiados, mortos)) = sim::medir(homens, passos, nucleos, semente);
    // Os 10 primeiros passos ficam de fora: incluem alocação de memória.
    let mut v: Vec<f64> = ms.iter().skip(10).copied().collect();
    v.sort_by(|a, b| a.total_cmp(b));
    let p = |q: usize| v[(v.len() * q / 100).min(v.len() - 1)];
    format!(
        "homens={homens} passos={passos} nucleos={nucleos} ms_mediana={:.2} ms_p95={:.2} ms_max={:.2} caidos={caidos} desmaiados={desmaiados} mortos={mortos} digital={digital:016x}",
        p(50),
        p(95),
        v[v.len() - 1]
    )
}
