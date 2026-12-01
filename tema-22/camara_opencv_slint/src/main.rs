use opencv::{
    core::Mat,
    imgproc,
    prelude::*,
    videoio,
};
use slint::{Image, Rgb8Pixel, SharedPixelBuffer};
use std::thread;

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ui = VentanaCamara::new()?;

    // Conectamos la tecla Escape con el cierre limpio del bucle de eventos de Slint
    ui.on_salir(|| {
        println!("👋 Tecla ESC pulsada. Cerrando aplicación...");
        let _ = slint::quit_event_loop();
    });

    let ui_weak = ui.as_weak();

    thread::spawn(move || {
        let mut camara = videoio::VideoCapture::new(0, videoio::CAP_V4L2)
            .expect("❌ No se pudo inicializar VideoCapture");

        if !videoio::VideoCapture::is_opened(&camara).unwrap_or(false) {
            panic!("❌ No se pudo abrir la cámara web.");
        }

        let mut bgr = Mat::default();
        let mut rgb = Mat::default();

        println!("🎥 Cámara activa en Wayland. Pulsa ESC o cierra la ventana para salir.");

        loop {
            if camara.read(&mut bgr).is_err() || bgr.empty() {
                continue;
            }

            if imgproc::cvt_color(&bgr, &mut rgb, imgproc::COLOR_BGR2RGB, 0).is_err() {
                continue;
            }

            let ancho = rgb.cols() as u32;
            let alto = rgb.rows() as u32;

            if let Ok(bytes) = rgb.data_bytes() {
                let buffer = SharedPixelBuffer::<Rgb8Pixel>::clone_from_slice(bytes, ancho, alto);
                let handle = ui_weak.clone();

                let cerrar = slint::invoke_from_event_loop(move || {
                    if let Some(ventana) = handle.upgrade() {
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
