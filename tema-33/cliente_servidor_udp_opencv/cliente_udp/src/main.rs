use tokio::net::UdpSocket;
use std::sync::{Arc, Mutex};
use std::time::Duration;
// ✂️ Eliminado: opencv::prelude y CHUNK_SIZE
use eframe::egui;

struct StreamApp {
    frame_compartido: Arc<Mutex<Option<image::RgbaImage>>>,
    textura_video: Option<egui::TextureHandle>,
    receptor_socket: std::sync::mpsc::Receiver<Arc<UdpSocket>>,
    socket_emisor_adios: Option<Arc<UdpSocket>>,
}

impl StreamApp {
    fn new(cc: &eframe::CreationContext<'_>, frame_compartido: Arc<Mutex<Option<image::RgbaImage>>>) -> Self {
        let frame_clone = Arc::clone(&frame_compartido);
        let ctx_clone = cc.egui_ctx.clone();
        
        let (transmisor_socket, receptor_socket) = std::sync::mpsc::channel();

        tokio::spawn(async move {
            if let Err(e) = iniciar_receptor_udp(frame_clone, ctx_clone, transmisor_socket).await {
                eprintln!("❌ Error en el hilo UDP: {:?}", e);
            }
        });

        Self {
            frame_compartido,
            textura_video: None,
            receptor_socket,
            socket_emisor_adios: None,
        }
    }
}

impl eframe::App for StreamApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.socket_emisor_adios.is_none() {
            if let Ok(socket_recibido) = self.receptor_socket.try_recv() {
                self.socket_emisor_adios = Some(socket_recibido);
            }
        }

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            println!("🛑 Tecla ESC detectada. Cerrando aplicación de forma ordenada...");
            
            if let Some(ref socket) = self.socket_emisor_adios {
                let socket_clone = Arc::clone(socket);
                tokio::spawn(async move {
                    let _ = socket_clone.send_to(b"ADIOS", "127.0.0.1:5555").await;
                });
            }

            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        if let Ok(mut guard) = self.frame_compartido.lock() {
            if let Some(nueva_imagen) = guard.take() {
                let dimensiones = nueva_imagen.dimensions();
                let color_image = egui::ColorImage::from_rgba_unmultiplied(
                    [dimensiones.0 as usize, dimensiones.1 as usize],
                    nueva_imagen.as_raw(),
                );
                
                self.textura_video = Some(ctx.load_texture(
                    "webcam_frame",
                    color_image,
                    Default::default(),
                ));
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("📡 Streaming UDP - Renderizado con eframe");
            ui.label("💡 Presiona la tecla 'ESC' en cualquier momento para salir.");
            
            if let Some(ref textura) = self.textura_video {
                ui.image(egui::load::SizedTexture::new(textura.id(), ui.available_size()));
            } else {
                ui.centered_and_justified(|ui| {
                    ui.label("🔄 Esperando señal de vídeo del servidor...");
                });
            }
        });
    }
}

async fn iniciar_receptor_udp(
    frame_destino: Arc<Mutex<Option<image::RgbaImage>>>,
    ctx_egui: egui::Context,
    transmisor_socket: std::sync::mpsc::Sender<Arc<UdpSocket>>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let socket = Arc::new(UdpSocket::bind("127.0.0.1:0").await?);
    let direccion_servidor = "127.0.0.1:5555";

    let _ = transmisor_socket.send(Arc::clone(&socket));

    println!("👋 Solicitando streaming enviando 'HOLA'...");
    socket.send_to(b"HOLA", direccion_servidor).await?;

    let mut buffer_red = [0u8; 65535];
    let mut ultimo_frame_id: u32 = 0;
    let mut fragmentos_acumulados: Vec<Option<Vec<u8>>> = Vec::new();

    loop {
        let lectura = tokio::time::timeout(Duration::from_millis(100), socket.recv_from(&mut buffer_red)).await;

        if let Ok(Ok((bytes_recibidos, _))) = lectura {
            if bytes_recibidos < 12 { continue; }

            let frame_id = u32::from_be_bytes(buffer_red[0..4].try_into().unwrap());
            let chunk_idx = u32::from_be_bytes(buffer_red[4..8].try_into().unwrap());
            let total_chunks = u32::from_be_bytes(buffer_red[8..12].try_into().unwrap());
            let datos_payload = &buffer_red[12..bytes_recibidos];

            if frame_id > ultimo_frame_id {
                ultimo_frame_id = frame_id;
                fragmentos_acumulados = vec![None; total_chunks as usize];
            }

            if frame_id == ultimo_frame_id && (chunk_idx as usize) < fragmentos_acumulados.len() {
                fragmentos_acumulados[chunk_idx as usize] = Some(datos_payload.to_vec());

                if fragmentos_acumulados.iter().all(|c| c.is_some()) {
                    let mut jpeg_completo = Vec::new();
                    for chunk in fragmentos_acumulados.iter().flatten() {
                        jpeg_completo.extend_from_slice(chunk);
                    }

                    if let Ok(imagen_decodificada) = image::load_from_memory_with_format(&jpeg_completo, image::ImageFormat::Jpeg) {
                        let rgba_img = imagen_decodificada.to_rgba8();
                        
                        if let Ok(mut guard) = frame_destino.lock() {
                            *guard = Some(rgba_img);
                        }
                        ctx_egui.request_repaint();
                    }
                }
            }
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 Inicializando Cliente Receptor eframe...");

    let frame_compartido = Arc::new(Mutex::new(None));
    let opciones_ventana = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([640.0, 480.0])
            .with_title("Streaming Webcam UDP"),
        ..Default::default()
    };

    eframe::run_native(
        "Streaming UDP",
        opciones_ventana,
        Box::new(|cc| Ok(Box::new(StreamApp::new(cc, frame_compartido)))),
    ).map_err(|e| Box::new(std::io::Error::new(std::io::ErrorKind::Other, e.to_string())) as Box<dyn std::error::Error>)?;

    Ok(())
}
