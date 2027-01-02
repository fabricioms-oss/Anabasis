// Cada homem é um quadrado orientado pela direção dele; o desenho sai de distâncias (SDF).
// Em pé: ombros (elipse) e cabeça. Caído: corpo deitado (cápsula) e cabeça.
// De longe, abaixo de 6 px por metro, vira um ponto cheio de pelo menos 1,5 px.

struct Camera {
    centro: vec2<f32>,
    tela: vec2<f32>,
    escala: f32, // pixels por metro
    modo: u32,   // 0 lado e condição, 1 pressão no peito, 2 medo, 3 sangue perdido
    _p0: u32,
    _p1: u32,
};

@group(0) @binding(0) var<uniform> cam: Camera;

struct Saida {
    @builtin(position) pos: vec4<f32>,
    @location(0) local: vec2<f32>,
    @location(1) @interpolate(flat) estado: u32,
    @location(2) carga: f32,
    @location(3) medo: f32,
    @location(4) sangue: f32,
    /// Fase do passo, avanço da arma (-1: em descanso), giro da cabeça, perna ferida.
    @location(5) @interpolate(flat) aux: vec4<f32>,
};

@vertex
fn vs(
    @builtin(vertex_index) vi: u32,
    @location(0) p: vec2<f32>,
    @location(1) d: vec2<f32>,
    @location(2) estado: u32,
    @location(3) carga: f32,
    @location(4) medo: f32,
    @location(5) sangue: f32,
    @location(6) aux: vec4<f32>,
) -> Saida {
    var cantos = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0),
    );
    let c = cantos[vi];
    let caido = ((estado >> 2u) & 1u) == 1u;
    var meia = vec2<f32>(0.30, 0.30);
    if (caido) {
        meia = vec2<f32>(0.95, 0.25);
    }
    // General e mensageiro são pontos maiores de longe, para se achar na tela.
    var menor = select(0.75, 3.0, ((estado >> 8u) & 3u) >= 2u);
    if (((estado >> 11u) & 1u) == 1u) {
        menor = 2.5;
    }
    var m = max(meia, vec2<f32>(menor / cam.escala));
    let marca = ((estado >> 28u) & 1u) == 1u;
    if (marca) {
        m = aux.xy;
    }
    // x local: para a frente (ou dos pés à cabeça); y local: para a direita.
    var local = c * m;
    if (cam.escala >= 6.0 && !marca) {
        // De perto cabe a arma: a lança passa 2 m à frente e 0,8 m atrás.
        if (caido) {
            local = c * vec2<f32>(0.95, 0.95);
        } else if (((estado >> 13u) & 7u) == 1u || ((estado >> 13u) & 7u) == 2u) {
            local = vec2<f32>(0.45, 0.0) + c * vec2<f32>(0.90, 0.75);
        } else {
            local = vec2<f32>(0.60, 0.0) + c * vec2<f32>(1.45, 0.75);
        }
    }
    let direita = vec2<f32>(d.y, -d.x);
    let mundo = p + d * local.x + direita * local.y;
    let ndc = (mundo - cam.centro) * cam.escala * 2.0 / cam.tela;
    var o: Saida;
    o.pos = vec4<f32>(ndc, 0.0, 1.0);
    o.local = local;
    o.estado = estado;
    o.carga = carga;
    o.medo = medo;
    o.sangue = sangue;
    o.aux = aux;
    return o;
}

fn sd_elipse(p: vec2<f32>, r: vec2<f32>) -> f32 {
    return (length(p / r) - 1.0) * min(r.x, r.y);
}

