// Capítulo 18.1: Todos os Lugares Onde Padrões Podem Ser Usados

fn main() {
    println!("=== 18.1 Onde Padrões Podem Ser Usados ===");

    // 1. Armazém match
    let valor = Some(5);
    match valor {
        Some(x) => println!("match: {}", x),
        None => (),
    }

    // 2. if let
    if let Some(x) = valor {
        println!("if let: {}", x);
    }

    // 3. while let
    let mut pilha = vec![1, 2, 3];
    while let Some(topo) = pilha.pop() {
        println!("while let desempilhando: {}", topo);
    }

    // 4. loops for
    let v = vec!['a', 'b', 'c'];
    for (indice, valor) in v.iter().enumerate() {
        println!("for com desestruturação de tupla: índice {} = {}", indice, valor);
    }

    // 5. Atribuições let (let PATTERN = EXPRESSION;)
    let (a, b, c) = (1, 2, 3);
    println!("Atribuição let desestruturada: a={}, b={}, c={}", a, b, c);

    // 6. Parâmetros de Função
    imprimir_coordenadas(&(3, 5));
}

fn imprimir_coordenadas(&(x, y): &(i32, i32)) {
    println!("Coordenadas passadas por padrão na função: ({}, {})", x, y);
}
