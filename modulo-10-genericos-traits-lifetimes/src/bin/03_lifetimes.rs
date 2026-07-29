// Capítulo 10.3: Validando Referências com Lifetimes ('a)

// A anotação de lifetime 'a indica que a referência retornada viverá
// tanto tempo quanto o MENOR dos lifetimes entre x e y!
fn maior_string<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// Struct armazenando referências com Lifetime Annotations
struct ImportanteExerto<'a> {
    parte: &'a str,
}

fn main() {
    println!("=== 10.3 Lifetimes (Tempos de Vida) em Rust ===");

    let string1 = String::from("string longa");
    let string2 = "curta";

    let resultado = maior_string(string1.as_str(), string2);
    println!("A maior string é: '{}'", resultado);

    let romance = String::from("Chame-me de Ishmael. Há alguns anos...");
    let primeira_sentenca = romance.split('.').next().expect("Não foi possível encontrar '.'");
    
    let i = ImportanteExerto {
        parte: primeira_sentenca,
    };
    println!("Excerto da struct com lifetime: '{}'", i.parte);
}