@fragment
fn fs(i: Saida) -> @location(0) vec4<f32> {
    if (((i.estado >> 28u) & 1u) == 1u) {
        // Marca no chão do lugar que um bloco vai ocupar: contorno; o miolo só quando ele já está a caminho.
        let longe = cam.escala < 1.5;
        let borda = min(i.aux.x - abs(i.local.x), i.aux.y - abs(i.local.y)) * cam.escala;
        let miolo = select(0.0, mix(0.25, 0.10, clamp((cam.escala - 3.0) / 3.0, 0.0, 1.0)), ((i.estado >> 29u) & 1u) == 1u);
        let a = select(miolo, 0.85, borda < select(2.0, 1.0, longe));
        return vec4<f32>(vec3<f32>(0.93, 0.92, 0.88) * vec3<f32>(0.93, 0.92, 0.88), a);
    }
    let lado = i.estado & 3u;
    let tropa = (i.estado >> 13u) & 7u;
    let caido = ((i.estado >> 2u) & 1u) == 1u;
    let condicao = (i.estado >> 3u) & 3u;
    let fugindo = ((i.estado >> 5u) & 1u) == 1u;
    let ferido = ((i.estado >> 6u) & 1u) == 1u;
    let recuando = ((i.estado >> 7u) & 1u) == 1u;
    let posto = (i.estado >> 8u) & 3u;
    let escolhida = ((i.estado >> 10u) & 1u) == 1u;

    // Cada linha romana tem o seu azul, do mais claro (à frente) ao mais escuro (atrás).
    var azul = vec3<f32>(0.20, 0.50, 1.00);
    if (tropa == 1u) {
        azul = vec3<f32>(0.50, 0.85, 1.00);
    } else if (tropa == 3u) {
        azul = vec3<f32>(0.06, 0.20, 0.58);
    }
    var cor = select(azul, vec3<f32>(0.92, 0.34, 0.26), lado == 1u);
    if (caido) {
        cor = cor * 0.55;
    }
    if (condicao == 1u) {
        cor = mix(cor, vec3<f32>(1.0, 1.0, 1.0), 0.55);
    }
    if (condicao == 2u) {
        cor = vec3<f32>(0.10, 0.09, 0.09) + cor * 0.15;
    }
    if (ferido && condicao != 2u) {
        cor = mix(cor, vec3<f32>(0.55, 0.0, 0.0), 0.45);
    }
    if (recuando && !caido) {
        cor = mix(cor, vec3<f32>(0.85, 0.85, 0.85), 0.35);
    }
    if (fugindo) {
        cor = mix(cor, vec3<f32>(1.0, 0.88, 0.2), 0.7);
    }
    if (escolhida && !fugindo) {
        cor = mix(cor, vec3<f32>(0.3, 1.0, 0.45), 0.70);
    }
    if (((i.estado >> 11u) & 1u) == 1u) {
        cor = select(vec3<f32>(0.03, 0.03, 0.04), vec3<f32>(0.30, 0.0, 0.03), lado == 1u);
    }
    if (posto == 1u || ((i.estado >> 12u) & 1u) == 1u) {
        cor = mix(cor, vec3<f32>(1.0, 1.0, 1.0), 0.55);
    } else if (posto == 2u) {
        cor = mix(cor, vec3<f32>(1.0, 1.0, 1.0), 0.85);
    } else if (posto == 3u) {
        cor = vec3<f32>(1.0, 1.0, 0.55);
    }
    if (cam.modo == 2u) {
        // Medo: azul calmo, amarelo a meio, vermelho no pânico.
        let m = clamp(i.medo, 0.0, 1.0);
        cor = mix(mix(vec3<f32>(0.15, 0.25, 0.45), vec3<f32>(1.0, 0.85, 0.1), clamp(m * 2.0, 0.0, 1.0)),
                  vec3<f32>(1.0, 0.1, 0.05), clamp(m * 2.0 - 1.0, 0.0, 1.0));
    }
    if (cam.modo == 1u) {
        // Pressão no peito: escuro até 0, amarelo até 1,5 kN, vermelho até 3 kN, branco acima de 6 kN.
        let t = clamp(i.carga / 3000.0, 0.0, 1.0);
        let morno = mix(vec3<f32>(0.18, 0.18, 0.24), vec3<f32>(1.0, 0.85, 0.10), clamp(t * 2.0, 0.0, 1.0));
        cor = mix(morno, vec3<f32>(1.0, 0.12, 0.05), clamp(t * 2.0 - 1.0, 0.0, 1.0));
        if (i.carga > 6000.0) {
            cor = vec3<f32>(1.0, 1.0, 1.0);
        }
    }

    if (cam.modo == 3u) {
        // Sangue perdido: cinza sem perda, vermelho-escuro em 50% (morte).
        let t = clamp(i.sangue / 0.5, 0.0, 1.0);
        cor = mix(vec3<f32>(0.25, 0.25, 0.25), vec3<f32>(0.75, 0.0, 0.0), t);
    }

    if (cam.escala < 6.0) {
        return vec4<f32>(cor * cor, 1.0);
    }

    let p = i.local;
    let px = 1.0 / cam.escala;
    let romano = tropa >= 1u && tropa <= 3u;
    let espada = tropa == 1u || tropa == 2u;
    let morto = condicao == 2u;
    // A meia distância a cor do lado manda; de perto, o linho aparece.
    let tinge = mix(0.95, 0.5, clamp((cam.escala - 12.0) / 30.0, 0.0, 1.0));
    var lado_cor = select(azul * 0.75, vec3<f32>(0.70, 0.16, 0.12), lado == 1u);
    if (escolhida) {
        lado_cor = vec3<f32>(0.15, 0.85, 0.30);
    }
    let sombra = select(1.0, 0.5, morto);
    // Variação própria de cada homem, de -1 a 1: tom do linho, abertura do braço, ângulo da arma e do escudo.
    let varia = f32((i.estado >> 20u) & 255u) / 127.5 - 1.0;
    let varia2 = fract(varia * 7.3) * 2.0 - 1.0;
    // Linho tingido pela cor de lado e estado; nos modos de leitura, a cor do modo inteira.
    var tunica = select(mix(vec3<f32>(0.72, 0.66, 0.54), cor, tinge), cor, cam.modo != 0u);
    tunica = tunica * (1.0 + 0.14 * varia);
    if (morto) {
        tunica = mix(tunica, lado_cor, 0.3) * 0.6;
    }
    let pele = vec3<f32>(0.62, 0.43, 0.31) * sombra;
    let bronze = vec3<f32>(0.76, 0.60, 0.30) * sombra;
    let ferro = vec3<f32>(0.72, 0.74, 0.78) * sombra;
    let madeira = vec3<f32>(0.36, 0.25, 0.14) * sombra;
    var f = vec4<f32>(0.0);

    if (caido) {
        // Deitado: pernas que puxam quando rasteja, escudo largado ao lado.
        let puxa = 0.10 * sin(i.aux.x);
        if (romano) {
            f = sobre(f, sd_caixa(p - vec2<f32>(0.05, -0.52), vec2<f32>(0.56, 0.32), 0.10), lado_cor * 0.8 * sombra, px);
            f = sobre(f, sd_caixa(p - vec2<f32>(0.05, -0.52), vec2<f32>(0.16, 0.06), 0.04), bronze * 0.8, px);
        } else {
            f = sobre(f, length(p - vec2<f32>(0.05, -0.50)) - 0.42, lado_cor * 0.8 * sombra, px);
            f = sobre(f, length(p - vec2<f32>(0.05, -0.50)) - 0.08, bronze * 0.8, px);
        }
        f = sobre(f, sd_segmento(p, vec2<f32>(-0.10, 0.09), vec2<f32>(-0.82 + puxa, 0.15), 0.07), pele, px);
        f = sobre(f, sd_segmento(p, vec2<f32>(-0.10, -0.09), vec2<f32>(-0.82 - puxa, -0.13), 0.07), pele, px);
        f = sobre(f, sd_segmento(p, vec2<f32>(0.45, 0.18), vec2<f32>(0.62 - puxa, 0.42), 0.05), pele, px);
        f = sobre(f, sd_segmento(p, vec2<f32>(-0.10, 0.0), vec2<f32>(0.42, 0.0), 0.19), tunica, px);
        f = sobre(f, length(p - vec2<f32>(0.76, 0.0)) - 0.11, bronze, px);
    } else {
        // Sombra no chão.
        f = vec4<f32>(0.0, 0.0, 0.0, 0.35 * clamp(1.0 - length(p) / 0.42, 0.0, 1.0));
        let passo = 0.24 * sin(i.aux.x);
        // Perna ferida: positivo a esquerda, negativo a direita. Ela dá o passo curto e fica arrastada atrás.
        let esq = max(i.aux.w, 0.0);
        let dir = max(-i.aux.w, 0.0);
        f = sobre(f, sd_elipse(p - vec2<f32>(passo * (1.0 - dir) - 0.12 * dir, 0.10), vec2<f32>(0.14, 0.055)), madeira, px);
        f = sobre(f, sd_elipse(p - vec2<f32>(-passo * (1.0 - esq) - 0.12 * esq, -0.10), vec2<f32>(0.14, 0.055)), madeira, px);
        let pronto = i.aux.y >= 0.0;
        let golpe = max(i.aux.y, 0.0);
        let mao = vec2<f32>(0.22 + 0.42 * golpe, 0.27 + 0.05 * varia2 - 0.10 * golpe);
        let abre = 0.16 * varia * (1.0 - golpe);
        // Braço da arma e arma. Longe da luta a lança fica em pé: de cima, só a ponta.
        f = sobre(f, sd_segmento(p, vec2<f32>(0.0, 0.21), mao, 0.055), pele, px);
        if (espada) {
            if (pronto) {
                f = sobre(f, sd_segmento(p, mao, mao + vec2<f32>(0.62, -0.04 + 0.62 * abre * 2.0), 0.024), ferro, px);
            }
        } else if (pronto) {
            f = sobre(f, sd_segmento(p, mao - vec2<f32>(0.95, 0.95 * abre), mao + vec2<f32>(1.22, 1.22 * abre), 0.018), madeira, px);
            f = sobre(f, sd_segmento(p, mao + vec2<f32>(1.12, 1.12 * abre), mao + vec2<f32>(1.32, 1.32 * abre), 0.028), ferro, px);
        } else {
            f = sobre(f, length(p - mao) - 0.035, ferro, px);
        }
        // Tronco, com sangue se ferido.
        f = sobre(f, sd_elipse(p, vec2<f32>(0.15, 0.25)), tunica, px);
        if (romano || tropa == 4u) {
            f = sobre(f, sd_elipse(p, vec2<f32>(0.11, 0.15)), mix(tunica, ferro * 0.7, 1.05 - tinge), px);
        }
        if (ferido) {
            // Na região da pior ferida: cabeça, tronco, braço direito, esquerdo, perna direita, esquerda.
            var onde = array<vec2<f32>, 6>(vec2<f32>(0.10, 0.05), vec2<f32>(0.08, 0.0), vec2<f32>(0.03, 0.22),
                vec2<f32>(0.03, -0.22), vec2<f32>(0.17, 0.10), vec2<f32>(0.17, -0.10));
            f = sobre(f, sd_elipse(p - onde[min((i.estado >> 16u) & 15u, 5u)], vec2<f32>(0.06, 0.07)), vec3<f32>(0.42, 0.02, 0.02), px);
        }
        // Escudo no braço esquerdo, visto de cima: o scutum é largo e curvo, o redondo é um arco mais aberto.
        let e0 = p - vec2<f32>(0.30, -0.10);
        let e = vec2<f32>(e0.x + e0.y * 0.22 * varia2, e0.y - e0.x * 0.22 * varia2);
        if (romano) {
            let arco = abs(length(e - vec2<f32>(-0.42, 0.0)) - 0.45) - 0.032;
            f = sobre(f, max(arco, max(abs(e.y) - 0.37, -0.25 - e.x)), lado_cor, px);
            f = sobre(f, length(e - vec2<f32>(0.06, 0.0)) - 0.055, bronze, px);
        } else {
            let arco = abs(length(e - vec2<f32>(-0.75, 0.0)) - 0.80) - 0.032;
            f = sobre(f, max(arco, max(abs(e.y) - 0.45, -0.25 - e.x)), lado_cor, px);
            f = sobre(f, length(e - vec2<f32>(0.07, 0.0)) - 0.05, bronze, px);
        }
        // Cabeça virada para onde olha; penas do elmo romano.
        let c = cos(i.aux.z);
        let s = sin(i.aux.z);
        let q0 = p - vec2<f32>(0.04, 0.0);
        let q = vec2<f32>(q0.x * c - q0.y * s, q0.x * s + q0.y * c);
        f = sobre(f, sd_elipse(q - vec2<f32>(0.10, 0.0), vec2<f32>(0.055, 0.05)), pele, px);
        f = sobre(f, sd_elipse(q, vec2<f32>(0.115, 0.095)), bronze, px);
        if (romano) {
            f = sobre(f, sd_segmento(q, vec2<f32>(-0.08, 0.0), vec2<f32>(0.05, 0.0), 0.022), select(vec3<f32>(0.12, 0.08, 0.10), vec3<f32>(0.92, 0.92, 0.90), posto == 1u), px);
        }
        if (((i.estado >> 11u) & 1u) == 1u) {
            f = sobre(f, sd_caixa(p - vec2<f32>(0.0, 0.42), vec2<f32>(0.05, 0.30), 0.01), vec3<f32>(0.85, 0.70, 0.20), px);
        }
    }
    if (f.a <= 0.01) {
        discard;
    }
    let final_cor = f.rgb / f.a;
    // As cores foram escolhidas para o olho; a tela espera luz linear.
    return vec4<f32>(final_cor * final_cor, f.a);
}

/// Põe uma forma por cima do que já foi desenhado (cor pré-multiplicada).
fn sobre(f: vec4<f32>, d: f32, cor: vec3<f32>, px: f32) -> vec4<f32> {
    let a = clamp(0.5 - d / px, 0.0, 1.0);
    return vec4<f32>(cor * a, a) + f * (1.0 - a);
}

fn sd_segmento(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let pa = p - a;
    let ba = b - a;
    return length(pa - ba * clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0)) - r;
}

fn sd_caixa(p: vec2<f32>, meio: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - meio + vec2<f32>(r);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}
