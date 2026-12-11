use rayon::prelude::*;
use std::hint::black_box;
use std::time::Instant;
use wide::f32x8;

const TAMANO: usize = 100_000_000; // 100 millones de elementos (~400 MB)

/// 1. Método Escalar (un solo núcleo, sin SIMD explícito)
fn calculo_escalar(datos: &[f32], salida: &mut [f32]) {
    for (x, y) in datos.iter().zip(salida.iter_mut()) {
        *y = (x * 2.5 + 1.0).sqrt();
    }
}

/// 2. Método Vectorizado (un solo núcleo, usando registros AVX2 de 256 bits -> 8 floats a la vez)
/// 2. Método Vectorizado (un solo núcleo, usando registros AVX2 de 256 bits -> 8 floats a la vez)
fn calculo_vectorizado(datos: &[f32], salida: &mut [f32]) {
    let factor = f32x8::splat(2.5);
    let suma = f32x8::splat(1.0);

    // Dividimos los slices en bloques exactos de 8 elementos
    let mut chunks_in = datos.chunks_exact(8);
    let mut chunks_out = salida.chunks_exact_mut(8);

    // Iteramos usando referencia mutable (&mut) para no consumir los iteradores
    for (in_chunk, out_chunk) in (&mut chunks_in).zip(&mut chunks_out) {
        // Cargamos 8 floats de golpe en un registro vectorial (256 bits)
        let v = f32x8::from(in_chunk);
        // Operamos sobre los 8 valores en paralelo dentro del mismo núcleo
        let res = (v * factor + suma).sqrt();
        // Volcamos los 8 resultados a memoria
        out_chunk.copy_from_slice(&res.to_array());
    }

    // Ahora sí, extraemos los elementos sobrantes (si TAMANO no fuera múltiplo de 8)
    let resto_in = chunks_in.remainder();
    let resto_out = chunks_out.into_remainder();

    for (x, y) in resto_in.iter().zip(resto_out.iter_mut()) {
        *y = (x * 2.5 + 1.0).sqrt();
    }
}

/// 3. Método Paralelizado (múltiples núcleos con Rayon)
fn calculo_paralelo(datos: &[f32], salida: &mut [f32]) {
    datos
        .par_iter()
        .zip(salida.par_iter_mut())
        .for_each(|(x, y)| {
            *y = (x * 2.5 + 1.0).sqrt();
        });
}

fn main() {
    // Inicializamos los vectores en el heap
    let datos: Vec<f32> = (0..TAMANO).map(|i| i as f32 * 0.01).collect();
    let mut salida = vec![0.0_f32; TAMANO];

    // --- Medición 1: Escalar ---
    let inicio = Instant::now();
    calculo_escalar(black_box(&datos), black_box(&mut salida));
    let t_escalar = inicio.elapsed();
    println!("1. Escalar (1 núcleo):        {:?}", t_escalar);

    // --- Medición 2: Vectorizado (SIMD) ---
    let inicio = Instant::now();
    calculo_vectorizado(black_box(&datos), black_box(&mut salida));
    let t_simd = inicio.elapsed();
    println!("2. Vectorizado (SIMD 1 core): {:?}", t_simd);

    // --- Medición 3: Paralelizado (Multi-core) ---
    let inicio = Instant::now();
    calculo_paralelo(black_box(&datos), black_box(&mut salida));
    let t_paralelo = inicio.elapsed();
    println!("3. Paralelo (Rayon):          {:?}", t_paralelo);
}
