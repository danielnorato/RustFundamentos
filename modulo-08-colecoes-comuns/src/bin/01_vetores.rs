// Capítulo 8.1: Coleções Comuns - Vetores (Vec<T>)

#[derive(Debug)]
enum PlanilhaCelula {
    Int(i32),
    Float(f64),
    Texto(String),
}

fn main() {
    println!("=== 8.1 Vetores (Vec<T>) ===");

    // Criando um vetor com a macro vec!
    let mut v: Vec<i32> = vec![1, 2, 3];
    v.push(4);
    v.push(5);

    // Lendo elementos de um vetor: Sintaxe de colchetes [] vs método .get()
    let terceiro: &i32 = &v[2];
    println!("O terceiro elemento é: {}", terceiro);

    // Usar .get() retorna Option<&T>, prevenindo acidentes de index out of bounds
    match v.get(10) {
        Some(elemento) => println!("Elemento no índice 10: {}", elemento),
        None => println!("Índice 10 não existe no vetor."),
    }

    // Iterando e modificando valores em um vetor
    for i in &mut v {
        *i += 50; // Desreferenciamento com * para alterar o valor
    }

    println!("Vetor modificado: {:?}", v);

    // Armazenando diferentes tipos usando Enums em um vetor
    let linha_planilha = vec![
        PlanilhaCelula::Int(3),
        PlanilhaCelula::Texto(String::from("Azul")),
        PlanilhaCelula::Float(10.12),
    ];

    println!("Linha da planilha com múltiplos tipos: {:?}", linha_planilha);
}
