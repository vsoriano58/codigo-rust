use opencv::{
    highgui,    // Para crear ventanas y manejar eventos de teclado/ratón
    videoio,    // Para el control de cámaras y archivos de vídeo
    prelude::*, // Trae los rasgos necesarios (traits) como MatTraitConst
    Result,
};

fn main() -> Result<()> {
    // Imprime la versión usando la función oficial de OpenCV
    println!("Versión de OpenCV en uso: {}", opencv::core::get_version_string()?);
    println!("Abriendo la webcam del ordenador...");

    // 1. Inicializar la cámara por defecto (ID 0 suele ser la webcam integrada)
    // Usamos el backend por defecto (CAP_ANY)
    let mut camara = videoio::VideoCapture::new(0, videoio::CAP_ANY)?;
    
    // Comprobar si el sistema operativo dio permiso y abrió la cámara
    if !videoio::VideoCapture::is_opened(&camara)? {
        panic!("¡No se pudo abrir la webcam del ordenador!");
    }

    // 2. Crear la ventana donde mostraremos la imagen
    // WINDOW_GUI_NORMAL oculta las barras de herramientas superiores/inferiores de Qt
    // WINDOW_NORMAL permite Redimensionamiento libre y Escalado automático de la ventana
    // WINDOW_AUTOSIZE ajustaría la ventana automáticamente al tamaño exacto de la imagen y 
    // bloquea sus bordes para que no puedas estirarla ni encogerla.
    let nombre_ventana = "Webcam Halcon68 - Rust + OpenCV";
    highgui::named_window(
        nombre_ventana,
        highgui::WINDOW_NORMAL | highgui::WINDOW_GUI_NORMAL,
    )?;

    // 3. Mat es la estructura matriz donde se almacena cada fotograma (Frame)
    let mut frame = Mat::default();

    println!("Bucle de captura iniciado. Presiona 'q' en la ventana para salir.");

    loop {
        // Capturar el fotograma actual de la webcam y meterlo en la matriz
        camara.read(&mut frame)?;

        // Si por algún motivo el frame está vacío, saltamos este ciclo
        if frame.size()?.width > 0 {
            // Mostrar la imagen en la ventana creada
            highgui::imshow(nombre_ventana, &frame)?;
        }

        // Esperar 10 milisegundos a que se pulse una tecla. 
        // 113 es el código ASCII de la letra 'q'
        let tecla = highgui::wait_key(10)?;
        if tecla == 113 {
            break;
        }
    }

    // Al salir del bucle, Rust destruye las variables de forma segura
    highgui::destroy_all_windows()?;
    println!("Sistema de visión cerrado correctamente.");
    Ok(())
}
