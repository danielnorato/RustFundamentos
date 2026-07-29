// Capítulo 9.1: Erros Irrecuperáveis com panic!

fn main() {
    println!("=== 9.1 Erros Irrecuperáveis com panic! ===");

    println!("Executando programa antes do panic...");

    // A macro panic! aborta a execução do programa e imprime a mensagem de erro
    // Para ver o stack backtrace completo, execute no terminal:
    // RUST_BACKTRACE=1 cargo run --bin 01_panic
    
    // Descomente a linha abaixo para disparar o panic explícito:
    // panic!("Erro fatal não recuperável no sistema!");

    // Acesso fora dos limites de um vetor também gera panic seguro
    let v = vec![1, 2, 3];
    println!("Acessando elemento válido: {}", v[0]);
    // v[99]; // Gera panic por buffer overflow prevention!
}
