// Capítulo 20.1: Servidor Web HTTP Single-Threaded em Rust Puro

use std::io::{prelude::*, BufReader};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    println!("Servidor HTTP Single-Threaded rodando em http://127.0.0.1:7878");

    for stream in listener.incoming() {
        let stream = stream.unwrap();
        tratar_conexao(stream);
    }
}

fn tratar_conexao(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let request_line = buf_reader.lines().next().unwrap().unwrap();

    let (status_line, conteudo) = match &request_line[..] {
        "GET / HTTP/1.1" => ("HTTP/1.1 200 OK", "<h1>Bem-vindo ao Servidor Rust Single-Threaded!</h1>"),
        "GET /sleep HTTP/1.1" => {
            thread::sleep(Duration::from_secs(5));
            ("HTTP/1.1 200 OK", "<h1>Simulação de requisição lenta concluída!</h1>")
        }
        _ => ("HTTP/1.1 404 NOT FOUND", "<h1>404 Página Não Encontrada</h1>"),
    };

    let tamanho = conteudo.len();
    let resposta = format!("{status_line}\r\nContent-Length: {tamanho}\r\n\r\n{conteudo}");

    stream.write_all(resposta.as_bytes()).unwrap();
}
