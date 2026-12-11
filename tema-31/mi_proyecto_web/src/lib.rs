use wasm_bindgen::prelude::*;

// Esta macro le dice al compilador que exporte la función al mundo exterior (HTML/JS)
#[wasm_bindgen]
pub fn saludar_desde_rust(nombre: &str) -> String {
    format!("¡Hola {}, bienvenido a la frontera de WebAssembly desde Rust!", nombre)
}
