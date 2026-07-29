// Capítulo 3.5: Controle de Fluxo (if/else, loop, while, for)

fn main() {
    println!("=== 3.5 Controle de Fluxo ===");

    // 1. Condicional if/else (A condição deve ser obrigatoriamente do tipo bool)
    let numero = 6;
    if numero % 4 == 0 {
        println!("Divisível por 4");
    } else if numero % 3 == 0 {
        println!("Divisível por 3");
    } else {
        println!("Não divisível por 4 ou 3");
    }

    // 2. Usando if em uma atribuição 'let'
    let condicao = true;
    let valor = if condicao { 5 } else { 6 };
    println!("Valor atribuído via if: {}", valor);

    // 3. Repetição com 'loop' e retorno de valor via 'break'
    let mut contador = 0;
    let resultado_loop = loop {
        contador += 1;
        if contador == 10 {
            break contador * 2; // Retorna valor a partir do loop
        }
    };
    println!("Resultado retornado do loop: {}", resultado_loop);

    // 4. Repetição condicional com 'while'
    let mut numero_while = 3;
    while numero_while != 0 {
        println!("While: {}!", numero_while);
        numero_while -= 1;
    }
    println!("While finalizado!");

    // 5. Repetição de coleções com 'for' (Forma mais segura e rápida em Rust)
    let elementos = [10, 20, 30, 40, 50];
    for elemento in elementos {
        println!("Elemento do array: {}", elemento);
    }

    // Usando for com Range (intervalo)
    for numero in (1..4).rev() {
        println!("Contagem regressiva: {}!", numero);
    }
}
