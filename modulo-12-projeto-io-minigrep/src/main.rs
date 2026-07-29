// Capítulo 12: Ponto de Entrada CLI do minigrep

use std::env;
use std::process;

use modulo_12_projeto_io_minigrep::Config;

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        // Escreve mensagem de erro para o Stderr (eprintln!)
        eprintln!("Erro ao analisar argumentos: {err}");
        process::exit(1);
    });

    if let Err(e) = modulo_12_projeto_io_minigrep::run(config) {
        eprintln!("Erro na aplicação: {e}");
        process::exit(1);
    }
}
