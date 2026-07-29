// Capítulo 5.2: Um Exemplo de Programa que Usa Structs e a Trait Debug

#[derive(Debug)] // Ativa a formatação de depuração {:?} para a struct
struct Retangulo {
    largura: u32,
    altura: u32,
}

fn main() {
    println!("=== 5.2 Exemplo de Programa com Structs ===");

    let ret1 = Retangulo {
        largura: 30,
        altura: 50,
    };

    println!("A área do retângulo é {} pixels quadrados.", area(&ret1));

    // Exibindo a struct inteira via especificador de depuração {:?} ou {:#?}
    println!("Retângulo em modo debug simples: {:?}", ret1);
    println!("Retângulo em modo debug formatado:\n{:#?}", ret1);
}

fn area(retangulo: &Retangulo) -> u32 {
    retangulo.largura * retangulo.altura
}
