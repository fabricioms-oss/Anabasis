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
    let m = max(meia, vec2<f32>(menor / cam.escala));
    // x local: para a frente (ou dos pés à cabeça); y local: para a direita.
    let local = c * m;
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
    return o;
}

fn sd_elipse(p: vec2<f32>, r: vec2<f32>) -> f32 {
    return (length(p / r) - 1.0) * min(r.x, r.y);
}

fn sd_capsula(p: vec2<f32>, meio: f32, r: f32) -> f32 {
    let q = vec2<f32>(p.x - clamp(p.x, -meio, meio), p.y);
    return length(q) - r;
}

@fragment
fn fs(i: Saida) -> @location(0) vec4<f32> {
    let lado = i.estado & 3u;
    let caido = ((i.estado >> 2u) & 1u) == 1u;
    let condicao = (i.estado >> 3u) & 3u;
    let fugindo = ((i.estado >> 5u) & 1u) == 1u;
    let ferido = ((i.estado >> 6u) & 1u) == 1u;
    let recuando = ((i.estado >> 7u) & 1u) == 1u;
    let posto = (i.estado >> 8u) & 3u;
    let escolhida = ((i.estado >> 10u) & 1u) == 1u;

    var cor = select(vec3<f32>(0.32, 0.52, 0.95), vec3<f32>(0.92, 0.34, 0.26), lado == 1u);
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
    if (escolhida) {
        cor = mix(cor, vec3<f32>(0.3, 1.0, 0.45), 0.45);
    }
    if (((i.estado >> 11u) & 1u) == 1u) {
        cor = select(vec3<f32>(0.02, 0.05, 0.35), vec3<f32>(0.30, 0.0, 0.03), lado == 1u);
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
        return vec4<f32>(cor, 1.0);
    }

    let p = i.local;
    var d: f32;
    var cabeca: f32;
    if (caido) {
        cabeca = length(p - vec2<f32>(0.78, 0.0)) - 0.11;
        d = min(sd_capsula(p, 0.70, 0.16), cabeca);
    } else {
        cabeca = length(p - vec2<f32>(0.04, 0.0)) - 0.10;
        d = min(sd_elipse(p, vec2<f32>(0.13, 0.23)), cabeca);
    }
    let px = 1.0 / cam.escala;
    let alfa = clamp(0.5 - d / px, 0.0, 1.0);
    if (alfa <= 0.0) {
        discard;
    }
    if (cabeca < 0.0) {
        cor = cor * 1.25 + vec3<f32>(0.05, 0.05, 0.05);
    }
    return vec4<f32>(cor, alfa);
}
