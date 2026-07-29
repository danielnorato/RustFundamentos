// Capítulo 9.2: Erros Recuperáveis com Result<T, E> e o Operador ?

use std::fs::File;
use std::io::{self, Read};

fn ler_nome_usuario_do_arquivo() -> Result<String, io::Error> {
    // O operador ? propaga o Erro automaticamente para quem chamou a função!
    let mut f = File::open("hello.txt")?;
    let mut s = String::new();
    f.read_to_string(&mut s)?;
    Ok(s)
}

fn main() {
    println!("=== 9.2 Erros Recuperáveis com Result ===");

    // Tratando Result usando match
    let arquivo_resultado = File::open("hello.txt");

    let _arquivo = match arquivo_resultado {
        Ok(file) => file,
        Err(error) => match error.kind() {
            io::ErrorKind::NotFound => match File::create("hello.txt") {
                Ok(fc) => fc,
                Err(e) => panic!("Problema ao criar o arquivo: {:?}", e),
            },
            outro_erro => {
                println!("Problema ao abrir o arquivo: {:?}", outro_erro);
                return;
            }
        },
    };

    println!("Arquivo aberto ou criado com sucesso!");

    match ler_nome_usuario_do_arquivo() {
        Ok(conteudo) => println!("Conteúdo lido: {}", conteudo),
        Err(e) => println!("Falha ao ler arquivo com o operador ?: {}", e),
    }
}
