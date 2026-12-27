//! Jogo: janela com wgpu. Na 1a só limpa a tela e mostra no título a placa de vídeo usada.

use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

const VERSAO: &str = match option_env!("ANABASIS_VERSAO") {
    Some(v) => v,
    None => "local",
};

struct Gpu {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    placa: String,
}

impl Gpu {
    async fn nova(janela: Arc<Window>, tela: winit::event_loop::OwnedDisplayHandle) -> Gpu {
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle(Box::new(tela)));
        let surface = instance.create_surface(janela.clone()).expect("superfície");
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
                apply_limit_buckets: false,
            })
            .await
            .expect("placa de vídeo");
        let info = adapter.get_info();
        let placa = format!("{} ({:?})", info.name, info.backend);
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .expect("dispositivo");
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
        Gpu { surface, device, queue, config, placa }
    }

    fn redimensionar(&mut self, largura: u32, altura: u32) {
        if largura > 0 && altura > 0 {
            self.config.width = largura;
            self.config.height = altura;
            self.surface.configure(&self.device, &self.config);
        }
    }

    fn desenhar(&mut self) {
        let quadro = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(q) => q,
            wgpu::CurrentSurfaceTexture::Suboptimal(q) => {
                self.surface.configure(&self.device, &self.config);
                q
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
            _ => return,
        };
        let vista = quadro.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut cmd = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        {
            let _passe = cmd.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &vista,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.16, g: 0.19, b: 0.12, a: 1.0 }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }
        self.queue.submit([cmd.finish()]);
        self.queue.present(quadro);
    }
}

#[derive(Default)]
struct App {
    janela: Option<Arc<Window>>,
    gpu: Option<Gpu>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.janela.is_some() {
            return;
        }
        let janela = Arc::new(
            el.create_window(Window::default_attributes().with_title("Anabasis"))
                .expect("janela"),
        );
        let gpu = pollster::block_on(Gpu::nova(janela.clone(), el.owned_display_handle()));
        println!("Anabasis {VERSAO}, placa: {}", gpu.placa);
        janela.set_title(&format!("Anabasis {VERSAO} — {}", gpu.placa));
        self.janela = Some(janela);
        self.gpu = Some(gpu);
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, ev: WindowEvent) {
        let Some(gpu) = self.gpu.as_mut() else { return };
        match ev {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(t) => gpu.redimensionar(t.width, t.height),
            WindowEvent::RedrawRequested => {
                gpu.desenhar();
                if let Some(j) = &self.janela {
                    j.request_redraw();
                }
            }
            _ => {}
        }
    }
}

fn main() {
    let el = EventLoop::new().expect("laço de eventos");
    let mut app = App::default();
    el.run_app(&mut app).expect("execução");
}
