mod mas_seguro;
mod tipico_rust;
mod mas_rapido;

use opencv::Result;
use std::io::{self, Write}; // Para leer del teclado y limpiar el buffer de pantalla

fn main() -> Result<()> {
    println!("====================================================");
    println!("          MÉTODOS DE ESCANEO EN OPENCV              ");
    println!("====================================================");
    println!("1 -> Ejecutar Método Más Seguro");
    println!("2 -> Ejecutar Método Típico de Rust");
    println!("3 -> Ejecutar Método Más Rápido (Unsafe)");
    println!("====================================================");
    print!("Selecciona una opción (1-3): ");
    
    // Obligamos a la consola a mostrar el texto del "print!" inmediatamente
    io::stdout().flush().unwrap();

    // Leemos la entrada del usuario
    let mut opcion = String::new();
    io::stdin().read_line(&mut opcion).unwrap();

    // Usamos match para decidir qué módulo ejecutar sin comentar nada
    match opcion.trim() {
        "1" => {
            println!("\n[INFO] Iniciando método MÁS SEGURO...\n");
            mas_seguro::main()?;
        }
        "2" => {
            println!("\n[INFO] Iniciando método TÍPICO DE RUST...\n");
            tipico_rust::main()?;
        }
        "3" => {
            println!("\n[INFO] Iniciando método MÁS RÁPIDO (UNSAFE)...\n");
            mas_rapido::main()?;
        }
        _ => {
            println!("\n[ERROR] Opción no válida. Por favor, ejecuta de nuevo.");
        }
    }

    Ok(())
}
