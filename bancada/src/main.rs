//! Bancada: roda a batalha sem tela e imprime uma linha por medição.
//!
//! Sem argumentos (duplo clique no Windows): confere o determinismo e mede 20 mil homens
//! com 1, 4 e todos os núcleos, depois espera Enter.
//! Com argumentos: `bancada --homens 20000 --passos 300 --nucleos 4 --semente 1415`.
//! `bancada --coluna`: coluna de 1 a 50 fileiras empurrando contra uma parede.
//! `bancada --corredor`: velocidade × densidade num corredor, comparada com Weidmann.
//! `bancada --mente`: cena padrão com e sem mente, contágio do medo e cansaço.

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
