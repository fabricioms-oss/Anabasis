//! Painel de texto desenhado na janela (Windows). No navegador o painel é a página.
//! Atlas `fonte.bin`: DejaVu Sans Mono, Latin-1, 8 bits, 16 × 14 células de 18 × 36 px, desenhadas
//! pela metade (9 × 18 px) vezes a escala do monitor.

pub const LETRA_L: f32 = 9.0;
pub const LETRA_A: f32 = 18.0;
const ATLAS: (u32, u32) = (16 * 18, 14 * 36);

/// Um retângulo ou uma letra, em pixels da tela.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Letra {
    pos: [f32; 2],
    tamanho: [f32; 2],
    cor: [f32; 4],
    codigo: u32,
}

#[derive(Clone, Copy)]
pub enum Canto {
    CimaEsquerda,
    BaixoEsquerda,
    BaixoDireita,
}

/// Junta à lista `saida` um bloco de linhas com fundo escuro, encostado num canto da tela.
pub fn bloco(saida: &mut Vec<Letra>, linhas: &[String], canto: Canto, tela: (f32, f32), escala: f32) {
    if linhas.is_empty() {
        return;
    }
    let (l, a, m) = (LETRA_L * escala, LETRA_A * escala, 8.0 * escala);
    let colunas = linhas.iter().map(|t| t.chars().count()).max().unwrap_or(0) as f32;
    let (w, h) = (colunas * l + 2.0 * m, linhas.len() as f32 * a + 2.0 * m);
    let (x, y) = match canto {
        Canto::CimaEsquerda => (m, m),
        Canto::BaixoEsquerda => (m, tela.1 - h - m),
        Canto::BaixoDireita => (tela.0 - w - m, tela.1 - h - m),
    };
    let (x, y) = (x.round(), y.round());
    saida.push(Letra { pos: [x, y], tamanho: [w, h], cor: [0.0, 0.0, 0.0, 0.72], codigo: 0 });
    for (n, linha) in linhas.iter().enumerate() {
        for (k, c) in linha.chars().enumerate().filter(|&(_, c)| c != ' ') {
            // Fora do Latin-1 não há desenho: vira interrogação.
            let codigo = if (33..256).contains(&(c as u32)) { c as u32 } else { '?' as u32 };
            saida.push(Letra {
                pos: [x + m + k as f32 * l, y + m + n as f32 * a],
                tamanho: [l, a],
                cor: [0.93, 0.92, 0.88, 1.0],
                codigo,
            });
        }
    }
}

pub struct Painel {
    pipeline: wgpu::RenderPipeline,
    tela: wgpu::Buffer,
    grupo: wgpu::BindGroup,
    letras: wgpu::Buffer,
    capacidade: usize,
    n: u32,
}

impl Painel {
    pub fn novo(device: &wgpu::Device, queue: &wgpu::Queue, formato: wgpu::TextureFormat) -> Painel {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("texto"),
            source: wgpu::ShaderSource::Wgsl(include_str!("texto.wgsl").into()),
        });
        let tela = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("tela do painel"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let tamanho = wgpu::Extent3d { width: ATLAS.0, height: ATLAS.1, depth_or_array_layers: 1 };
        let atlas = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("letras"),
            size: tamanho,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        queue.write_texture(
            atlas.as_image_copy(),
            include_bytes!("fonte.bin"),
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(ATLAS.0), rows_per_image: None },
            tamanho,
        );
        let vista = atlas.create_view(&wgpu::TextureViewDescriptor::default());
        let filtro = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let atributos = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Uint32];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("painel"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Letra>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &atributos,
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: formato,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let grupo = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: tela.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&vista) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&filtro) },
            ],
        });
        let capacidade = 4096;
        Painel { pipeline, tela, grupo, letras: criar(device, capacidade), capacidade, n: 0 }
    }

    pub fn preparar(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, letras: &[Letra], tela: [f32; 2]) {
        if letras.len() > self.capacidade {
            self.capacidade = letras.len();
            self.letras = criar(device, self.capacidade);
        }
        self.n = letras.len() as u32;
        queue.write_buffer(&self.tela, 0, bytemuck::cast_slice(&[tela[0], tela[1], 0.0, 0.0]));
        queue.write_buffer(&self.letras, 0, bytemuck::cast_slice(letras));
    }

    pub fn desenhar(&self, passe: &mut wgpu::RenderPass) {
        if self.n > 0 {
            passe.set_pipeline(&self.pipeline);
            passe.set_bind_group(0, &self.grupo, &[]);
            passe.set_vertex_buffer(0, self.letras.slice(..));
            passe.draw(0..6, 0..self.n);
        }
    }
}

fn criar(device: &wgpu::Device, n: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("letras do painel"),
        size: (n * std::mem::size_of::<Letra>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
