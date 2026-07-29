// Capítulo 8.2: Armazenando Texto Codificado em UTF-8 com Strings

fn main() {
    println!("=== 8.2 Strings em Rust ===");

    // Criando strings
    let mut s1 = String::new();
    s1.push_str("Olá ");
    let s2 = "Mundo".to_string();

    // Concatenação com operador + (Consome a primeira string!)
    let s3 = s1 + &s2; // s1 foi movida, não pode mais ser usada!
    println!("Concatenação com +: {}", s3);

    // Concatenação conveniente com format! (Não toma posse)
    let s1_nova = String::from("tic");
    let s2_nova = String::from("tac");
    let s3_nova = String::from("toe");

    let s_formatada = format!("{}-{}-{}", s1_nova, s2_nova, s3_nova);
    println!("Formatada: {}", s_formatada);

    // UTF-8 e Iteração sobre Strings (Rust não suporta indexação s[0] em Strings!)
    let hello_pt = String::from("Olá");
    let hello_ru = String::from("Здравствуйте"); // Caracteres em cirílico ocupam 2 bytes cada

    println!("Iterando sobre os caracteres (chars):");
    for c in hello_pt.chars() {
        print!("{} ", c);
    }
    println!();

    println!("Iterando sobre os bytes brutos:");
    for b in hello_ru.bytes() {
        print!("{} ", b);
    }
    println!();
}
