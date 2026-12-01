/*
    El método más seguro
    Equivalente al .at<T>() de C++
    Muestra lena.jpeg en Grises
*/
use opencv::{
    core::{Mat, Vec3b}, // Vec3b representa un píxel de 3 bytes (B, G, R)
    highgui,
    imgcodecs, // Módulo para leer y guardar archivos de imagen en disco
    prelude::*,
    Result,
};

// Ponemos 'pub' para que el main pueda ver la función
pub fn procesar(img_color: &Mat, img_gris: &mut Mat, filas: i32, columnas: i32) -> Result<()> {
    for y in 0..filas {
        for x in 0..columnas {
            let pixel_bgr: Vec3b = *img_color.at_2d::<Vec3b>(y, x)?;
            let luminosidad = (0.299 * pixel_bgr[2] as f32) + (0.587 * pixel_bgr[1] as f32) + (0.114 * pixel_bgr[0] as f32);
            *img_gris.at_2d_mut::<u8>(y, x)? = luminosidad as u8;
        }
    }
    Ok(())
}

pub fn main()-> Result<()> {

    let img_color = imgcodecs::imread("lena.jpeg", imgcodecs::IMREAD_COLOR)?;
    let dimensiones = img_color.size()?;
    let filas = dimensiones.height;
    let columnas = dimensiones.width;
    let mut img_gris = Mat::new_rows_cols_with_default(filas, columnas, opencv::core::CV_8UC1, opencv::core::Scalar::all(0.0))?;

    // Ejecutamos la función
    // ============================
    procesar(&img_color, &mut img_gris, filas, columnas)?;

    // Mostrar resultados
    // ==================
    highgui::named_window("Resultado", highgui::WINDOW_AUTOSIZE)?;
    highgui::imshow("Resultado", &img_gris)?;
    
    loop {
        if highgui::wait_key(0)? == 113 { break; }
    }
    highgui::destroy_all_windows()?;
    
    Ok(())
}