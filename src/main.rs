use std::fs;
use std::io::{self, Write};

fn limpiar_texto(texto: &str) -> String {
    texto
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c.is_whitespace() {
                c.to_ascii_lowercase()
            } else {
                ' '
            }
        })
        .collect()
}

fn contar_palabra(texto: &str, palabra: &str) -> usize {
    texto
        .split_whitespace()
        .filter(|&w| w == palabra)
        .count()
}

fn main() {
    
    println!("El libro solo llega hasta el Capitulo 3");
    println!("Ingresa la palabra a buscar: ");
    io::stdout().flush().unwrap();

    let mut palabra = String::new();
    io::stdin().read_line(&mut palabra).expect("Error al leer");
    let palabra = palabra.trim().to_lowercase();

    let ruta = "libro.txt";

    let contenido = fs::read_to_string(ruta)
        .expect("No se pudo leer el archivo. Verifica que 'libro.txt' exista.");

    let texto_limpio = limpiar_texto(&contenido);
    let cantidad = contar_palabra(&texto_limpio, &palabra);

    println!("\nRESULTADO:");
    println!("La palabra '{}' aparece {} veces.", palabra, cantidad);
}