/*
    El método típico de Rust (a lo Rust)
    Seguro, Rápido e Idiomático
    Muestra lena.jpeg en Color y BN
*/
use opencv::{
    core::{Mat, Vec3b, Size}, // Vec3b representa un píxel de 3 bytes (B, G, R)
    highgui,
    imgcodecs, // Módulo para leer y guardar archivos de imagen en disco
    prelude::*,
    Result,
};

// Ponemos 'pub' para que el main pueda ver la función
pub fn procesar(img_color: &Mat, img_gris: &mut Mat, filas: i32, columnas: i32) -> Result<()> {
    // 3. OBTENER LOS SLICES NATIVOS DE MEMORIA
    // data_color será un &[u8] con tamaño (filas * columnas * 3)
    {
        let data_color: &[u8] = img_color.data_bytes()?;
        
        // data_gris será un &mut [u8] con tamaño (filas * columnas * 1)
        let data_gris: &mut [u8] = img_gris.data_bytes_mut()?;
    
        // 4. EL BUCLE "A LO RUST" usando Iteradores y Chunks (Trozos)
        // .chunks(3) agrupa el array de bytes de 3 en 3 automáticamente. Cada trozo es [B, G, R]
        // .zip vincula cada trozo de color con una celda mutable del array de grises
        for (pixel_bgr, pixel_gris) in data_color.chunks(3).zip(data_gris.iter_mut()) {
            let azul = pixel_bgr[0] as f32;
            let verde = pixel_bgr[1] as f32;
            let rojo = pixel_bgr[2] as f32;

             // Aplicamos la fórmula de luminancia directamente
            let luminosidad = (0.299 * rojo) + (0.587 * verde) + (0.114 * azul);
            
            // Modificamos el byte de destino a través de la referencia del iterador
            *pixel_gris = luminosidad as u8;
        }
    }  

   

    // 5. Mostrar pantallas y esperar cierre con 'q'
    let ventana_original = "Lena Color (Slices)";
    let ventana_resultado = "Lena Gris (Iteradores Rust)";
    
    highgui::named_window(ventana_original, highgui::WINDOW_AUTOSIZE)?;
    highgui::named_window(ventana_resultado, highgui::WINDOW_AUTOSIZE)?;

    highgui::imshow(ventana_original, &img_color)?;
    highgui::imshow(ventana_resultado, img_gris)?;

    println!("Presiona 'q' en la ventana para salir.");
    loop {
        if highgui::wait_key(0)? == 113 {
            break;
        }
    }

    highgui::destroy_all_windows()?;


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
    
    Ok(())
}