// Capítulo 3.2: Tipos de Dados (Escalares e Compostos)

fn main() {
    println!("=== 3.2 Tipos de Dados ===");

    // --- TIPOS ESCALARES ---
    // 1. Inteiros (i8, i16, i32, i64, i128, isize | u8, u16, u32, u64, u128, usize)
    let inteiro_sinal: i32 = -42;
    let inteiro_sem_sinal: u32 = 100;
    println!("Inteiros: {} e {}", inteiro_sinal, inteiro_sem_sinal);

    // 2. Ponto Flutuante (f32, f64)
    let ponto_flutuante_f64 = 2.0; // Padrão é f64
    let ponto_flutuante_f32: f32 = 3.14;
    println!("Floats: {} e {}", ponto_flutuante_f64, ponto_flutuante_f32);

    // 3. Booleano (bool)
    let eh_verdadeiro: bool = true;
    println!("Booleano: {}", eh_verdadeiro);

    // 4. Caractere (char) - Representa um Unicode Scalar Value (4 bytes)
    let letra: char = 'Z';
    let emoji: char = '🦀';
    println!("Chars: {} e {}", letra, emoji);

    // --- TIPOS COMPOSTOS ---
    // 1. Tuplas (Tamanho fixo, tipos diferentes)
    let tupla: (i32, f64, char) = (500, 6.4, 'R');
    let (x, y, z) = tupla; // Desestruturação
    println!("Tupla desestruturada: x={}, y={}, z={}", x, y, z);
    println!("Acesso direto por índice na tupla: {}", tupla.0);

    // 2. Arrays / Matrizes (Tamanho fixo, mesmo tipo)
    let array: [i32; 5] = [1, 2, 3, 4, 5];
    let array_repetido = [3; 4]; // [3, 3, 3, 3]
    println!("Primeiro elemento do array: {}", array[0]);
    println!("Tamanho do array repetido: {}", array_repetido.len());
}
