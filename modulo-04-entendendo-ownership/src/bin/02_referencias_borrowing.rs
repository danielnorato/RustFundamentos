// Capítulo 4.2: Referências e Borrowing (Empréstimo Imutável e Mutável)

fn main() {
    println!("=== 4.2 Referências e Borrowing ===");

    // 1. Referência Imutável (&T)
    let s1 = String::from("Conceito de Borrowing");
    let len = calcular_tamanho(&s1); // Empresta s1 sem transferir a posse
    println!("O tamanho de '{}' é {}.", s1, len);

    // 2. Referência Mutável (&mut T)
    let mut s2 = String::from("Olá");
    modificar_string(&mut s2);
    println!("String modificada: {}", s2);

    // --- REGRAS DE REFERÊNCIAS ---
    // Regra A: Você pode ter qualquer número de referências imutáveis (&T) OU exatamente UMA referência mutável (&mut T) por vez.
    // Regra B: Referências devem ser sempre válidas (Sem ponteiros soltos / Dangling Pointers).

    let mut s3 = String::from("Regra das Referências");
    let r1 = &s3; // Imutável 1
    let r2 = &s3; // Imutável 2
    println!("r1: {}, r2: {}", r1, r2);
    // NLL (Non-Lexical Lifetimes): r1 e r2 deixam de ser usadas aqui

    let r3 = &mut s3; // Agora referência mutável é permitida!
    r3.push_str(" -> Sucesso!");
    println!("r3 mutável: {}", r3);
}

fn calcular_tamanho(s: &String) -> usize {
    s.len()
} // s sai de escopo, mas como não tinha a posse, nada é destruído!

fn modificar_string(s: &mut String) {
    s.push_str(", Mundo!");
}
