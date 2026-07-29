// Capítulo 16.1: Criando Threads em Rust (thread::spawn)

use std::thread;
use std::time::Duration;

fn main() {
    println!("=== 16.1 Concorrência com Threads ===");

    // Criando uma nova thread do sistema operacional
    let handle = thread::spawn(|| {
        for i in 1..5 {
            println!("Thread secundária número: {}", i);
            thread::sleep(Duration::from_millis(1));
        }
    });

    for i in 1..3 {
        println!("Thread principal número: {}", i);
        thread::sleep(Duration::from_millis(1));
    }

    // Aguarda a execução da thread secundária terminar (join)
    handle.join().unwrap();

    // Mover dados para a thread com a closure 'move'
    let v = vec![1, 2, 3];
    let handle2 = thread::spawn(move || {
        println!("Vetor capturado na thread 2: {:?}", v);
    });

    handle2.join().unwrap();
}
