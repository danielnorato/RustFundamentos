// Capítulo 3.1: Variáveis, Mutabilidade, Constantes e Sombreamento (Shadowing)

const TRES_HORAS_EM_SEGUNDOS: u32 = 60 * 60 * 3; // Constante precisa de tipo explícito

fn main() {
    println!("=== 3.1 Variáveis e Mutabilidade ===");

    // 1. Imutabilidade por padrão
    let x = 5;
    println!("O valor de x é: {}", x);

    // 2. Mutabilidade explícita
    let mut y = 10;
    println!("Valor inicial de y: {}", y);
    y = 15;
    println!("Valor alterado de y: {}", y);

    // 3. Constantes
    println!("Constante TRES_HORAS_EM_SEGUNDOS: {}", TRES_HORAS_EM_SEGUNDOS);

    // 4. Sombreamento (Shadowing)
    let z = 5;
    let z = z + 1; // Recria z com novo valor
    {
        let z = z * 2; // Sombreamento em escopo interno
        println!("O valor de z no escopo interno é: {}", z);
    }
    println!("O valor de z no escopo externo é: {}", z);

    // Sombreamento permite inclusive alterar o tipo da variável
    let espacos = "   ";
    let espacos = espacos.len();
    println!("Quantidade de espaços: {}", espacos);
}
