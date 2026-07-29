// Capítulo 15.2: A Trait Deref e Deref Coercion

use std::ops::Deref;

struct MeuBox<T>(T);

impl<T> MeuBox<T> {
    fn new(x: T) -> MeuBox<T> {
        MeuBox(x)
    }
}

// Implementando Deref para permitir o operador * (desreferenciamento)
impl<T> Deref for MeuBox<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

fn saudar(nome: &str) {
    println!("Olá, {}!", nome);
}

fn main() {
    println!("=== 15.2 Trait Deref e Deref Coercion ===");

    let x = 5;
    let y = MeuBox::new(x);

    assert_eq!(5, x);
    assert_eq!(5, *y); // *y é convertido pelo compilador em *(y.deref())

    // Deref Coercion automática: Converte &MeuBox<String> -> &String -> &str
    let m = MeuBox::new(String::from("Rustacean"));
    saudar(&m);
}
