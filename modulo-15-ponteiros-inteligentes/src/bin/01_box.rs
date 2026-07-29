// Capítulo 15.1: Box<T> Aponta para Dados no Heap

// Tipos recursivos (como Cons List) exigem Box<T> para que o compilador saiba o tamanho exato na Stack
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use List::{Cons, Nil};

fn main() {
    println!("=== 15.1 Box<T> no Heap ===");

    // Aloca um i32 no Heap
    let b = Box::new(5);
    println!("Valor apontado pelo Box b: {}", b);

    // Criando uma lista ligada recursiva com Box
    let lista = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    println!("Lista encadeada recursiva criada no Heap com sucesso!");
}
