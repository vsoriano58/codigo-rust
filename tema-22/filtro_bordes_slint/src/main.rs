use opencv::{
    core::{Mat, Size},
    imgproc,
    prelude::*,
    videoio,
};
use slint::{Image, Rgb8Pixel, SharedPixelBuffer};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::thread;

slint::include_modules!();

/// Flujo clásico de visión artificial: Escala de grises -> Desenfoque -> Bordes Canny
pub fn detectar_bordes(entrada_bgr: &Mat) -> opencv::Result<Mat> {
    let mut gris = Mat::default();
    let mut desenfocada = Mat::default();
    let mut bordes = Mat::default();

    // 1. Convertimos de BGR (3 canales) a Escala de Grises (1 canal)
    imgproc::cvt_color(entrada_bgr, &mut gris, imgproc::COLOR_BGR2GRAY, 0)?;

    // 2. Aplicamos un desenfoque Gaussiano (kernel 5x5) para reducir ruido
    imgproc::gaussian_blur(
        &gris,
        &mut desenfocada,
        Size::new(5, 5),
        1.5,
        1.5,
        opencv::core::BORDER_DEFAULT,
    )?;

    // 3. Detectamos los bordes reales con el algoritmo Canny (umbrales 50 y 150)
    imgproc::canny(&desenfocada, &mut bordes, 50.0, 150.0, 3, false)?;

    Ok(bordes)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ui = VentanaBordes::new()?;

    // Bandera atómica compartida entre la interfaz y el hilo de la cámara
    let usar_canny = Arc::new(AtomicBool::new(true));

    // Conectamos el interruptor de Slint con la bandera atómica
    let flag_ui = usar_canny.clone();
    ui.on_alternar_filtro(move |activo| {
        flag_ui.store(activo, Ordering::Relaxed);
    });

    // Cierre limpio al pulsar la tecla Escape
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

        println!("🎥 Cámara activa. Usa el interruptor para cambiar de vista o pulsa ESC para salir.");

        loop {
            if camara.read(&mut bgr).is_err() || bgr.empty() {
                continue;
            }

            if usar_canny.load(Ordering::Relaxed) {
                // Aplicamos Canny (devuelve 1 canal) y lo convertimos a 3 canales RGB para Slint
                if let Ok(bordes_1canal) = detectar_bordes(&bgr) {
                    if imgproc::cvt_color(&bordes_1canal, &mut rgb, imgproc::COLOR_GRAY2RGB, 0)
                        .is_err()
                    {
                        continue;
                    }
                }
            } else {
                // Vista normal: convertimos directamente de BGR a RGB
                if imgproc::cvt_color(&bgr, &mut rgb, imgproc::COLOR_BGR2RGB, 0).is_err() {
                    continue;
                }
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