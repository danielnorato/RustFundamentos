// Capítulo 19.3: Tipos Avançados (Type Aliases, Never Type !, Dynamically Sized Types str)

// 1. Type Aliases (Sinônimos de Tipos)
type Kilometros = i32;

// 2. Ponteiros de Função vs Closures
fn adicionar_um(x: i32) -> i32 {
    x + 1
}

fn do_twice(f: fn(i32) -> i32, arg: i32) -> i32 {
    f(arg) + f(arg)
}

fn main() {
    println!("=== 19.3 Tipos Avançados ===");

    let x: i32 = 5;
    let y: Kilometros = 5;
    println!("Type Alias Kilometros: x + y = {}", x + y);

    let resposta = do_twice(adicionar_um, 5);
    println!("Ponteiro de função do_twice: {}", resposta);
}
