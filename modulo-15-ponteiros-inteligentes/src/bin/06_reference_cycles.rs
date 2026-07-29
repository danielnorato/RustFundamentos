// Capítulo 15.6: Prevenindo Ciclos de Referência Vazadores de Memória usando Weak<T>

use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct No {
    valor: i32,
    pai: RefCell<Weak<No>>, // Weak impede ciclos de referência!
    filhos: RefCell<Vec<Rc<No>>>,
}

fn main() {
    println!("=== 15.6 Prevenindo Ciclos de Referência com Weak<T> ===");

    let folha = Rc::new(No {
        valor: 3,
        pai: RefCell::new(Weak::new()),
        filhos: RefCell::new(vec![]),
    });

    println!("Strong count da folha: {}, Weak count: {}", Rc::strong_count(&folha), Rc::weak_count(&folha));

    {
        let galho = Rc::new(No {
            valor: 5,
            pai: RefCell::new(Weak::new()),
            filhos: RefCell::new(vec![Rc::clone(&folha)]),
        });

        *folha.pai.borrow_mut() = Rc::downgrade(&galho); // Converte Rc -> Weak

        println!("Strong count do galho: {}, Weak count: {}", Rc::strong_count(&galho), Rc::weak_count(&galho));
        println!("Strong count da folha: {}, Weak count: {}", Rc::strong_count(&folha), Rc::weak_count(&folha));
    }

    // Galho saiu de escopo e foi desalocado com sucesso sem vazar memória!
    println!("Pai da folha após galho sair de escopo: {:?}", folha.pai.borrow().upgrade());
    println!("Strong count da folha final: {}", Rc::strong_count(&folha));
}
