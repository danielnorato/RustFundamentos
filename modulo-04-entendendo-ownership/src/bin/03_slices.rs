// Capítulo 4.3: O Tipo Slice (Fatias de Strings e Arrays)

fn main() {
    println!("=== 4.3 Slices ===");

    let s = String::from("Olá Mundo Rust");

    // String Slices (&str) apontam para uma sequência contígua de elementos
    let ola = &s[0..4];  // Fatia do índice 0 até 3 (4 é exclusivo)
    let mundo = &s[5..10];

    println!("Fatia 1: '{}'", ola);
    println!("Fatia 2: '{}'", mundo);

    let primeira_palavra = encontrar_primeira_palavra(&s);
    println!("Primeira palavra de '{}' é: '{}'", s, primeira_palavra);

    // Slices de Arrays
    let a = [1, 2, 3, 4, 5];
    let fatia_array: &[i32] = &a[1..3];
    println!("Fatia do array: {:?}", fatia_array);
}

// Retornar &str é idiomático em Rust pois aceita tanto &String quanto literais &str
fn encontrar_primeira_palavra(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}
