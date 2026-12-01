use opencv::{
    highgui,
    imgproc, // Módulo necesario para el filtro Canny
    videoio,
    prelude::*,
    Result,
};

pub fn main() -> Result<()> {
    println!("Abriendo webcam para el Laboratorio Canny...");

    // Forzamos el driver nativo de Linux (V4L2) para ir directos al grano
    let mut camara = videoio::VideoCapture::new(0, videoio::CAP_V4L2)?;
    if !videoio::VideoCapture::is_opened(&camara)? {
        panic!("No se pudo abrir la webcam.");
    }

    let ventana_bordes = "Filtro Canny - Detección de Bordes en Rust";
    highgui::named_window(ventana_bordes, highgui::WINDOW_AUTOSIZE)?;

    // Necesitamos tres matrices
    let mut frame_color = Mat::default();
    let mut frame_gris = Mat::default();
    let mut frame_bordes = Mat::default();

    println!("Bucle Canny iniciado. Presiona 'q' en la ventana para salir.");

    loop {
        camara.read(&mut frame_color)?;

        if frame_color.size()?.width > 0 {
            // Paso 1: Canny necesita obligatoriamente que la imagen esté en escala de grises
            imgproc::cvt_color(
                &frame_color, 
                &mut frame_gris, 
                imgproc::COLOR_BGR2GRAY, 
                0
            )?;

            // Paso 2: Aplicamos el filtro Canny
            // Parámetros: origen, destino, umbral inferior, umbral superior, tamaño de apertura, gradiente L2
            imgproc::canny(
                &frame_gris, 
                &mut frame_bordes, 
                50.0,   // Umbral mínimo: bordes con menos intensidad que esto se descartan
                150.0,  // Umbral máximo: bordes con más intensidad que esto se guardan sí o sí
                3,      // Tamaño del operador Sobel (debe ser impar: 3, 5, 7)
                false   // Si usa la ecuación de precisión L2 (más lenta) o L1 (más rápida)
            )?;

            // Paso 3: Mostrar el resultado (Verás una matriz de píxeles blancos sobre fondo negro)
            highgui::imshow(ventana_bordes, &frame_bordes)?;
        }

        // Escuchar la tecla 'q' (ASCII 113) para salir de forma limpia
        if highgui::wait_key(10)? == 113 {
            break;
        }
    }

    highgui::destroy_all_windows()?;
    println!("Laboratorio Canny cerrado correctamente.");
    Ok(())
}

