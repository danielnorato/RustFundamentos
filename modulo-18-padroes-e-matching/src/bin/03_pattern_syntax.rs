// Capítulo 18.3: Sintaxe Completa de Padrões (Or |, Ranges ..=, Desestruturação, Guards, @ Bindings)

struct Ponto {
    x: i32,
    y: i32,
}

enum Mensagem {
    Mover { x: i32, y: i32 },
    Hello { id: i32 },
}

fn main() {
    println!("=== 18.3 Sintaxe Avançada de Padrões ===");

    // 1. Múltiplos Padrões com operador Ou |
    let x = 1;
    match x {
        1 | 2 => println!("Um ou dois"),
        _ => println!("Outro"),
    }

    // 2. Intervalos de Valores com ..=
    let y = 5;
    match y {
        1..=5 => println!("Entre 1 e 5 (inclusivo)"),
        _ => println!("Fora do intervalo"),
    }

    // 3. Desestruturando Structs
    let p = Ponto { x: 0, y: 7 };
    let Ponto { x: a, y: b } = p;
    println!("Pontos desestruturados: a={}, b={}", a, b);

    // 4. Match Guards (Condições extra no match)
    let num = Some(4);
    match num {
        Some(x) if x % 2 == 0 => println!("Número par: {}", x),
        Some(x) => println!("Número ímpar: {}", x),
        None => (),
    }

    // 5. Vincular com @ Bindings
    let msg = Mensagem::Hello { id: 5 };
    match msg {
        Mensagem::Hello {
            id: id_variavel @ 3..=7,
        } => println!("Encontrado id no intervalo com @ binding: {}", id_variavel),
        _ => (),
    }
}
