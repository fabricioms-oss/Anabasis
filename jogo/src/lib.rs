//! Jogo: a batalha vista de cima, no Windows (`anabasis.exe`) e no navegador (WebGPU).
//!
//! 1e: 20 mil homens da cena padrão, cada um desenhado como silhueta plana provisória (ombros e
//! cabeça em pé, corpo deitado quando caído). Cor por lado; desmaiado claro; morto escuro.
//! Roda do mouse: zoom contínuo em volta do cursor. Arrastar: mover. P: pressão no peito. M: medo.
//! S: sangue perdido. R: recomeçar.
//! O tempo nunca para: não há pausa.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use web_time::Instant;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy, OwnedDisplayHandle};
use winit::keyboard::Key;
use winit::window::{Window, WindowId};

const VERSAO: &str = match option_env!("ANABASIS_VERSAO") {
    Some(v) => v,
    None => "local",
};
mod texto;

const HOMENS: usize = 20000;
const SEMENTE: u64 = 1415;
/// Distância entre as linhas no começo da partida, m: cerca de 40 s até o choque, para dar ordens.
const VAO: f32 = 100.0;

/// Dados de um homem para a placa de vídeo (48 bytes).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Inst {
    pos: [f32; 2],
    dir: [f32; 2],
    /// bits 0-1 lado, bit 2 caído, bits 3-4 condição, bit 5 fugindo, bit 6 ferido, bit 7 recuando,
    /// bits 8-9 posto (0 soldado, 1 capitão ou segundo, 2 general, 3 mensageiro), bit 10 companhia
    /// escolhida, bit 11 estandarte, bit 12 corneteiro,
    /// bits 13-15 tropa (`sim::cenario`), bits 16-19 região da pior ferida, bits 20-27 variação do homem.
    estado: u32,
    carga: f32,
    medo: f32,
    /// Fração do sangue perdida.
    sangue: f32,
    /// Fase do passo, avanço da arma (-1: em descanso), giro da cabeça, perna ferida.
    aux: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Camera {
    centro: [f32; 2],
    tela: [f32; 2],
    escala: f32,
    modo: u32,
    _p: [u32; 2],
}

struct Gpu {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    placa: String,
    pipeline: wgpu::RenderPipeline,
    uniforme: wgpu::Buffer,
    grupo: wgpu::BindGroup,
    instancias: wgpu::Buffer,
    capacidade: usize,
    painel: texto::Painel,
}

impl Gpu {
    async fn nova(janela: Arc<Window>, tela: OwnedDisplayHandle) -> Result<Gpu, String> {
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle(Box::new(tela)));
        let surface = instance.create_surface(janela.clone()).map_err(|e| format!("superfície: {e}"))?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
                apply_limit_buckets: false,
            })
            .await
            .map_err(|e| format!("placa de vídeo: {e}"))?;
        let info = adapter.get_info();
        let placa = format!("{} ({:?})", info.name, info.backend);
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .map_err(|e| format!("dispositivo: {e}"))?;
        let caps = surface.get_capabilities(&adapter);
        let tamanho = janela.inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: caps.formats[0],
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: tamanho.width.max(1),
            height: tamanho.height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("desenho"),
            source: wgpu::ShaderSource::Wgsl(include_str!("desenho.wgsl").into()),
        });
        let uniforme = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("camera"),
            size: std::mem::size_of::<Camera>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout_grupo = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let grupo = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &layout_grupo,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniforme.as_entire_binding() }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout_grupo)],
            immediate_size: 0,
        });
        let atributos = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Uint32, 3 => Float32, 4 => Float32, 5 => Float32, 6 => Float32x4];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("homens"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Inst>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &atributos,
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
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
        let capacidade = HOMENS;
        let instancias = criar_instancias(&device, capacidade);
        let painel = texto::Painel::novo(&device, &queue, config.format);
        Ok(Gpu { surface, device, queue, config, placa, pipeline, uniforme, grupo, instancias, capacidade, painel })
    }

    fn redimensionar(&mut self, largura: u32, altura: u32) {
        if largura > 0 && altura > 0 {
            self.config.width = largura;
            self.config.height = altura;
            self.surface.configure(&self.device, &self.config);
        }
    }

    /// Devolve quanto esperou pela tela, ms.
    fn desenhar(&mut self, cam: &Camera, inst: &[Inst], letras: &[texto::Letra]) -> f32 {
        self.painel.preparar(&self.device, &self.queue, letras, cam.tela);
        if inst.len() > self.capacidade {
            self.capacidade = inst.len();
            self.instancias = criar_instancias(&self.device, self.capacidade);
        }
        self.queue.write_buffer(&self.uniforme, 0, bytemuck::bytes_of(cam));
        self.queue.write_buffer(&self.instancias, 0, bytemuck::cast_slice(inst));
        let t = Instant::now();
        let textura = self.surface.get_current_texture();
        let espera = t.elapsed().as_secs_f32() * 1000.0;
        let quadro = match textura {
            wgpu::CurrentSurfaceTexture::Success(q) => q,
            wgpu::CurrentSurfaceTexture::Suboptimal(q) => {
                self.surface.configure(&self.device, &self.config);
                q
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.config);
                return espera;
            }
            _ => return espera,
        };
        let vista = quadro.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut cmd = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        {
            let mut passe = cmd.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &vista,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.11, g: 0.13, b: 0.08, a: 1.0 }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            passe.set_pipeline(&self.pipeline);
            passe.set_bind_group(0, &self.grupo, &[]);
            passe.set_vertex_buffer(0, self.instancias.slice(..));
            passe.draw(0..6, 0..inst.len() as u32);
            self.painel.desenhar(&mut passe);
        }
        self.queue.submit([cmd.finish()]);
        self.queue.present(quadro);
        espera
    }
}

