// Capítulo 15.5: RefCell<T> e o Padrão de Mutabilidade Interior (Interior Mutability)

use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
enum List {
    Cons(Rc<RefCell<i32>>, Rc<List>),
    Nil,
}

use List::{Cons, Nil};

fn main() {
    println!("=== 15.5 RefCell<T> e Mutabilidade Interior ===");

    // RefCell permite mutar dados internos mesmo quando a referência externa é imutável,
    // checando as regras de empréstimo em TEMPO DE EXECUÇÃO (Runtime)
    let valor = Rc::new(RefCell::new(5));

    let a = Rc::new(Cons(Rc::clone(&valor), Rc::new(Nil)));

    let b = Cons(Rc::new(RefCell::new(3)), Rc::clone(&a));
    let c = Cons(Rc::new(RefCell::new(4)), Rc::clone(&a));

    // Modificando o valor contido em 'valor' compartilhado por a, b e c
    *valor.borrow_mut() += 10;

    println!("a após modificação com RefCell: {:?}", a);
    println!("b: {:?}", b);
    println!("c: {:?}", c);
}
