// Capítulo 10.1: Tipos Genéricos de Dados em Funções, Structs e Enums

// Struct Genérica com dois parâmetros de tipo
struct Ponto<T, U> {
    x: T,
    y: U,
}

impl<T, U> Ponto<T, U> {
    fn x(&self) -> &T {
        &self.x
    }
}

// Encontra o maior elemento em uma lista usando Generics e Trait Bound PartialOrd
fn maior<T: PartialOrd>(lista: &[T]) -> &T {
    let mut maior = &lista[0];

    for item in lista {
        if item > maior {
            maior = item;
        }
    }

    maior
}

fn main() {
    println!("=== 10.1 Tipos Genéricos de Dados ===");

    let lista_numeros = vec![34, 50, 25, 100, 65];
    let resultado = maior(&lista_numeros);
    println!("O maior número é {}", resultado);

    let lista_char = vec!['y', 'm', 'a', 'q'];
    let resultado_char = maior(&lista_char);
    println!("O maior caractere é {}", resultado_char);

    let ponto_misto = Ponto { x: 5, y: 10.4 };
    println!("Ponto genérico x: {}", ponto_misto.x());
}