fn criar_instancias(device: &wgpu::Device, n: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("homens"),
        size: (n.max(1) * std::mem::size_of::<Inst>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

type Pronta = Result<Gpu, String>;
/// No navegador a placa abre de forma assíncrona: o resultado espera aqui e um aviso vazio acorda o laço.
type Espera = Rc<RefCell<Option<Pronta>>>;

struct App {
    janela: Option<Arc<Window>>,
    gpu: Option<Gpu>,
    #[allow(dead_code)]
    proxy: EventLoopProxy<()>,
    espera: Espera,
    batalha: sim::Batalha,
    acumulado: f32,
    ultimo: Instant,
    tempo_sim: f32,
    tempo_real: f32,
    centro: [f32; 2],
    escala: f32,
    ajustada: bool,
    cursor: (f32, f32),
    arrastando: bool,
    modo: u32,
    ms_passo: f32,
    ms_quadro: f32,
    /// Quadros por segundo (média móvel).
    qps: f32,
    /// Últimos 300 quadros: tempo total e as partes dele, ms (ver `PARTES`).
    quadros: Vec<[f32; 5]>,
    partes: [f32; 4],
    quadro_i: usize,
    hud_em: Instant,
    inst: Vec<Inst>,
    /// Fase do passo de cada homem, pela distância que ele andou de fato, e onde estava.
    fase: Vec<f32>,
    antes: Vec<[f32; 2]>,
    /// 2e: companhia escolhida (do lado azul, o do jogador), velocidade do tempo, onde o botão foi
    /// apertado (para separar clique de arrasto), último retorno de ordem e avisos já mostrados.
    selecionada: Option<usize>,
    /// A escolha vale para a linha de batalha inteira (duplo clique) e quando foi o último clique.
    linha_toda: bool,
    clicou_em: Instant,
    velocidade: u32,
    apertou_em: (f32, f32),
    retorno: String,
    retorno_em: Instant,
    avisos_vistos: usize,
    /// Painel desenhado na janela (só no Windows) e se a ajuda está aberta (H).
    semente: u64,
    letras: Vec<texto::Letra>,
    marca: Vec<u8>,
    ajuda: bool,
}

impl App {
    fn nova(proxy: EventLoopProxy<()>) -> App {
        App {
            janela: None,
            gpu: None,
            proxy,
            espera: Rc::new(RefCell::new(None)),
            batalha: partida(SEMENTE),
            acumulado: 0.0,
            ultimo: Instant::now(),
            tempo_sim: 0.0,
            tempo_real: 0.0,
            centro: [0.0, 0.0],
            escala: 6.0,
            ajustada: false,
            cursor: (0.0, 0.0),
            arrastando: false,
            modo: 0,
            ms_passo: 0.0,
            ms_quadro: 0.0,
            qps: 0.0,
            quadros: Vec::with_capacity(300),
            partes: [0.0; 4],
            quadro_i: 0,
            hud_em: Instant::now(),
            inst: Vec::with_capacity(HOMENS),
            fase: Vec::new(),
            antes: Vec::new(),
            selecionada: None,
            linha_toda: false,
            clicou_em: Instant::now(),
            velocidade: 1,
            apertou_em: (0.0, 0.0),
            retorno: String::new(),
            retorno_em: Instant::now(),
            avisos_vistos: 0,
            semente: SEMENTE,
            letras: Vec::new(),
            marca: Vec::new(),
            ajuda: false,
        }
    }

    /// Companhias que recebem a próxima ordem: a escolhida, ou a linha de batalha inteira dela.
    fn escolhidas(&self) -> Vec<usize> {
        let Some(c) = self.selecionada else { return Vec::new() };
        if !self.linha_toda {
            return vec![c];
        }
        let cs = &self.batalha.companhias;
        (0..cs.len()).filter(|&k| cs[k].lado == 0 && cs[k].tropa == cs[c].tropa).collect()
    }

    /// Nome da companhia para o painel: tropa e número, ou a linha inteira.
    fn nome_da_escolha(&self, c: usize) -> String {
        let tropa = sim::cenario::nome(self.batalha.companhias[c].tropa);
        if self.linha_toda {
            format!("linha dos {tropa}")
        } else {
            format!("{tropa}, companhia {}", c + 1)
        }
    }

    /// Muda a largura. A companhia da ponta da linha abre só para fora.
    fn alargar(&mut self, mais: i32) {
        let nome = if mais > 0 { "alargar a frente" } else { "estreitar a frente" };
        self.mandar_por(nome, |b, c| {
            let filas = (b.companhias[c].mandada.filas as i32 + mais).clamp(10, 20) as u16;
            b.ordem_de_largura(c, filas)
        });
    }

    /// Manda uma ordem a partir da última que cada companhia recebeu.
    fn mandar(&mut self, mudar: impl Fn(&mut sim::comando::Ordem) -> &'static str) {
        let Some(c) = self.selecionada else {
            self.responder("escolha uma companhia azul com um clique".into());
            return;
        };
        // Numa linha inteira, todas recebem a mesma mudança, pela primeira.
        let mut o = self.batalha.companhias[c].mandada;
        let nome = mudar(&mut o);
        self.mandar_por(nome, |b, k| {
            let mut n = b.companhias[k].mandada;
            mudar(&mut n);
            (n.persegue, n.espaco) = (o.persegue, o.espaco);
            n
        });
    }

    fn mandar_por(&mut self, nome: &str, ordem: impl Fn(&sim::Batalha, usize) -> sim::comando::Ordem) {
        let Some(c) = self.selecionada else {
            self.responder("escolha uma companhia azul com um clique".into());
            return;
        };
        let cs = self.escolhidas();
        self.batalha.mudo = cs.len() > 1;
        let mut volta = Err("ninguém para receber");
        for &k in &cs {
            let o = ordem(&self.batalha, k);
            let r = self.batalha.ordenar(k, o);
            if volta.is_err() {
                volta = r;
            }
        }
        self.batalha.mudo = false;
        let quem = self.nome_da_escolha(c);
        let texto = match volta {
            Ok(meio) => format!("{quem}: {nome} (por {meio})"),
            Err(e) => format!("{quem}: {e}"),
        };
        self.responder(texto);
    }

    /// A linha da frente sai pelos vãos e a de trás entra (sinal ensaiado, pela corneta).
    fn trocar_linhas(&mut self) {
        let texto = match self.batalha.trocar_linhas(0) {
            Ok(t) => {
                let (entra, sai) = (sim::cenario::nome(t.entra), sim::cenario::nome(t.sai));
                format!("{}{entra} entram, {sai} saem.", if t.repetida { "toque repetido: " } else { "" })
            }
            Err(e) => format!("{e}."),
        };
        self.responder(texto);
    }

    /// Resposta à última tecla de ordem: fica alguns segundos no painel.
    fn responder(&mut self, texto: String) {
        self.retorno = texto;
        self.retorno_em = Instant::now();
    }

    fn tela(&self) -> (f32, f32) {
        match &self.gpu {
            Some(g) => (g.config.width as f32, g.config.height as f32),
            None => (1.0, 1.0),
        }
    }

    /// Ponto do campo (m) sob um ponto da tela (px).
    fn no_campo(&self, sx: f32, sy: f32) -> [f32; 2] {
        let (w, h) = self.tela();
        [self.centro[0] + (sx - w * 0.5) / self.escala, self.centro[1] - (sy - h * 0.5) / self.escala]
    }

    fn recomecar(&mut self) {
        // Cada partida é outra batalha: outros homens e outro plano do inimigo.
        self.semente += 1;
        self.batalha = partida(self.semente);
        self.antes.clear();
        self.selecionada = None;
        self.avisos_vistos = 0;
        self.tempo_sim = 0.0;
        self.tempo_real = 0.0;
        self.acumulado = 0.0;
    }

    fn quadro(&mut self) {
        let agora = Instant::now();
        let real = (agora - self.ultimo).as_secs_f32();
        let dt = real.min(0.1);
        self.ultimo = agora;
        self.acumulado += dt;
        self.tempo_real += dt;
        if dt > 0.0 {
            // Últimos 300 quadros: o p95 do tempo de quadro dá o pior caso comum.
            let [a, b, c, d] = self.partes;
            let q = [real * 1000.0, a, b, c, d];
            if self.quadros.len() < 300 {
                self.quadros.push(q);
            } else {
                self.quadros[self.quadro_i] = q;
                self.quadro_i = (self.quadro_i + 1) % 300;
            }
        }
        // Passo fixo: no máximo 2 passos por quadro; se a máquina não der conta, o tempo do jogo
        // anda mais devagar que o real, mas nunca para.
        self.acumulado += dt * (self.velocidade as f32 - 1.0);
        let mut passos = 0;
        let t_sim = Instant::now();
        while self.acumulado >= sim::DT && passos < 2 * self.velocidade {
            let t = Instant::now();
            self.batalha.passo();
            let ms = t.elapsed().as_secs_f32() * 1000.0;
            self.ms_passo = if self.ms_passo == 0.0 { ms } else { self.ms_passo * 0.95 + ms * 0.05 };
            self.acumulado -= sim::DT;
            self.tempo_sim += sim::DT;
            passos += 1;
        }
        if self.acumulado > sim::DT {
            self.acumulado = 0.0;
        }
        let ms_sim = t_sim.elapsed().as_secs_f32() * 1000.0;
        let t_desenho = Instant::now();

        let mut verde = vec![false; self.batalha.companhias.len()];
        for c in self.escolhidas() {
            verde[c] = true;
        }
        let b = &self.batalha;
        self.inst.clear();
        // Bit 11: leva o estandarte; bit 12: corneteiro.
        self.marca.clear();
        self.marca.resize(b.homens(), 0);
        for comp in &b.companhias {
            for (k, bit) in [(comp.estandarte, 1), (comp.corneteiro, 2)] {
                if k != sim::comando::NENHUM {
                    self.marca[k as usize] = bit;
                }
            }
        }
        let marca = &self.marca;
        if self.antes.len() != b.homens() {
            self.antes = (0..b.homens()).map(|i| [b.x[i], b.y[i]]).collect();
            self.fase = (0..b.homens()).map(|i| (i % 7) as f32).collect();
        }
        for i in 0..b.homens() {
            let [ax, ay] = std::mem::replace(&mut self.antes[i], [b.x[i], b.y[i]]);
            let anda = (b.x[i] - ax) * b.fx[i] + (b.y[i] - ay) * b.fy[i];
            // Um passo de cada perna a cada 1,4 m; rastejando, a cada 0,7 m.
            self.fase[i] = (self.fase[i] + anda * if b.postura[i] == 0 { 4.5 } else { 9.0 }) % std::f32::consts::TAU;
        }
        // No chão, sob os homens: o lugar que vai ocupar cada bloco azul que entra numa troca de linhas.
        for (comp, d) in b.companhias.iter().filter(|c| c.lado == 0).filter_map(|c| Some((c, c.destino?))) {
            self.inst.push(Inst {
                pos: [d.x - d.fx * 0.5 * d.fundo, d.y - d.fy * 0.5 * d.fundo],
                dir: [d.fx, d.fy],
                estado: comp.lado as u32 | 1 << 28 | (d.andou as u32) << 29,
                carga: 0.0,
                medo: 0.0,
                sangue: 0.0,
                aux: [0.5 * d.fundo + 1.0, 0.5 * d.largura + 1.0, 0.0, 0.0],
            });
        }
        // Primeiro os caídos, depois quem está em pé, por cima.
        let mut estandartes = Vec::with_capacity(b.companhias.len());
        for i in (0..b.homens()).filter(|&i| b.postura[i] != 0).chain((0..b.homens()).filter(|&i| b.postura[i] == 0)) {
            self.inst.push(Inst {
                pos: [b.x[i], b.y[i]],
                dir: [b.fx[i], b.fy[i]],
                estado: b.lado[i] as u32
                    | (b.postura[i] as u32) << 2
                    | (b.condicao[i] as u32) << 3
                    | ((b.fuga[i] != 0) as u32) << 5
                    | (b.ferida[i].iter().any(|&g| g > 0.0) as u32) << 6
                    | ((b.recuo[i] != 0) as u32) << 7
                    | (b.posto[i] as u32) << 8
                    | (marca[i] as u32) << 11
                    | (b.tropa[i] as u32) << 13
                    | pior_ferida(&b.ferida[i]) << 16
                    | ((i as u32).wrapping_mul(2654435761) >> 24) << 20
                    | (verde.get(b.companhia[i] as usize).copied().unwrap_or(false) as u32) << 10,
                carga: b.carga_peito[i],
                // O modo D reaproveita o desenho do medo para mostrar o desgaste.
                medo: if self.modo == 4 { b.desgaste[i] } else { b.medo[i] },
                sangue: b.sangue_perdido[i] / (sim::combate::SANGUE_POR_KG * b.fichas[i].corpo.massa_kg),
                aux: [self.fase[i], b.avanco_da_arma(i), b.olha[i], manca(&b.ferida[i])],
            });
            if marca[i] == 1 {
                estandartes.push(self.inst[self.inst.len() - 1]);
            }
        }
        // Estandartes por cima, para se verem de longe.
        self.inst.extend(estandartes);
        // Mensageiros a caminho, desenhados como homens de posto 3.
        for m in b.mensageiros.iter().filter(|m| m.estado == sim::sinal::Viagem::ACaminho) {
            let lado = b.companhias[m.companhia as usize].lado as u32;
            self.inst.push(Inst { pos: [m.x, m.y], dir: [0.0, 1.0], estado: lado | 3 << 8, carga: 0.0, medo: 0.0, sangue: 0.0, aux: [0.0, -1.0, 0.0, 0.0] });
        }
        let (w, h) = self.tela();
        let cam = Camera { centro: self.centro, tela: [w, h], escala: self.escala, modo: if self.modo == 4 { 2 } else { self.modo }, _p: [0, 0] };
        let espera = self.gpu.as_mut().map_or(0.0, |gpu| gpu.desenhar(&cam, &self.inst, &self.letras));
        let ms = t_desenho.elapsed().as_secs_f32() * 1000.0 - espera;
        let t_painel = Instant::now();
        self.ms_quadro = self.ms_quadro * 0.95 + ms * 0.05;

        if self.hud_em.elapsed().as_secs_f32() > 0.25 {
            self.hud_em = Instant::now();
            let (caidos, desmaiados, mortos) = self.batalha.contagem();
            let fugindo = self.batalha.fugindo();
            let feridos = self.batalha.feridos();
            let recuando = self.batalha.recuando();
            let sem_comando = self.batalha.sem_comando();
            let companhias = self.batalha.companhias.len();
            let placa = self.gpu.as_ref().map(|g| g.placa.as_str()).unwrap_or("");
            let mut q = self.quadros.clone();
            q.sort_by(|a, b| a[0].total_cmp(&b[0]));
            let p95 = q.get(q.len() * 95 / 100).map_or(0.0, |x| x[0]);
            self.qps = 1000.0 * q.len() as f32 / q.iter().map(|x| x[0]).sum::<f32>().max(1.0);
            let pior = q.last().copied().unwrap_or_default();
            let b = &self.batalha;
            let escolha = match self.selecionada {
                Some(c) => {
                    let homens: Vec<usize> = (0..b.homens()).filter(|&i| b.companhia[i] != u16::MAX && verde[b.companhia[i] as usize] && b.apto(i)).collect();
                    // O ânimo pelo medo e pelo desgaste médios: é o que um general lê de longe.
                    let n = homens.len().max(1) as f32;
                    let abalo = homens.iter().map(|&i| b.medo[i].max(b.desgaste[i])).sum::<f32>() / n;
                    let animo = match abalo {
                        a if a < 0.15 => "inteiro",
                        a if a < 0.3 => "gasto",
                        a if a < 0.45 => "abalado",
                        _ => "por um fio",
                    };
                    let sem = if !self.linha_toda && b.comandante(c).is_none() { " · sem comando" } else { "" };
                    let vai = if b.ordem_a_caminho(c) { " · ordem a caminho" } else { "" };
                    format!("{} · {} firmes · ânimo {animo}{sem}{vai}", self.nome_da_escolha(c), homens.len())
                }
                None => "nenhuma companhia escolhida".into(),
            };
            let aviso = b.avisos.last().cloned().unwrap_or_default();
            #[cfg(not(target_arch = "wasm32"))]
            {
                for a in b.avisos_desde(self.avisos_vistos) {
                    println!("{a}");
                }
            }
            self.avisos_vistos = b.avisos_total;
            let desempenho = format!("{:.0} qps, p95 {p95:.1} ms, passo {:.1} ms", self.qps, self.ms_passo);
            let titulo = format!("Anabasis · {:.0} s · {}× · {desempenho} · {aviso}", self.tempo_sim, self.velocidade);
            #[cfg(not(target_arch = "wasm32"))]
            {
                let lado = |l: u8| {
                    let (mut firmes, mut fugindo) = (0, 0);
                    for i in (0..b.homens()).filter(|&i| b.lado[i] == l) {
                        if b.apto(i) {
                            firmes += 1;
                        } else if b.condicao[i] != sim::MORTO && b.fuga[i] != 0 {
                            fugindo += 1;
                        }
                    }
                    format!("{firmes:>5} firmes · {fugindo:>4} fugindo")
                };
                let s = b.tempo() as u32;
                let mut cima = vec![
                    format!("{} min {:02} s · {}×", s / 60, s % 60, self.velocidade),
                    format!("Roma     {}", lado(0)),
                    format!("Cartago  {}", lado(1)),
                ];
                let mut meio = Vec::new();
                if self.selecionada.is_some() {
                    meio.push(maiuscula(&escolha));
                }
                if !self.retorno.is_empty() && self.retorno_em.elapsed().as_secs_f32() < 8.0 {
                    meio.push(maiuscula(&self.retorno));
                }
                if self.modo != 0 {
                    meio.push(format!("Mostrando: {}", MODOS[self.modo as usize]));
                }
                if !meio.is_empty() {
                    cima.push(String::new());
                    cima.extend(meio);
                }
                // Enquanto se procura a causa dos engasgos: o pior dos últimos 300 quadros e as partes dele.
                cima.push(String::new());
                cima.push(format!("{:.0} qps · p95 {p95:.0} ms · passo {:.0} ms", self.qps, self.ms_passo));
                let outro = (pior[0] - pior[1..].iter().sum::<f32>()).max(0.0);
                cima.push(format!(
                    "pior {:.0} ms: simulação {:.0}, desenho {:.0}, tela {:.0}, painel {:.0}, fora {outro:.0}",
                    pior[0], pior[1], pior[2], pior[3], pior[4]
                ));
                let t = self.tela();
                let escala = self.janela.as_ref().map_or(1.0, |j| j.scale_factor() as f32);
                self.letras.clear();
                texto::bloco(&mut self.letras, &cima, texto::Canto::CimaEsquerda, t, escala);
                let avisos = b.avisos[b.avisos.len().saturating_sub(6)..].to_vec();
                texto::bloco(&mut self.letras, &avisos, texto::Canto::BaixoDireita, t, escala);
                let ajuda: Vec<String> =
                    if self.ajuda { COMANDOS.iter().map(|l| l.to_string()).collect() } else { vec!["H comandos".into()] };
                texto::bloco(&mut self.letras, &ajuda, texto::Canto::BaixoEsquerda, t, escala);
            }
            let texto = format!(
                "Anabasis {VERSAO} · {placa}\n\
                 tempo do jogo {:.1} s (real {:.1} s) · {} homens · caídos {caidos} · desmaiados {desmaiados} · mortos {mortos} · feridos {feridos} · recuando {recuando} · fugindo {fugindo} · companhias sem comando {sem_comando} de {companhias}\n\
                 {:.0} qps (quadro p95 {p95:.1} ms) · passo {:.1} ms · desenho {:.1} ms · 100 px = {:.1} m · modo: {}\n\
                 roda: zoom · arrastar: mover · P: pressão · M: medo · S: sangue · D: ânimo · R: recomeçar\n\
                 você é o general romano (azul) · clique: companhia · duplo clique: linha toda · L: trocar linhas · 1 avançar · 2 parar · 3 recuar · 4/5 girar a ala 45° esquerda/direita · 6/7 alargar/estreitar · 8 espaço entre homens · 9 perseguir sim/não\n\
                 {escolha} · {} · {}",
                self.tempo_sim,
                self.tempo_real,
                self.batalha.homens(),
                self.qps,
                self.ms_passo,
                self.ms_quadro,
                100.0 / self.escala,
                MODOS[self.modo as usize],
                self.retorno,
                b.avisos[b.avisos.len().saturating_sub(6)..].join(" · "),
            );
            mostrar(self.janela.as_deref(), &texto, &titulo);
        }
        // O tempo deste quadro inteiro só se sabe no começo do próximo.
        self.partes = [ms_sim, ms, espera, t_painel.elapsed().as_secs_f32() * 1000.0];
    }
}

const MODOS: [&str; 5] = [
    "lado e condição (amarelo: fugindo; claro: recuando; branco: capitão, segundo e general)",
    "pressão no peito",
    "medo",
    "sangue perdido",
    "desgaste do ânimo (azul: inteiro; amarelo: gasto; vermelho: acabado)",
];

/// Comandos mostrados na janela do Windows (H abre e fecha). Só letras do Latin-1.
#[cfg(not(target_arch = "wasm32"))]
const COMANDOS: [&str; 18] = [
    "Você é o general romano (azul).",
    "Clique: uma companhia. Duplo clique: a linha toda.",
    "",
    "L  trocar a linha da frente pela de trás",
    "1  avançar            2  parar",
    "3  recuar             9  perseguir ou não",
    "4  girar à esquerda   5  girar à direita",
    "6  alargar a frente   7  estreitar",
    "8  espaço entre homens",
    "",
    "L, 1, 2, 3 e 9 vão por corneta.",
    "4 a 8 vão por mensageiro (ponto amarelo).",
    "Quadrado escuro na tropa: estandarte.",
    "",
    "T  tempo 1×, 2×, 4×   R  recomeçar",
    "P  pressão  M  medo  S  sangue  D  ânimo",
    "Roda: zoom   Arrastar: mover",
    "H  esconder os comandos",
];

/// Comandos, impressos no console do Windows ao abrir.
pub const AJUDA: &str = "Anabasis: você é o general romano (azul). Clique escolhe uma companhia (fica verde); duplo clique, a linha toda. L: trocar a linha da frente pela de trás.\n\
1 avançar · 2 parar · 3 recuar · 4/5 girar a ala 45° para a esquerda/direita · 6/7 alargar/estreitar a frente\n\
8 espaço entre homens (denso, cerrado, aberto) · 9 perseguir sim/não · T tempo 1×/2×/4×\n\
Ordem simples vai por corneta; ordem de forma vai por mensageiro (ponto amarelo). No barulho da luta, ninguém ouve.\n\
Roda: zoom · arrastar: mover · P: pressão · M: medo · S: sangue · D: ânimo · R: recomeçar. Os avisos das ordens aparecem aqui.";

/// Escreve o painel da página (navegador) ou o título da janela (Windows).
fn mostrar(janela: Option<&Window>, texto: &str, titulo: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (janela, titulo);
        if let Some(e) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id("hud")) {
            e.set_text_content(Some(texto));
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(j) = janela {
        let _ = texto;
        j.set_title(titulo);
    }
}

impl ApplicationHandler<()> for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.janela.is_some() {
            return;
        }
        #[allow(unused_mut)]
        let mut atributos = Window::default_attributes().with_title("Anabasis");
        #[cfg(target_arch = "wasm32")]
        {
            use winit::platform::web::WindowAttributesExtWebSys;
            atributos = atributos.with_append(true).with_prevent_default(true).with_focusable(true);
        }
        let janela = Arc::new(el.create_window(atributos).expect("janela"));
        let tela = el.owned_display_handle();
        self.janela = Some(janela.clone());
        #[cfg(not(target_arch = "wasm32"))]
        {
            *self.espera.borrow_mut() = Some(pollster::block_on(Gpu::nova(janela, tela)));
            self.user_event(el, ());
        }
        #[cfg(target_arch = "wasm32")]
        {
            let proxy = self.proxy.clone();
            let espera = self.espera.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let pronta = Gpu::nova(janela, tela).await;
                *espera.borrow_mut() = Some(pronta);
                let _ = proxy.send_event(());
            });
        }
    }

    fn user_event(&mut self, _el: &ActiveEventLoop, _: ()) {
        let Some(pronta) = self.espera.borrow_mut().take() else { return };
        match pronta {
            Ok(gpu) => {
                println!("Anabasis {VERSAO}, placa: {}", gpu.placa);
                self.gpu = Some(gpu);
                if let Some(j) = &self.janela {
                    let t = j.inner_size();
                    if let Some(g) = self.gpu.as_mut() {
                        g.redimensionar(t.width, t.height);
                    }
                    j.request_redraw();
                }
                self.ultimo = Instant::now();
            }
            Err(e) => {
                let texto = format!(
                    "Não deu para abrir a placa de vídeo: {e}\nNo navegador, use Chrome ou Edge atualizados (WebGPU)."
                );
                eprintln!("{texto}");
                mostrar(self.janela.as_deref(), &texto, "Anabasis: sem placa de vídeo");
            }
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, ev: WindowEvent) {
        match ev {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(t) => {
                if let Some(g) = self.gpu.as_mut() {
                    g.redimensionar(t.width, t.height);
                }
                if !self.ajustada && t.width > 0 {
                    // Primeira vez: cabe a frente toda (570 m) e os dois generais.
                    self.escala = (t.width as f32 / 620.0).min(t.height as f32 / 330.0);
                    self.ajustada = true;
                    // Para conferir pela tela (`ferramentas/ver.sh`): VISTA="x,y,px por metro".
                    #[cfg(not(target_arch = "wasm32"))]
                    if let Ok(v) = std::env::var("VISTA") {
                        let n: Vec<f32> = v.split(',').filter_map(|a| a.parse().ok()).collect();
                        if let [x, y, e] = n[..] {
                            (self.centro, self.escala) = ([x, y], e);
                        }
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let (x, y) = (position.x as f32, position.y as f32);
                if self.arrastando {
                    self.centro[0] -= (x - self.cursor.0) / self.escala;
                    self.centro[1] += (y - self.cursor.1) / self.escala;
                }
                self.cursor = (x, y);
            }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                self.arrastando = state == ElementState::Pressed;
                if state == ElementState::Pressed {
                    self.apertou_em = self.cursor;
                } else {
                    let (dx, dy) = (self.cursor.0 - self.apertou_em.0, self.cursor.1 - self.apertou_em.1);
                    if dx * dx + dy * dy < 25.0 {
                        let p = self.no_campo(self.cursor.0, self.cursor.1);
                        let nova = companhia_em(&self.batalha, p);
                        self.linha_toda = nova.is_some() && nova == self.selecionada && self.clicou_em.elapsed().as_secs_f32() < 0.4;
                        self.clicou_em = Instant::now();
                        self.selecionada = nova;
                        if nova.is_some() {
                            self.retorno.clear();
                        }
                    }
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let linhas = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 60.0,
                };
                let antes = self.no_campo(self.cursor.0, self.cursor.1);
                self.escala = (self.escala * 1.15f32.powf(linhas)).clamp(0.5, 600.0);
                let depois = self.no_campo(self.cursor.0, self.cursor.1);
                self.centro[0] += antes[0] - depois[0];
                self.centro[1] += antes[1] - depois[1];
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                if let Key::Character(c) = &event.logical_key {
                    match c.as_str() {
                        "r" | "R" => self.recomecar(),
                        "d" | "D" => self.modo = if self.modo == 4 { 0 } else { 4 },
                        "h" | "H" => self.ajuda = !self.ajuda,
                        "p" | "P" => self.modo = if self.modo == 1 { 0 } else { 1 },
                        "m" | "M" => self.modo = if self.modo == 2 { 0 } else { 2 },
                        "s" | "S" => self.modo = if self.modo == 3 { 0 } else { 3 },
                        "1" => self.mandar(|o| {
                            (o.v, o.esforco, o.empurra) = (1.3, 0.6, false);
                            "avançar"
                        }),
                        "2" => self.mandar(|o| {
                            (o.v, o.empurra, o.interrompe) = (0.0, false, true);
                            "parar"
                        }),
                        "3" => self.mandar(|o| {
                            (o.v, o.empurra, o.interrompe) = (-0.5, false, true);
                            "recuar"
                        }),
                        "4" => self.mandar(|o| {
                            (o.giro, o.empurra) = (std::f32::consts::FRAC_PI_4, false);
                            "girar a ala para a esquerda"
                        }),
                        "5" => self.mandar(|o| {
                            (o.giro, o.empurra) = (-std::f32::consts::FRAC_PI_4, false);
                            "girar a ala para a direita"
                        }),
                        "l" | "L" => self.trocar_linhas(),
                        "6" => self.alargar(10),
                        "7" => self.alargar(-10),
                        "8" => self.mandar(|o| {
                            o.espaco = if o.espaco > 1.0 {
                                sim::comando::ESPACO_DENSO
                            } else if o.espaco > 0.6 {
                                sim::comando::ESPACO_CERRADO
                            } else {
                                sim::comando::ESPACO_ABERTO
                            };
                            "mudar o espaço entre homens"
                        }),
                        "9" => self.mandar(|o| {
                            o.persegue = !o.persegue;
                            if o.persegue { "perseguir" } else { "não perseguir" }
                        }),
                        #[cfg(not(target_arch = "wasm32"))]
                        "t" | "T" => self.velocidade = if self.velocidade >= 4 { 1 } else { self.velocidade * 2 },
                        _ => {}
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                self.quadro();
                if let Some(j) = &self.janela {
                    j.request_redraw();
                }
            }
            _ => {}
        }
    }
}

/// Abre a janela (Windows) ou o quadro na página (navegador) e roda até fechar.
pub fn rodar() {
    #[cfg(target_arch = "wasm32")]
    std::panic::set_hook(Box::new(|info| {
        mostrar(None, &format!("Erro: {info}"), "Anabasis: erro");
    }));
    let el = EventLoop::<()>::with_user_event().build().expect("laço de eventos");
    let app = App::nova(el.create_proxy());
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut app = app;
        el.run_app(&mut app).expect("execução");
    }
    #[cfg(target_arch = "wasm32")]
    {
        use winit::platform::web::EventLoopExtWebSys;
        el.spawn_app(app);
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn inicio() {
    rodar();
}

/// Começa a frase com maiúscula, também com acento.
fn maiuscula(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |p| p.to_uppercase().chain(c).collect())
}

/// Quanto a perna ferida atrasa o passo: positivo a esquerda, negativo a direita.
fn manca(f: &[f32]) -> f32 {
    let (e, d) = (f[sim::combate::PERNA_ESQ].min(1.0), f[sim::combate::PERNA_DIR].min(1.0));
    if e >= d { e } else { -d }
}

/// Região da pior ferida (cabeça, tronco, braços, pernas), para a mancha de sangue ficar no lugar dela.
fn pior_ferida(f: &[f32]) -> u32 {
    (0..f.len()).max_by(|&a, &b| f[a].total_cmp(&f[b])).unwrap_or(0) as u32
}

/// A batalha do jogo, com o general vermelho comandando sozinho.
fn partida(semente: u64) -> sim::Batalha {
    // Para conferir pela tela: MANIPULOS menor abre só um trecho da frente.
    let manipulos = std::env::var("MANIPULOS").ok().and_then(|v| v.parse().ok()).unwrap_or(sim::cenario::MANIPULOS);
    let mut b = sim::Batalha::punica_de(semente, VAO, manipulos);
    b.comandar_sozinho(1);
    // Para conferir pela tela: PULAR=segundos já passados ao abrir; TROCA=segundo em que Roma troca as linhas.
    #[cfg(not(target_arch = "wasm32"))]
    {
        let numero = |n: &str| std::env::var(n).ok().and_then(|v| v.parse::<u64>().ok());
        for t in 0..numero("PULAR").unwrap_or(0) * sim::HZ as u64 {
            if numero("TROCA").is_some_and(|s| s * sim::HZ as u64 == t) {
                println!("{:?}", b.trocar_linhas(0));
            }
            b.passo();
        }
    }
    b
}

/// Companhia do homem azul firme mais perto do ponto (até 20 m). O general não tem companhia.
fn companhia_em(b: &sim::Batalha, p: [f32; 2]) -> Option<usize> {
    (0..b.homens())
        .filter(|&i| b.lado[i] == 0 && b.companhia[i] != u16::MAX && b.apto(i))
        .map(|i| {
            let (dx, dy) = (b.x[i] - p[0], b.y[i] - p[1]);
            (i, dx * dx + dy * dy)
        })
        .filter(|&(_, d2)| d2 < 400.0)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| b.companhia[i] as usize)
}

#[cfg(test)]
mod testes {
    /// Clicar em qualquer homem azul, da primeira à última fileira, escolhe a companhia dele.
    #[test]
    fn clique_escolhe_a_companhia_do_homem() {
        let b = sim::Batalha::nova(super::HOMENS, super::SEMENTE);
        for i in (0..b.homens()).step_by(37).filter(|&i| b.lado[i] == 0 && b.companhia[i] != u16::MAX) {
            assert_eq!(super::companhia_em(&b, [b.x[i], b.y[i]]), Some(b.companhia[i] as usize), "homem {i}");
        }
        assert_eq!(super::companhia_em(&b, [5000.0, 5000.0]), None);
    }

    #[test]
    fn shader_valido() {
        for fonte in [include_str!("desenho.wgsl"), include_str!("texto.wgsl")] {
            let modulo = naga::front::wgsl::parse_str(fonte).expect("WGSL");
            naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
                .validate(&modulo)
                .expect("validação");
        }
    }
}
