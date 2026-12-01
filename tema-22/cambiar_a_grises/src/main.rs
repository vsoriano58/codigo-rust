use opencv::{
    core::{Mat, Vector},
    highgui,
    imgcodecs,
    imgproc,
    prelude::*,
    Result,
};

fn main() -> Result<()> {
    // 1. Cargar la imagen desde disco en formato BGR por defecto
    let imagen_color = imgcodecs::imread("lena.jpeg", imgcodecs::IMREAD_COLOR)?;

    if imagen_color.empty() {
        panic!("Error: No se pudo cargar 'lena.jpeg'. Verifica que el archivo existe en la raíz del proyecto.");
    }

    // 2. Crear una matriz vacía de destino para almacenar la imagen en grises
    let mut imagen_grises = Mat::default();

    // 3. Convertir el espacio de color de BGR (orden nativo de OpenCV) a escala de grises
    imgproc::cvt_color(
        &imagen_color,
        &mut imagen_grises,
        imgproc::COLOR_BGR2GRAY,
        0,
    )?;

    // 4. Guardar la imagen resultante en disco
    // Se pasa un vector vacío como tercer argumento para usar los parámetros de compresión por defecto
    imgcodecs::imwrite("lena_grises.jpeg", &imagen_grises, &Vector::new())?;
    println!("Imagen guardada correctamente como 'lena_grises.jpeg'.");

    // 5. Crear ventanas y mostrar tanto la imagen original como la transformada
    highgui::named_window("Imagen Original (BGR)", highgui::WINDOW_AUTOSIZE)?;
    highgui::named_window("Imagen en Grises", highgui::WINDOW_AUTOSIZE)?;

    highgui::imshow("Imagen Original (BGR)", &imagen_color)?;
    highgui::imshow("Imagen en Grises", &imagen_grises)?;

    // 6. Esperar indefinidamente hasta que el usuario pulse cualquier tecla
    println!("Pulsa cualquier tecla sobre una de las ventanas para salir...");
    highgui::wait_key(0)?;

    // 7. Cerrar todas las ventanas abiertas
    highgui::destroy_all_windows()?;

    Ok(())
}
