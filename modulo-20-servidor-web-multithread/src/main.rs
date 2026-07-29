// Capítulo 20: Servidor Web HTTP Multithreaded Final com ThreadPool

use std::io::{prelude::*, BufReader};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;
use modulo_20_servidor_web_multithread::ThreadPool;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    let pool = ThreadPool::new(4);

    println!("Servidor HTTP Multithreaded rodando em http://127.0.0.1:7878 com 4 threads!");

    // Aceita no máximo 2 conexões para demonstrar o Desligamento Gracioso (Graceful Shutdown)
    for stream in listener.incoming().take(2) {
        let stream = stream.unwrap();

        pool.execute(|| {
            tratar_conexao(stream);
        });
    }

    println!("Encerrando servidor e desligando ThreadPool...");
}

fn tratar_conexao(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let request_line = match buf_reader.lines().next() {
        Some(Ok(line)) => line,
        _ => return,
    };

    let (status_line, conteudo) = match &request_line[..] {
        "GET / HTTP/1.1" => ("HTTP/1.1 200 OK", "<h1>Servidor Web Rust Multithreaded de Alta Performance!</h1>"),
        "GET /sleep HTTP/1.1" => {
            thread::sleep(Duration::from_secs(5));
            ("HTTP/1.1 200 OK", "<h1>Resposta Lenta Executada Sem Bloquear Outras Requisições!</h1>")
        }
        _ => ("HTTP/1.1 404 NOT FOUND", "<h1>404 Página Não Encontrada</h1>"),
    };

    let tamanho = conteudo.len();
    let resposta = format!("{status_line}\r\nContent-Length: {tamanho}\r\n\r\n{conteudo}");

    stream.write_all(resposta.as_bytes()).unwrap();
}
