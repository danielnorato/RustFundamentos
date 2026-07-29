# Módulo 16: Concorrência Destemida (Fearless Concurrency)

> Referência Oficial: [Capítulo 16 - Concorrência](https://rust-br.github.io/rust-book-pt-br/ch16-00-concurrency.html)

Segurança de memória e prevenção contra condições de corrida em dados (*data races*) são verificadas pelo compilador do Rust em tempo de compilação, permitindo escrever programas concorrentes de forma segura.

---

## 📌 Tópicos do Capítulo

| Seção | Tópico | Código Exemplo | Comando de Execução |
|---|---|---|---|
| **16.1** | Criando Threads com `thread::spawn` & `move` | `src/bin/01_threads.rs` | `cargo run --bin 01_threads` |
| **16.2** | Transmissão de Mensagens com Canais `mpsc` | `src/bin/02_channels.rs` | `cargo run --bin 02_channels` |
| **16.3** | Estado Compartilhado com `Arc<T>` & `Mutex<T>` | `src/bin/03_shared_state.rs` | `cargo run --bin 03_shared_state` |
| **16.4** | Extensibilidade com Traits `Send` e `Sync` | `src/bin/04_send_sync.rs` | `cargo run --bin 04_send_sync` |

---

## 💡 Filosofia de Concorrência em Rust

> *"Não se comunique compartilhando memória; em vez disso, compartilhe memória se comunicando."* (Lema da linguagem Go adotado em Rust).

1. **Canais `mpsc`**: Útil para desacoplar tarefas assíncronas enviando mensagens.
2. **`Arc<Mutex<T>>`**:
   - `Arc` (Atomic Reference Counting): Permite posse compartilhada em ambiente multithread.
   - `Mutex`: Garante acesso exclusivo aos dados por apenas 1 thread por vez (exige `.lock()`).
3. **Traits Marcadoras (`Send` / `Sync`)**:
   - `Send`: Indica que o valor pode ser movido para outra thread.
   - `Sync`: Indica que referências ao valor podem ser compartilhadas por múltiplas threads.

---

## 🎯 Desafio Prático para Commit Diário
1. Crie uma aplicação concorrente que processe o cálculo de números primos em um intervalo dividindo o trabalho igualmente entre 4 threads usando `mpsc::channel`.
