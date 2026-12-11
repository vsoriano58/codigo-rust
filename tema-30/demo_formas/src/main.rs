use eframe::egui;
use egui::{Color32, Vec2};

// 1. Definimos las figuras que nuestra aplicación puede dibujar
#[derive(PartialEq)]
enum Figura {
    Segmento,
    Cuadrado,
    Circulo,
}

// 2. Estado de nuestra aplicación
struct AppGeometria {
    figura_seleccionada: Figura,
    color_rgb: [f32; 3], // Guardamos el color como floats [R, G, B] para el slider de egui
    grosor_linea: f32,
    escala: f32,
    rellenar: bool,
}

// Valores por defecto al iniciar la aplicación
impl Default for AppGeometria {
    fn default() -> Self {
        Self {
            figura_seleccionada: Figura::Circulo,
            color_rgb: [0.0, 0.6, 1.0], // Azul celeste por defecto
            grosor_linea: 3.0,
            escala: 100.0,
            rellenar: false,
        }
    }
}

impl eframe::App for AppGeometria {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Transformamos los floats de los sliders en un color real de egui (Color32)
        let color_final = Color32::from_rgb(
            (self.color_rgb[0] * 255.0) as u8,
            (self.color_rgb[1] * 255.0) as u8,
            (self.color_rgb[2] * 255.0) as u8,
        );

        // --- A. BARRA SUPERIOR (MENÚS Y ACCIONES) ---
        egui::TopBottomPanel::top("menu_y_acciones").show(ctx, |ui| {
            // 1. Menú Desplegable Clásico
            egui::menu::bar(ui, |ui| {
                ui.menu_button("Archivo", |ui| {
                    if ui.button("🔄 Resetear Valores").clicked() {
                        *self = AppGeometria::default(); // Reiniciamos todo el struct
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("❌ Salir").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });

                ui.menu_button("Seleccionar Figura", |ui| {
                    if ui
                        .radio_value(&mut self.figura_seleccionada, Figura::Segmento, "Lineas / Segmento")
                        .clicked()
                    {
                        ui.close_menu();
                    }
                    if ui
                        .radio_value(&mut self.figura_seleccionada, Figura::Cuadrado, "Cuadrado")
                        .clicked()
                    {
                        ui.close_menu();
                    }
                    if ui
                        .radio_value(&mut self.figura_seleccionada, Figura::Circulo, "Círculo")
                        .clicked()
                    {
                        ui.close_menu();
                    }
                });
            });

            ui.separator();

            // 2. Barra de Herramientas / Acciones Rápidas (Horizontal)
            ui.horizontal(|ui| {
                ui.label("Acciones Rápidas:");

                ui.selectable_value(&mut self.figura_seleccionada, Figura::Segmento, "✏️ Segmento");
                ui.selectable_value(&mut self.figura_seleccionada, Figura::Cuadrado, "🟩 Cuadrado");
                ui.selectable_value(&mut self.figura_seleccionada, Figura::Circulo, "🔵 Círculo");

                ui.separator();

                ui.checkbox(&mut self.rellenar, "🎨 Rellenar Figura");
            });

            ui.separator();

            // 3. Sub-barra de Modificadores (Sliders y Ajustes)
            ui.horizontal(|ui| {
                ui.label("Grosor:");
                ui.add(egui::Slider::new(&mut self.grosor_linea, 1.0..=15.0).text("px"));

                ui.separator();

                ui.label("Tamaño:");
                ui.add(egui::Slider::new(&mut self.escala, 10.0..=250.0).text("px"));

                ui.separator();

                ui.label("Color:");
                ui.color_edit_button_rgb(&mut self.color_rgb);
            });
        });

        // --- B. PANEL CENTRAL (EL LIENZO DE DIBUJO) ---
        egui::CentralPanel::default().show(ctx, |ui| {
            let area_disponible = ui.max_rect();
            let centro = area_disponible.center();
            let pintor = ui.painter();

            let trazo = egui::Stroke::new(self.grosor_linea, color_final);
            let relleno = if self.rellenar {
                color_final
            } else {
                Color32::TRANSPARENT
            };

            match self.figura_seleccionada {
                Figura::Segmento => {
                    let punto_a = centro - Vec2::new(self.escala, 0.0);
                    let punto_b = centro + Vec2::new(self.escala, 0.0);
                    pintor.line_segment([punto_a, punto_b], trazo);
                }
                Figura::Cuadrado => {
                    let rectangulo =
                        egui::Rect::from_center_size(centro, Vec2::splat(self.escala * 1.5));
                    // Añadido el 5º parámetro: egui::StrokeKind::Middle
                    pintor.rect(rectangulo, 0.0, relleno, trazo, egui::StrokeKind::Middle);
                }
                Figura::Circulo => {
                    pintor.circle(centro, self.escala, relleno, trazo);
                }
            }
        });
    }
}

// --- ARRANQUE PARA WEB (WASM) ---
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
                Box::new(|_cc| Ok(Box::new(AppGeometria::default()))),
            )
            .await
            .expect("Fallo al iniciar eframe en WASM");
    });
}

// --- ARRANQUE PARA ESCRITORIO ---
#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result<()> {
    let opciones = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Lienzo Geométrico Interactivo - egui")
            .with_inner_size([800.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Lienzo Geometria",
        opciones,
        Box::new(|_cc| Ok(Box::new(AppGeometria::default()))),
    )
}
