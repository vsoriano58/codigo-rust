use eframe::egui;

#[derive(Default)]
struct AppCurvas {
    trazos: Vec<Vec<egui::Pos2>>,
}

impl eframe::App for AppCurvas {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Arrastra el ratón para dibujar:");
                if ui.button("Borrar lienzo").clicked() {
                    self.trazos.clear();
                }
            });

            let (response, painter) = ui.allocate_painter(
                ui.available_size(),
                egui::Sense::drag(),
            );

            // Capturar puntos mientras se arrastra el ratón
            if response.drag_started() {
                self.trazos.push(Vec::new());
            }
            if let Some(pos) = response.interact_pointer_pos() {
                if let Some(trazo_actual) = self.trazos.last_mut() {
                    trazo_actual.push(pos);
                }
            }

            // Dibujar las curvas acumuladas
            let estilo_linea = egui::Stroke::new(3.0_f32, egui::Color32::from_rgb(100, 220, 130));
            for trazo in &self.trazos {
                if trazo.len() >= 2 {
                    painter.add(egui::Shape::line(trazo.clone(), estilo_linea));
                }
            }
        });
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;

    eframe::WebLogger::init(log::LevelFilter::Debug).ok();
    let web_options = eframe::WebOptions::default();

    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window()
            .expect("Sin ventana")
            .document()
            .expect("Sin documento");

        let canvas = document
            .get_element_by_id("canvas_egui")
            .expect("No se encontró canvas_egui")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("No es un HtmlCanvasElement");

        eframe::WebRunner::new()
            .start(
                canvas,
                web_options,
                Box::new(|_cc| Ok(Box::new(AppCurvas::default()))),
            )
            .await
            .expect("Fallo al iniciar eframe en WASM");
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {}