use std::thread;
use std::time::Duration;

/*
    Esel proyecto inicial. No permite interacción desde el teclado.
    Símplemente copiaba el estado fijo de las entradas en las salidas.
*/

// 1. Definimos las Imágenes de Proceso (Estructuras de datos)
struct ImagenEntradas {
    pulsadores: [bool; 2],
    interruptores: [bool; 8],
}
#[derive(Debug, Clone, Copy, PartialEq)]
struct ImagenSalidas {
    leds: [bool; 8],
}

 fn simular_entradas(entradas: &mut ImagenEntradas){
    entradas.pulsadores[0] = true;
    entradas.pulsadores[1] = false;

    entradas.interruptores[0] = true;
    entradas.interruptores[1] = true;
    entradas.interruptores[2] = true;
    entradas.interruptores[3] = true;
    entradas.interruptores[4] = false;
    entradas.interruptores[5] = false;
    entradas.interruptores[6] = false;
    entradas.interruptores[7] = false;
 } 

 fn ejecutar_logica(entradas: &ImagenEntradas, salidas: &mut ImagenSalidas){
    salidas.leds = entradas.interruptores;
 }

 fn actualizar_salidas(salidas: &ImagenSalidas, num_ciclo: u32){
    if num_ciclo == 1 {
        println!("{:?}",salidas.leds);
    }
   
 }

fn main() {
    // Inicialización
    let mut entradas = ImagenEntradas { pulsadores: [false; 2], interruptores: [false; 8] };
    let mut salidas = ImagenSalidas { leds: [false; 8] };

    println!("Iniciando ciclo de control...");

    let mut num_ciclo: u32 = 0;

    loop {
        num_ciclo += 1;
        // --- FASE 1: Leer entradas ---
        // Aquí, en el Modo Hardware leerías los GPIOs.
        // En el Modo Simulación, puedes hardcodearlo o leer del teclado/archivo.
        simular_entradas(&mut entradas); 

        // --- FASE 2: Lógica del programa ---
        // Tu lógica de control que decide qué LEDs se encienden
        ejecutar_logica(&entradas, &mut salidas);

        // --- FASE 3: Volcar a salidas ---
        // Aquí escribirías en los GPIOs de los LEDs. En simulación, imprimes por consola.
        actualizar_salidas(&salidas, num_ciclo);

        // --- FASE 4: Tiempo de ciclo (Ej: 100ms / 10Hz) ---
        thread::sleep(Duration::from_millis(100));
    }
}