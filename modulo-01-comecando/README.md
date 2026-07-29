# Módulo 01: Começando

> Referência Oficial: [Capítulo 1 - Começando](https://rust-br.github.io/rust-book-pt-br/ch01-00-getting-started.html)

Neste módulo inicial, você aprenderá as bases da linguagem Rust: como instalar o compilador, estruturar o primeiro programa manualmente e utilizar o **Cargo** (gerenciador de pacotes e build tool do Rust).

---

## 📌 Conteúdos do Capítulo

### 1.1 Instalação (`rustup`)
Rust é instalado e gerenciado pela ferramenta de linha de comando `rustup`.

- **Instalação no Linux / macOS**:
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Verificar versão do compilador**:
  ```bash
  rustc --version
  cargo --version
  ```
- **Atualizar o Rust**:
  ```bash
  rustup update
  ```

---

### 1.2 Olá, Mundo!
A primeira etapa é entender a anatomia de um código fonte em Rust (`.rs`).

#### 💡 Conceitos Chave:
1. `fn main() { ... }`: A função `main` é sempre o ponto de entrada de qualquer executável em Rust.
2. `println!(...)`: Em Rust, chamadas terminadas com `!` indicam uma **Macro**, não uma função comum.
3. Identação com 4 espaços e finalização de instruções com `;`.

#### 🚀 Executando o exemplo:
```bash
cargo run --bin 01_ola_mundo
```

---

### 1.3 Olá, Cargo!
O **Cargo** é a ferramenta oficial de compilação, gerenciamento de dependências (`crates.io`) e organização de projetos em Rust.

#### 🛠️ Comandos essenciais do Cargo:
- `cargo new nome_do_projeto`: Cria um novo projeto com a estrutura padrão.
- `cargo build`: Compila o projeto e gera o executável em `target/debug/`.
- `cargo run`: Compila (se necessário) e executa o projeto.
- `cargo check`: Analisa o código rapidamente em busca de erros de compilação sem gerar o binário (muito mais rápido!).
- `cargo build --release`: Compila com otimizações para produção (`target/release/`).

#### 🚀 Executando o exemplo:
```bash
cargo run --bin 02_ola_cargo
```

---

## 🎯 Desafio Prático para Commit Diário
1. Modifique `01_ola_mundo.rs` para imprimir 3 mensagens formatadas no terminal.
2. Modifique `02_ola_cargo.rs` utilizando a macro `println!` para exibir a data do seu estudo.
3. Execute `cargo check` e confirme que não há avisos (*warnings*) nem erros.
