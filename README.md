# 🦀 Roteiro de Estudos em Rust (Baseado no Livro Oficial)

> Repositório estruturado como um **Cargo Workspace** contendo módulos práticos, exemplos compiláveis e READMEs detalhados cobrindo os 20 capítulos da documentação oficial: [A Linguagem de Programação Rust (PT-BR)](https://rust-br.github.io/rust-book-pt-br/title-page.html).

---

## 📚 Estrutura dos Módulos

| Módulo | Capítulo do Livro | Conteúdos Principais | Exemplos / Comandos |
|---|---|---|---|
| [`modulo-01-comecando`](./modulo-01-comecando) | **Capítulo 01**: Começando | Instalação, `rustc`, `Hello World` e `Cargo` | `cargo run -p modulo-01-comecando --bin 01_ola_mundo` |
| [`modulo-02-jogo-de-adivinhacao`](./modulo-02-jogo-de-adivinhacao) | **Capítulo 02**: Jogo de Adivinhação | `std::io`, crate `rand`, `match` e `loop` | `cargo run -p modulo-02-jogo-de-adivinhacao` |
| [`modulo-03-conceitos-comuns`](./modulo-03-conceitos-comuns) | **Capítulo 03**: Conceitos Comuns | Variáveis, Mutabilidade, Tipos, Funções, Fluxo | `cargo run -p modulo-03-conceitos-comuns --bin 01_variaveis` |
| [`modulo-04-entendendo-ownership`](./modulo-04-entendendo-ownership) | **Capítulo 04**: Entendendo Ownership | Posse, Empréstimo (*Borrowing*), Slices | `cargo run -p modulo-04-entendendo-ownership --bin 01_ownership` |
| [`modulo-05-structs`](./modulo-05-structs) | **Capítulo 05**: Structs | Declaração, Métodos, Bloco `impl` | `cargo run -p modulo-05-structs --bin 01_definindo_structs` |
| [`modulo-06-enums-e-match`](./modulo-06-enums-e-match) | **Capítulo 06**: Enums e Match | Enums, `Option<T>`, `match`, `if let` | `cargo run -p modulo-06-enums-e-match --bin 01_definindo_enums` |
| [`modulo-07-modulos`](./modulo-07-modulos) | **Capítulo 07**: Módulos | Encapsulamento, `pub`, caminhos `use` | `cargo run -p modulo-07-modulos --bin 01_modulos` |
| [`modulo-08-colecoes-comuns`](./modulo-08-colecoes-comuns) | **Capítulo 08**: Coleções Comuns | `Vec<T>`, `String` (UTF-8), `HashMap` | `cargo run -p modulo-08-colecoes-comuns --bin 01_vetores` |
| [`modulo-09-tratamento-de-erros`](./modulo-09-tratamento-de-erros) | **Capítulo 09**: Tratamento de Erros | `panic!`, `Result<T, E>`, operador `?` | `cargo run -p modulo-09-tratamento-de-erros --bin 02_result` |
| [`modulo-10-genericos-traits-lifetimes`](./modulo-10-genericos-traits-lifetimes) | **Capítulo 10**: Genéricos e Traits | Tipos Genéricos, Traits, Lifetimes (`'a`) | `cargo run -p modulo-10-genericos-traits-lifetimes --bin 01_genericos` |
| [`modulo-11-testes`](./modulo-11-testes) | **Capítulo 11**: Escrevendo Testes | `#[test]`, `assert!`, `should_panic`, `cargo test` | `cargo test -p modulo-11-testes` |
| [`modulo-12-projeto-io-minigrep`](./modulo-12-projeto-io-minigrep) | **Capítulo 12**: Projeto I/O (`minigrep`) | CLI, Leitura de Arquivos, TDD, `IGNORE_CASE` | `cargo run -p modulo-12-projeto-io-minigrep -- "para" modulo-12-projeto-io-minigrep/src/lib.rs` |
| [`modulo-13-recursos-funcionais`](./modulo-13-recursos-funcionais) | **Capítulo 13**: Recursos Funcionais | Closures (`move`), Iteradores (`map`, `filter`) | `cargo run -p modulo-13-recursos-funcionais --bin 01_closures` |
| [`modulo-14-cargo-e-crates`](./modulo-14-cargo-e-crates) | **Capítulo 14**: Mais sobre Cargo | Documentation Comments (`///`), Crates.io | `cargo doc --open -p modulo-14-cargo-e-crates` |
| [`modulo-15-ponteiros-inteligentes`](./modulo-15-ponteiros-inteligentes) | **Capítulo 15**: Smart Pointers | `Box<T>`, `Deref`, `Drop`, `Rc<T>`, `RefCell<T>` | `cargo run -p modulo-15-ponteiros-inteligentes --bin 01_box` |
| [`modulo-16-concorrencia`](./modulo-16-concorrencia) | **Capítulo 16**: Concorrência | `thread::spawn`, `mpsc`, `Arc<Mutex<T>>`, `Send/Sync` | `cargo run -p modulo-16-concorrencia --bin 01_threads` |
| [`modulo-17-orientacao-a-objetos`](./modulo-17-orientacao-a-objetos) | **Capítulo 17**: Recursos de POO | Encapsulamento, Trait Objects (`dyn`), State | `cargo run -p modulo-17-orientacao-a-objetos --bin 01_oo_basics` |
| [`modulo-18-padroes-e-matching`](./modulo-18-padroes-e-matching) | **Capítulo 18**: Padrões e Matching | `match`, `if let`, Guards, `@` Bindings | `cargo run -p modulo-18-padroes-e-matching --bin 01_pattern_places` |
| [`modulo-19-recursos-avancados`](./modulo-19-recursos-avancados) | **Capítulo 19**: Recursos Avançados | `Unsafe Rust`, Raw Pointers, Macros (`macro_rules!`) | `cargo run -p modulo-19-recursos-avancados --bin 01_unsafe_rust` |
| [`modulo-20-servidor-web-multithread`](./modulo-20-servidor-web-multithread) | **Capítulo 20**: Servidor Web Multithread | Projeto Final: Sockets, HTTP, `ThreadPool` | `cargo run -p modulo-20-servidor-web-multithread` |

---

## 🛠️ Como Utilizar Este Repositório

### 1. Verificar a Compilação do Workspace Completo
```bash
cargo check
```

### 2. Executar um Módulo/Binário Específico
Para executar qualquer binário individual dentro de um módulo:
```bash
cargo run -p <nome-do-modulo> --bin <nome-do-binario>
```
*Exemplo:*
```bash
cargo run -p modulo-16-concorrencia --bin 03_shared_state
```

### 3. Executar Testes Automatizados
```bash
cargo test
```

---

## 📅 Roteiro de Commits Diários Sugerido

Cada `README.md` dentro de suas respectivas pastas traz uma seção **"🎯 Desafio Prático para Commit Diário"**. 
A cada dia de estudo:
1. Abra o `README.md` do módulo correspondente.
2. Resolva o desafio proposto criando um novo binário ou expandindo os testes.
3. Realize o commit diário para acompanhar seu progresso no GitHub! 🚀
