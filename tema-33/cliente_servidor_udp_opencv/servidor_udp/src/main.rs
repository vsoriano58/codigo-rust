use tokio::net::UdpSocket;
use std::sync::Arc;
use tokio::sync::Mutex;
use std::collections::HashSet;
use std::net::SocketAddr;
use std::time::Duration;
use opencv::{prelude::*, videoio, imgcodecs, core::Vector};

const CHUNK_SIZE: usize = 60000; // Tamaño máximo por fragmento UDP para evitar desbordar el búfer UDP

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 Inicializando Servidor UDP de Streaming en el puerto 5555...");

    let socket = UdpSocket::bind("127.0.0.1:5555").await?;
    let socket_receptor = Arc::new(socket);
    let socket_emisor = Arc::clone(&socket_receptor);

    let clientes: Arc<Mutex<HashSet<SocketAddr>>> = Arc::new(Mutex::new(HashSet::new()));
    let clientes_emisor = Arc::clone(&clientes);

    // TAREA ASÍNCRONA: Captura de cámara y Emisión de Vídeo
    tokio::spawn(async move {
        // Inicializamos la cámara local (índice 0 por defecto)
        let mut camara = videoio::VideoCapture::new(0, videoio::CAP_ANY)
            .expect("❌ No se pudo abrir la cámara web");
        let mut frame = Mat::default();
        let mut frame_id: u32 = 0;

        loop {
            // Controlar los FPS del streaming de forma asíncrona (~30 FPS)
            tokio::time::sleep(Duration::from_millis(33)).await;

            // Leer frame de la cámara
            if let Ok(true) = camara.read(&mut frame) {
                if frame.empty() { continue; }

                // Comprimir el frame en formato JPEG
                let mut buffer_jpeg = Vector::<u8>::new();
                let params = Vector::<i32>::new(); // Parámetros por defecto
                if let Ok(true) = imgcodecs::imencode(".jpg", &frame, &mut buffer_jpeg, &params) {
                    let datos_jpeg = buffer_jpeg.to_vec();
                    frame_id += 1;

                    // Calcular la fragmentación
                    let total_bytes = datos_jpeg.len();
                    let total_chunks = ((total_bytes as f64) / (CHUNK_SIZE as f64)).ceil() as u32;

                    let lista_clientes = clientes_emisor.lock().await;
                    if !lista_clientes.is_empty() {
                        // Iterar y enviar cada fragmento
                        for chunk_idx in 0..total_chunks {
                            let inicio = (chunk_idx as usize) * CHUNK_SIZE;
                            let fin = std::cmp::min(inicio + CHUNK_SIZE, total_bytes);
                            let datos_chunk = &datos_jpeg[inicio..fin];

                            // Construir encabezado de 12 bytes (frame_id, chunk_idx, total_chunks)
                            let mut paquete = Vec::with_capacity(12 + datos_chunk.len());
                            paquete.extend_from_slice(&frame_id.to_be_bytes());
                            paquete.extend_from_slice(&chunk_idx.to_be_bytes());
                            paquete.extend_from_slice(&total_chunks.to_be_bytes());
                            paquete.extend_from_slice(datos_chunk);

                            // Enviar a todos los clientes suscritos
                            for cliente in lista_clientes.iter() {
                                let _ = socket_emisor.send_to(&paquete, cliente).await;
                            }
                        }
                    }
                }
            }
        }
    });

    // BUCLE PRINCIPAL: Escuchar registros "HOLA" / "ADIOS"
    let mut buffer = [0u8; 1024];
    loop {
        let (bytes_leidos, direccion_cliente) = socket_receptor.recv_from(&mut buffer).await?;
        let mensaje = String::from_utf8_lossy(&buffer[..bytes_leidos]).trim().to_string();

        if mensaje == "HOLA" {
            let mut lista_clientes = clientes.lock().await;
            if lista_clientes.insert(direccion_cliente) {
                println!("➕ Nuevo espectador registrado: {}", direccion_cliente);
            }
        } else if mensaje == "ADIOS" {
            let mut lista_clientes = clientes.lock().await;
            if lista_clientes.remove(&direccion_cliente) {
                println!("➖ Espectador desconectado: {}", direccion_cliente);
            }
        }
    }
}
