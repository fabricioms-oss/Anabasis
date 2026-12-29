// Texto e fundos do painel, em pixels da tela. Código 0: retângulo cheio; 32 a 255: letra do atlas
// (Latin-1, 16 colunas, células de 18 x 36).

@group(0) @binding(0) var<uniform> tela: vec4<f32>;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var filtro: sampler;

struct Saida {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) codigo: u32,
    @location(2) cor: vec4<f32>,
};

@vertex
fn vs(
    @builtin(vertex_index) vi: u32,
    @location(0) pos: vec2<f32>,
    @location(1) tamanho: vec2<f32>,
    @location(2) cor: vec4<f32>,
    @location(3) codigo: u32,
) -> Saida {
    var cantos = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0), vec2<f32>(0.0, 1.0),
    );
    let c = cantos[vi];
    let p = (pos + c * tamanho) / tela.xy;
    let k = max(codigo, 32u) - 32u;
    var o: Saida;
    o.pos = vec4<f32>(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0);
    o.uv = (vec2<f32>(f32(k % 16u), f32(k / 16u)) + c) / vec2<f32>(16.0, 14.0);
    o.codigo = codigo;
    o.cor = cor;
    return o;
}

@fragment
fn fs(i: Saida) -> @location(0) vec4<f32> {
    let a = textureSample(atlas, filtro, i.uv).r;
    if (i.codigo == 0u) {
        return i.cor;
    }
    return vec4<f32>(i.cor.rgb, i.cor.a * a);
}
