# Módulo 20: Projeto Final - Servidor Web Multithreaded

> Referência Oficial: [Capítulo 20 - Projeto Final: Servidor Web Multithreaded](https://rust-br.github.io/rust-book-pt-br/ch20-00-final-project-a-web-server.html)

Projeto final do livro, consolidando conceitos de Sockets TCP, Protocolo HTTP, Concorrência Multithread, Mutex, Arc, mpsc channels, Closures e o padrão de desativação graciosa (*Graceful Shutdown*) com a trait `Drop`.

---

## 📌 Tópicos do Capítulo

| Seção | Tópico | Código Exemplo | Comando de Execução |
|---|---|---|---|
| **20.1** | Servidor HTTP Single-Threaded (`TcpListener`) | `src/bin/01_single_threaded.rs` | `cargo run --bin 01_single_threaded` |
| **20.2** | Construindo uma `ThreadPool` Customizada | `src/lib.rs` + `src/main.rs` | `cargo run -p modulo-20-servidor-web-multithread` |
| **20.3** | Desligamento Gracioso (*Graceful Shutdown*) | `src/lib.rs` (Trait `Drop`) | `cargo run -p modulo-20-servidor-web-multithread` |

---

## 💡 Arquitetura da ThreadPool

```mermaid
graph TD
    A[Servidor HTTP / TcpListener] -->|Pool.execute| B[Canal mpsc Sender]
    B --> C[Canal mpsc Receiver Arc Mutex]
    C --> D[Worker 0]
    C --> E[Worker 1]
    C --> F[Worker 2]
    C --> G[Worker 3]
```

1. **Escuta TCP (`TcpListener`)**: O servidor aceita requisições HTTP na porta `7878`.
2. **Fila de Trabalhos (`mpsc::channel`)**: As requisições recebidas são empacotadas como tarefas closures e enviadas através do canal.
3. **Distribuição Mutex**: Os trabalhadores (*Workers*) disputam o bloqueio `Mutex` do receptor para extrair e executar os trabalhos em paralelo.
4. **Graceful Shutdown**: Ao encerrar o servidor, o canal de transmissão é descartado (`drop`), notificando os `Workers` para que concluam seus trabalhos ativos e fechem suas threads com `.join()`.

---

## 🚀 Como Executar o Servidor Web

```bash
cargo run -p modulo-20-servidor-web-multithread
```

Em seguida, acesse no navegador ou via `curl`:
- `http://127.0.0.1:7878/` -> Resposta 200 OK imediata.
- `http://127.0.0.1:7878/sleep` -> Simula processamento assíncrono de 5 segundos sem bloquear as outras threads!

---

## 🎯 Desafio Prático para Commit Diário
1. Adicione suporte para servir arquivos HTML estáticos reais colocados em uma pasta `public/` (ex: `index.html` e `404.html`).
