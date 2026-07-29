// Capítulo 13.1: Closures - Funções Anônimas que Capturam o Ambiente

use std::thread;

fn main() {
    println!("=== 13.1 Closures em Rust ===");

    // Sintaxe básica de uma Closure
    let somar_um = |x: i32| -> i32 { x + 1 };
    println!("Closure somar_um(5): {}", somar_um(5));

    // Capturando o ambiente
    let x = 4;
    let igual_a_x = |z| z == x;
    println!("A closure capturou x=4. O valor 4 é igual a x? {}", igual_a_x(4));

    // Forçando a transferência de posse com a palavra-chave 'move'
    let lista = vec![1, 2, 3];
    println!("Antes de mover para a thread: {:?}", lista);

    thread::spawn(move || {
        println!("Vetor movido para outra thread via closure 'move': {:?}", lista);
    })
    .join()
    .unwrap();
}
