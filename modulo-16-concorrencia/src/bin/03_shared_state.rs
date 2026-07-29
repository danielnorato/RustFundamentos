// Capítulo 16.3: Concorrência com Estado Compartilhado (Arc<T> e Mutex<T>)

use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    println!("=== 16.3 Estado Compartilhado (Arc<Mutex<T>>) ===");

    // Arc (Atomic Reference Counting) é seguro para ser compartilhado entre múltiplas THREADS!
    // Mutex (Mutual Exclusion) garante que apenas uma thread acesse o valor por vez.
    let contador = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let contador_clone = Arc::clone(&contador);
        let handle = thread::spawn(move || {
            let mut num = contador_clone.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Resultado final do contador compartilhado: {}", *contador.lock().unwrap());
}
