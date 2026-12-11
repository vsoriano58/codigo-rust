use std::thread;
use std::time::Duration;
// Importamos herramientas para leer el teclado sin bloquear el ciclo del PLC
use crossterm::event::{self, Event, KeyCode};

struct ImagenEntradas {
    pulsadores: [bool; 2],
    interruptores: [bool; 8],
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct ImagenSalidas {
    leds: [bool; 8],
}

// Ahora pasamos las entradas para MODIFICARLAS según el teclado, no con valores fijos
fn simular_entradas_teclado(entradas: &mut ImagenEntradas) {
    // Comprobamos si hay algún evento de teclado listo en la cola (espera 0 milisegundos, no bloquea)
    if event::poll(Duration::from_millis(0)).unwrap() {
        if let Event::Key(key_event) = event::read().unwrap() {
            // Evaluamos qué tecla se pulsó
            match key_event.code {
                // Si pulsas números del 0 al 7, invertimos (Toggle) el interruptor correspondiente
                KeyCode::Char('0') => entradas.interruptores[0] = !entradas.interruptores[0],
                KeyCode::Char('1') => entradas.interruptores[1] = !entradas.interruptores[1],
                KeyCode::Char('2') => entradas.interruptores[2] = !entradas.interruptores[2],
                KeyCode::Char('3') => entradas.interruptores[3] = !entradas.interruptores[3],
                KeyCode::Char('4') => entradas.interruptores[4] = !entradas.interruptores[4],
                KeyCode::Char('5') => entradas.interruptores[5] = !entradas.interruptores[5],
                KeyCode::Char('6') => entradas.interruptores[6] = !entradas.interruptores[6],
                KeyCode::Char('7') => entradas.interruptores[7] = !entradas.interruptores[7],
                KeyCode::Char('q') => {
                    println!("\nApagando simulador de PLC...");
                    std::process::exit(0);
                }
                _ => {} // Ignorar cualquier otra tecla
            }
        }
    }
} 

fn ejecutar_logica(entradas: &ImagenEntradas, salidas: &mut ImagenSalidas) {
    // Los LEDs reflejan el estado de los interruptores
    salidas.leds = entradas.interruptores;
}

// Eliminamos el filtro de "num_ciclo == 1" para ver los cambios en tiempo real
fn actualizar_salidas(salidas: &ImagenSalidas, num_ciclo: u32) {
    // Imprime una línea limpia actualizando el estado de los LEDs en el ciclo actual
    print!("\r[Ciclo: {:05}] LEDs: {:?}", num_ciclo, salidas.leds);
    use std::io::Write;
    std::io::stdout().flush().unwrap(); // Fuerza a la consola a mostrar la línea inmediatamente
}

fn main() {
    // Inicialización (Todos los interruptores empiezan en FALSE)
    let mut entradas = ImagenEntradas { pulsadores: [false; 2], interruptores: [false; 8] };
    let mut salidas = ImagenSalidas { leds: [false; 8] };

    println!("Iniciando ciclo de control del PLC...");
    println!("Instrucciones: Pulsa las teclas del [0 al 7] para conmutar interruptores. Pulsa [q] para salir.\n");

    let mut num_ciclo: u32 = 0; // <- Corregido a u32 para evitar el Panic

    loop {
        num_ciclo += 1;

        // --- FASE 1: Leer teclado sin bloquear ---
        simular_entradas_teclado(&mut entradas); 

        // --- FASE 2: Lógica del programa ---
        ejecutar_logica(&entradas, &mut salidas);

        // --- FASE 3: Volcar a salidas en la consola ---
        actualizar_salidas(&salidas, num_ciclo);

        // --- FASE 4: Tiempo de ciclo (100ms) ---
        thread::sleep(Duration::from_millis(100));
    }
}
