use std::time::Duration;
use tokio::time::sleep;
use tokio::sync::watch;
use std::io::{self, BufRead};

#[tokio::main]
async fn main() {
    // Creamos un canal para enviar el estado de la Entrada (empieza en false)
    let (tx, rx) = watch::channel(false);

    // TAREA 1: Escuchar el teclado en segundo plano (Hilo independiente)
    tokio::spawn(async move {
        let stdin = io::stdin();
        let mut lineas = stdin.lock().lines();
        
        println!("INFO: Presiona ENTER para alternar la Entrada (True/False)");

        while let Some(Ok(_)) = lineas.next() {
            // Leemos el valor actual y lo invertimos
            let valor_actual = *tx.borrow();
            let nuevo_valor = !valor_actual;
            
            // Enviamos el nuevo valor al bucle principal
            let _ = tx.send(nuevo_valor);
            println!("\n[TECLADO] -> Has cambiado la Entrada a: {}", nuevo_valor);
        }
    });

    // TAREA 2: El bucle principal (El lazo de control del PLC)
    let mut receptor_entrada = rx;
    let mut salida = false;

    loop {
        // 1. Leer la variable de Entrada desde el canal
        let entrada = *receptor_entrada.borrow_and_update();

        // 2. Lógica del PLC: "La salida sigue a la entrada"
        salida = entrada;

        // 3. Mostrar el estado de las variables
        print!("\r[PLC SIMULADO] Entrada: {} | Salida: {} ", entrada, salida);
        
        // Simulamos el tiempo de ciclo del PLC (ej. 100ms) para no saturar la CPU
        sleep(Duration::from_millis(100)).await;
    }
}
