use opencv::{
    core::{Mat, Rect, Scalar, Size, Vector},
    imgproc, objdetect,
    prelude::*,
    videoio,
};
use slint::{Image, Rgb8Pixel, SharedPixelBuffer};
use std::thread;

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ui = VentanaDetector::new()?;

    // Cierre limpio al pulsar la tecla Escape
    ui.on_salir(|| {
        println!("👋 Tecla ESC pulsada. Cerrando detector...");
        let _ = slint::quit_event_loop();
    });

    let ui_weak = ui.as_weak();

    thread::spawn(move || {
        let mut camara = videoio::VideoCapture::new(0, videoio::CAP_V4L2)
            .expect("❌ No se pudo inicializar VideoCapture");

        if !videoio::VideoCapture::is_opened(&camara).unwrap_or(false) {
            panic!("❌ No se pudo abrir la cámara web.");
        }

        // Cargamos el clasificador preentrenado desde la raíz del proyecto
        let mut detector = objdetect::CascadeClassifier::new("haarcascade_frontalface_default.xml")
            .expect("❌ No se encontró haarcascade_frontalface_default.xml");

        let mut frame = Mat::default();
        let mut gris = Mat::default();
        let mut gris_ecualizado = Mat::default();
        let mut rgb = Mat::default();

        println!("🎥 Detector facial activo. Pulsa ESC o cierra la ventana para salir.");

        loop {
            if camara.read(&mut frame).is_err() || frame.empty() {
                continue;
            }

            // 1. Convertimos a escala de grises y ecualizamos el histograma para mejorar el contraste
            if imgproc::cvt_color(&frame, &mut gris, imgproc::COLOR_BGR2GRAY, 0).is_err() {
                continue;
            }
            if imgproc::equalize_hist(&gris, &mut gris_ecualizado).is_err() {
                continue;
            }

            // 2. Vector donde OpenCV depositará los rectángulos detectados
            let mut rostros = Vector::<Rect>::new();
            if detector
                .detect_multi_scale(
                    &gris_ecualizado,
                    &mut rostros,
                    1.1,               // Factor de escala entre pasadas (10% por nivel)
                    4,                 // Mínimo de vecinos para confirmar detección y evitar falsos positivos
                    0,
                    Size::new(60, 60), // Tamaño mínimo del rostro en píxeles
                    Size::new(0, 0),
                )
                .is_err()
            {
                continue;
            }

            let cantidad = rostros.len() as i32;

            // 3. Dibujamos un rectángulo verde alrededor de cada rostro encontrado
            for rect in rostros {
                let _ = imgproc::rectangle(
                    &mut frame,
                    rect,
                    Scalar::new(0.0, 255.0, 0.0, 0.0), // Color BGR: Verde puro
                    2,                                 // Grosor de línea en píxeles
                    imgproc::LINE_8,
                    0,
                );
            }

            // 4. Convertimos el fotograma anotado de BGR a RGB para mostrarlo en Slint
            if imgproc::cvt_color(&frame, &mut rgb, imgproc::COLOR_BGR2RGB, 0).is_err() {
                continue;
            }

            let ancho = rgb.cols() as u32;
            let alto = rgb.rows() as u32;

            if let Ok(bytes) = rgb.data_bytes() {
                let buffer = SharedPixelBuffer::<Rgb8Pixel>::clone_from_slice(bytes, ancho, alto);
                let handle = ui_weak.clone();

                let cerrar = slint::invoke_from_event_loop(move || {
                    if let Some(ventana) = handle.upgrade() {
                        ventana.set_rostros_detectados(cantidad);
                        ventana.set_fotograma(Image::from_rgb8(buffer));
                    }
                })
                .is_err();

                if cerrar {
                    break;
                }
            }
        }
    });

    ui.run()?;
    Ok(())
}
