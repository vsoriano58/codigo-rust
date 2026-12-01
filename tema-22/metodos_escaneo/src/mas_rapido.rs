/*
    El método de Punteros Directos
    Ultra rápido, requiere unsafe
    Muestra lena.jpeg en Color y BN
*/
use opencv::{
    core::{Mat}, // Vec3b representa un píxel de 3 bytes (B, G, R)
    highgui,
    imgcodecs, // Módulo para leer y guardar archivos de imagen en disco
    prelude::*,
    Result,
};

// Ponemos 'pub' para que el main pueda ver la función
pub fn procesar(img_color: &Mat, img_gris: &mut Mat, filas: i32, columnas: i32) -> Result<()> {
    // 3. BUCLE DE ESCANEO UTILIZANDO PUNTEROS CRUDOS
    for y in 0..filas {
        // Obtenemos los punteros al inicio de la fila 'y' para ambas matrices
        // .ptr(y) nos devuelve un puntero nativo de C++ administrado por Rust
        let ptr_color_fila = img_color.ptr(y)?;
        let ptr_gris_fila = img_gris.ptr_mut(y)?;

        // Como vamos a operar directamente desreferenciando memoria, abrimos el bloque unsafe
        unsafe {
            for x in 0..columnas {
                // En la imagen a color, cada píxel ocupa 3 bytes correlativos (B, G, R)
                // Calculamos el desplazamiento (offset) en la memoria multiplicando x * 3
                let offset_color = (x * 3) as isize;

                // Leemos los tres bytes contiguos usando aritmética de punteros (.add)
                let azul = *ptr_color_fila.add(offset_color as usize) as f32;
                let verde = *ptr_color_fila.add((offset_color + 1) as usize) as f32;
                let rojo = *ptr_color_fila.add((offset_color + 2) as usize ) as f32;

                // Aplicamos la fórmula matemática de luminancia estándar
                let luminosidad = (0.299 * rojo) + (0.587 * verde) + (0.114 * azul);

                // En la imagen gris, cada píxel ocupa 1 solo byte. El offset es simplemente 'x'
                let offset_gris = x as isize;

                // Escribimos directamente en la dirección de memoria apuntada
                *ptr_gris_fila.add(offset_gris as usize) = luminosidad as u8;
            }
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
    if img_color.empty() {
        panic!("¡Error! No se encontró el archivo 'lena.jpeg' en el directorio actual.");
    }
    let dimensiones = img_color.size()?;
    let filas = dimensiones.height;
    let columnas = dimensiones.width;
    let mut img_gris = Mat::new_rows_cols_with_default(filas, columnas, opencv::core::CV_8UC1, opencv::core::Scalar::all(0.0))?;

    // Ejecutamos la función
    // ============================
    procesar(&img_color, &mut img_gris, filas, columnas)?;
    
    Ok(())
}