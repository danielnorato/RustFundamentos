// Capítulo 4.1: O Que É Ownership? (Regras de Posse, Move, Copy e Clone)

fn main() {
    println!("=== 4.1 O Que É Ownership? ===");

    // Regra 1: Cada valor em Rust tem um dono (owner).
    // Regra 2: Só pode haver um dono por vez.
    // Regra 3: Quando o dono sai de escopo, o valor é desalocado (Drop).

    {
        // s é válida a partir deste ponto
        let s = String::from("olá"); 
        println!("Variável s no escopo: {}", s);
    } // Aqui s sai de escopo e a função drop() é chamada automaticamente

    // --- MOVE vs CLONE vs COPY ---

    // 1. Move (Tipos alocados na Heap como String)
    let s1 = String::from("Rust");
    let s2 = s1; // Posse (Ownership) é MOVIDA de s1 para s2!
    // println!("{}", s1); // ERRO DE COMPILAÇÃO! s1 não é mais válida.
    println!("s2 recebeu a posse: {}", s2);

    // 2. Clone (Cópia profunda da Heap)
    let s3 = String::from("Linguagem");
    let s4 = s3.clone(); // Duplica os dados na heap
    println!("s3 original: {}, s4 clonada: {}", s3, s4);

    // 3. Copy (Tipos armazenados na Stack com a trait Copy, como i32)
    let x = 42;
    let y = x; // Cópia automática na stack
    println!("x = {}, y = {} (ambas válidas na stack)", x, y);

    // --- POSSE E FUNÇÕES ---
    let texto = String::from("Função");
    toma_posse(texto);
    // println!("{}", texto); // ERRO! 'texto' teve sua posse movida para a função toma_posse

    let numero = 100;
    faz_uma_copia(numero); // 'numero' é copiado (Copy trait)
    println!("numero continua válido: {}", numero);
}

fn toma_posse(uma_string: String) {
    println!("Recebeu a posse na função: {}", uma_string);
} // uma_string sai de escopo e drop() é executado!

fn faz_uma_copia(um_inteiro: i32) {
    println!("Recebeu cópia na função: {}", um_inteiro);
}
