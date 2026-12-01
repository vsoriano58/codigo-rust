use opencv::{
    core::{self, Mat, Point2f, Point3f, Range, Rect, Scalar, Vec3b, Vector},
    prelude::*,
    Result,
};

fn main() -> Result<()> {
    // =========================================================================
    // 1. CREACIÓN EXPLÍCITA DE MATRICES Y COLORES (Scalar)
    // =========================================================================
    // Creamos una matriz pequeña de 2x2 píxeles, 3 canales (BGR), rellena de ROJO puro
    let m = Mat::new_rows_cols_with_default(
        2,
        2,
        core::CV_8UC3,
        Scalar::new(0.0, 0.0, 255.0, 0.0), // B=0, G=0, R=255
    )?;
    println!("Matriz 2x2 roja:\n{:?}\n", m);

    // Aplicamos SHADOWING sobre 'm' para redimensionarla (4x4, 2 canales) y rellenarla de 255
    let mut m = Mat::new_rows_cols_with_default(4, 4, core::CV_8UC2, Scalar::all(0.0))?;
    m.set_to(&Scalar::new(255.0, 255.0, 0.0, 0.0), &core::no_array())?;
    println!("Matriz 'm' sombreada (4x4, 2 canales):\n{:?}\n", m);

    // =========================================================================
    // 2. INICIALIZADORES TIPO MATLAB (zeros, ones, eye)
    // =========================================================================
    // .to_mat()? materializa la expresión matricial en un objeto Mat real
    let identidad = Mat::eye(4, 4, core::CV_64F)?.to_mat()?;
    let unos = Mat::ones(2, 2, core::CV_32F)?.to_mat()?;
    let ceros = Mat::zeros(3, 3, core::CV_8UC1)?.to_mat()?;

    println!("Identidad 4x4: {:?}", identidad);
    println!("Unos 2x2: {:?}", unos);
    println!("Ceros 3x3: {:?}\n", ceros);

    // =========================================================================
    // 3. MATRICES PEQUEÑAS CON VALORES CONCRETOS (Kernels / Filtros)
    // =========================================================================
    // Muy útil para definir máscaras de convolución manualmente (ej. filtro de enfoque)
    let datos_kernel: [f64; 9] = [
         0.0, -1.0,  0.0,
        -1.0,  5.0, -1.0,
         0.0, -1.0,  0.0,
    ];
    // Creamos un Mat 1D desde el slice y le damos forma de 3x3 con reshape()
    let kernel = Mat::from_slice(&datos_kernel)?;
    let kernel = kernel.reshape(1, 3)?; // Shadowing: 1 canal, 3 filas
    println!("Kernel 3x3:\n{:?}\n", kernel);

    // =========================================================================
    // 4. COPIA SUPERFICIAL vs. COPIA PROFUNDA (Memoria compartida)
    // =========================================================================
    // Creamos una imagen negra de 100x100 en color
    let mut imagen = Mat::new_rows_cols_with_default(100, 100, core::CV_8UC3, Scalar::all(0.0))?;

    // COPIA SUPERFICIAL (clone): Crea una nueva cabecera que apunta a LOS MISMOS píxeles.
    // Es instantánea (O(1)), pero modificar una modifica la otra.
    let mut alias_imagen = imagen.clone();
    alias_imagen.set_to(&Scalar::new(255.0, 0.0, 0.0, 0.0), &core::no_array())?; // Pintamos de azul

    // Verificamos que 'imagen' también cambió a azul (B=255, G=0, R=0)
    let pixel_verificacion = *imagen.at_2d::<Vec3b>(0, 0)?;
    println!("Píxel (0,0) tras modificar copia superficial: {:?}", pixel_verificacion);

    // COPIA PROFUNDA (try_clone): Duplica tanto la cabecera como todos los píxeles en memoria.
    let mut copia_independiente = imagen.try_clone()?;
    copia_independiente.set_to(&Scalar::new(0.0, 255.0, 0.0, 0.0), &core::no_array())?; // Verde

    println!(
        "Original sigue azul: {:?} | Copia independiente es verde: {:?}\n",
        imagen.at_2d::<Vec3b>(0, 0)?,
        copia_independiente.at_2d::<Vec3b>(0, 0)?
    );

    // =========================================================================
    // 5. REGIONES DE INTERÉS (ROI - Region of Interest)
    // =========================================================================
    // Un ROI recorta una sub-ventana SIN copiar memoria. Si pintas en el ROI,
    // estás pintando directamente dentro de la imagen original.
    let rectangulo = Rect::new(10, 10, 50, 50); // x=10, y=10, ancho=50, alto=50
    let mut roi_rect = Mat::roi_mut(&mut imagen, rectangulo)?;
    roi_rect.set_to(&Scalar::new(0.0, 0.0, 255.0, 0.0), &core::no_array())?; // Cuadrado rojo dentro

    // También podemos crear un ROI usando rangos de filas y columnas
    let roi_rangos = Mat::rowscols(&imagen, &Range::all()?, &Range::new(1, 3)?)?;
    println!("Dimensiones del ROI por rangos: {:?}\n", roi_rangos.size()?);

    // =========================================================================
    // 6. MATRICES CON VALORES ALEATORIOS (randu)
    // =========================================================================
    let mut aleatoria = Mat::new_rows_cols_with_default(3, 2, core::CV_8UC3, Scalar::all(0.0))?;
    core::randu(&mut aleatoria, &Scalar::all(0.0), &Scalar::all(255.0))?;
    println!("Matriz aleatoria 3x2:\n{:?}\n", aleatoria);

    // =========================================================================
    // 7. PUNTOS 2D, 3D Y CONVERSIÓN DE VECTORES DE RUST
    // =========================================================================
    let p2d = Point2f::new(5.0, 1.0);
    let p3d = Point3f::new(2.0, 6.0, 7.0);
    println!("Punto 2D: (x={}, y={}) | Punto 3D: {:?}", p2d.x, p2d.y, p3d);

    // Convertir un Vec<f32> estándar de Rust a una matriz Mat de 1 columna
    let vec_rust: Vec<f32> = vec![std::f32::consts::PI, 2.0, 3.01];
    let mat_desde_vec = Mat::from_slice(&vec_rust)?;
    println!("Vec<f32> convertido a Mat: {:?}", mat_desde_vec.size()?);

    // Vector de puntos 2D usando la colección nativa de OpenCV (Vector<Point2f>)
    let mut lista_puntos: Vector<Point2f> = Vector::new();
    for i in 0..5 {
        lista_puntos.push(Point2f::new((i * 5) as f32, (i % 7) as f32));
    }
    println!("Vector<Point2f> de OpenCV: {:?}", lista_puntos);

    Ok(())
}
