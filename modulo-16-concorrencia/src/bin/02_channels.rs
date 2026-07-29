// Capítulo 16.2: Transmissão de Mensagens via Canais (mpsc - Multiple Producer, Single Consumer)

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    println!("=== 16.2 Transmissão de Mensagens com mpsc ===");

    // Criando um canal (tx = transmitter, rx = receiver)
    let (tx, rx) = mpsc::channel();

    // Clonando o transmissor para ter MÚLTIPLOS produtores
    let tx1 = tx.clone();
    thread::spawn(move || {
        let vals = vec![
            String::from("olá"),
            String::from("da"),
            String::from("thread 1"),
        ];

        for val in vals {
            tx1.send(val).unwrap();
            thread::sleep(Duration::from_millis(500));
        }
    });

    thread::spawn(move || {
        let vals = vec![
            String::from("mais"),
            String::from("mensagens"),
            String::from("da thread 2"),
        ];

        for val in vals {
            tx.send(val).unwrap();
            thread::sleep(Duration::from_millis(500));
        }
    });

    // O receptor pode ser tratado como um iterador!
    for recebido in rx {
        println!("Mensagem recebida no canal: {}", recebido);
    }
}
