use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use opencv::{
    core::Mat,
    imgproc,
    prelude::*,
    videoio,
};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver},
    Arc,
};
use std::thread;

struct VisorCamaraApp {
    rx_frames: Receiver<ColorImage>,
    textura: Option<TextureHandle>,
    modo_bordes: Arc<AtomicBool>,
    activar_filtro_ui: bool,
}

impl VisorCamaraApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let (tx, rx_frames) = mpsc::channel();
        let ctx = cc.egui_ctx.clone();

        // Bandera atómica compartida para activar/desactivar el filtro desde la UI al instante
        let modo_bordes = Arc::new(AtomicBool::new(false));
        let modo_bordes_hilo = Arc::clone(&modo_bordes);

        // Hilo de captura y procesamiento de visión artificial
        thread::spawn(move || {
            let mut cam = videoio::VideoCapture::new(0, videoio::CAP_ANY)
                .expect("No se pudo abrir la webcam");
            let mut bgr = Mat::default();
            let mut rgb = Mat::default();

            loop {
                if cam.read(&mut bgr).is_err() || bgr.empty() {
                    continue;
                }

                // Si el usuario activó el modo bordes, procesamos el fotograma
                if modo_bordes_hilo.load(Ordering::Relaxed) {
                    let mut gris = Mat::default();
                    let mut canny = Mat::default();
                    let _ = imgproc::cvt_color(
                        &bgr,
                        &mut gris,
                        imgproc::COLOR_BGR2GRAY,
                        0,
                    );
                    let _ = imgproc::canny(&gris, &mut canny, 50.0, 150.0, 3, false);
                    let _ = imgproc::cvt_color(
                        &canny,
                        &mut rgb,
                        imgproc::COLOR_GRAY2RGB,
                        0,
                    );
                } else {
                    // Convertimos de BGR (OpenCV) a RGB (egui)
                    let _ = imgproc::cvt_color(
                        &bgr,
                        &mut rgb,
                        imgproc::COLOR_BGR2RGB,
                        0,
                    );
                }

                // Extraemos el slice crudo de bytes RGB y construimos la ColorImage de egui
                if let (Ok(size), Ok(bytes)) = (rgb.size(), rgb.data_bytes()) {
                    let imagen = ColorImage::from_rgb(
                        [size.width as usize, size.height as usize],
                        bytes,
                    );

                    if tx.send(imagen).is_err() {
                        break; // La ventana se cerró
                    }
                    ctx.request_repaint();
                }
            }
        });

        Self {
            rx_frames,
            textura: None,
            modo_bordes,
            activar_filtro_ui: false,
        }
    }
}

impl eframe::App for VisorCamaraApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Salir al pulsar Escape o Q
        if ctx.input(|i| i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::Q)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        // Recibimos el último fotograma disponible
        while let Ok(nueva_imagen) = self.rx_frames.try_recv() {
            match &mut self.textura {
                Some(tex) => tex.set(nueva_imagen, TextureOptions::LINEAR),
                None => {
                    self.textura = Some(ctx.load_texture(
                        "stream_camara",
                        nueva_imagen,
                        TextureOptions::LINEAR,
                    ));
                }
            }
        }

        egui::TopBottomPanel::top("barra_vision").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("👁️ Visión Artificial Rust + OpenCV");
                ui.separator();
                if ui
                    .checkbox(&mut self.activar_filtro_ui, "Activar Detección de Bordes (Canny)")
                    .changed()
                {
                    self.modo_bordes
                        .store(self.activar_filtro_ui, Ordering::Relaxed);
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(tex) = &self.textura {
                ui.image((tex.id(), tex.size_vec2()));
            } else {
                ui.centered_and_justified(|ui| {
                    ui.label("Iniciando flujo de cámara...");
                });
            }
        });
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "Streaming OpenCV -> eframe",
        eframe::NativeOptions::default(),
        Box::new(|cc| Ok(Box::new(VisorCamaraApp::new(cc)))),
    )
}
