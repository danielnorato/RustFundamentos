// Capítulo 15.4: Rc<T> (Reference Counted Smart Pointer)

use std::rc::Rc;

enum List {
    Cons(i32, Rc<List>),
    Nil,
}

use List::{Cons, Nil};

fn main() {
    println!("=== 15.4 Rc<T> - Contagem de Referências ===");

    let a = Rc::new(Cons(5, Rc::new(Cons(10, Rc::new(Nil)))));
    println!("Contador após criar a: {}", Rc::strong_count(&a));

    // Rc::clone incrementa o contador sem copiar os dados profundos
    let _b = Cons(3, Rc::clone(&a));
    println!("Contador após criar b apontando para a: {}", Rc::strong_count(&a));

    {
        let _c = Cons(4, Rc::clone(&a));
        println!("Contador após criar c apontando para a: {}", Rc::strong_count(&a));
    }

    println!("Contador após c sair de escopo: {}", Rc::strong_count(&a));
}
