// Capítulo 13.2: Iteradores - Processando Séries de Elementos de Forma Declarativa

fn main() {
    println!("=== 13.2 Iteradores em Rust ===");

    let v1 = vec![1, 2, 3];

    // Iteradores em Rust são LAZY (preguiçosos): nada acontece até consumir o iterador!
    let v1_iter = v1.iter();

    for val in v1_iter {
        println!("Valor do iterador: {}", val);
    }

    // Métodos Consumidores do Iterador (ex: sum)
    let total: i32 = v1.iter().sum();
    println!("Soma total consumindo o iterador: {}", total);

    // Adaptadores de Iteradores (ex: map, filter, collect)
    let v2: Vec<i32> = vec![1, 2, 3, 4, 5, 6];

    let pares_dobrados: Vec<i32> = v2.iter()
        .filter(|&x| x % 2 == 0) // Filtra apenas pares
        .map(|x| x * 2)         // Dobra o valor
        .collect();             // Coleciona de volta em um Vec

    println!("Pares dobrados via pipeline de iterador: {:?}", pares_dobrados);
}
