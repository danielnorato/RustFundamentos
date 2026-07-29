// Capítulo 2: Jogo de Adivinhação (Guessing Game Tutorial)
// Demonstração de: Entrada de Usuário, Importação de Crates (rand),
// Tratamento de Resultado (Ordering, match, Result/expect), Mutabilidade e Loops.

use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("=== Jogo de Adivinhação ===");

    // Gera um número secreto entre 1 e 100
    let numero_secreto = rand::thread_rng().gen_range(1..=100);

    println!("Um número entre 1 e 100 foi gerado!");

    loop {
        println!("Por favor, digite o seu palpite:");

        // Em Rust, variáveis são imutáveis por padrão. 'mut' torna a variável mutável.
        let mut chute = String::new();

        // Lendo entrada do teclado através da biblioteca std::io
        io::stdin()
            .read_line(&mut chute)
            .expect("Falha ao ler a linha");

        // Convertendo a String lida para inteiro u32 com tratamento de erros (match)
        let chute: u32 = match chute.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Por favor, digite um número válido!");
                continue;
            }
        };

        println!("Você chutou: {}", chute);

        // Comparando o chute com o número secreto usando o enum Ordering
        match chute.cmp(&numero_secreto) {
            Ordering::Less => println!("Muito baixo! Tente novamente."),
            Ordering::Greater => println!("Muito alto! Tente novamente."),
            Ordering::Equal => {
                println!("🎉 Parabéns! Você acertou o número secreto ({})!", numero_secreto);
                break;
            }
        }
    }
}
