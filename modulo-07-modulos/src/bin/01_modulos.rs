// Capítulo 7.3: Importando Nomes com use e Caminhos de Módulos

use restaurante::cozinha::CafeManha;
use restaurante::hospedagem; // Re-exportado

fn main() {
    println!("=== 7. Módulos e Visibilidade em Rust ===");

    // Chamada via caminho re-exportado com 'use'
    hospedagem::adicionar_na_lista_espera();

    // Criando uma struct do módulo cozinha através da função construtora associada
    let mut refeicao = CafeManha::preparar("Centeio");
    refeicao.torrada = String::from("Trigo Integral");
    println!("Torrada escolhida: {}", refeicao.torrada);

    // refeicao.fruta_do_dia = String::from("Laranja"); // ERRO! Campo privado!
}
