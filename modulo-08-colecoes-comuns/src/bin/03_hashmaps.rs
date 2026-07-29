// Capítulo 8.3: Armazenando Chaves com Valores Associados em Hash Maps

use std::collections::HashMap;

fn main() {
    println!("=== 8.3 Hash Maps em Rust ===");

    let mut pontuacoes = HashMap::new();

    // Inserindo elementos (insert toma posse das Strings!)
    pontuacoes.insert(String::from("Azul"), 10);
    pontuacoes.insert(String::from("Amarelo"), 50);

    // Acessando um valor pelo nome da chave
    let nome_time = String::from("Azul");
    let pontuacao = pontuacoes.get(&nome_time).copied().unwrap_or(0);
    println!("Pontuação do time Azul: {}", pontuacao);

    // Iterando por Chave e Valor
    println!("\nIterando no Hash Map:");
    for (chave, valor) in &pontuacoes {
        println!("{}: {}", chave, valor);
    }

    // Sobrescrevendo um valor
    pontuacoes.insert(String::from("Azul"), 25);

    // Inserindo um valor APENAS se a chave NÃO existir (entry API)
    pontuacoes.entry(String::from("Vermelho")).or_insert(50);
    pontuacoes.entry(String::from("Azul")).or_insert(50); // Não vai alterar porque "Azul" já existe!

    println!("\nHash Map após entry(): {:?}", pontuacoes);

    // Exemplo clássico: Contagem de palavras usando entry e desreferenciamento
    let texto = "olá mundo maravilhoso mundo olá rust";
    let mut mapa_palavras = HashMap::new();

    for palavra in texto.split_whitespace() {
        let contador = mapa_palavras.entry(palavra).or_insert(0);
        *contador += 1;
    }

    println!("\nFrequência de palavras: {:?}", mapa_palavras);
}
