# Módulo 19: Recursos Avançados de Rust

> Referência Oficial: [Capítulo 19 - Recursos Avançados](https://rust-br.github.io/rust-book-pt-br/ch19-00-advanced-features.html)

Recursos avançados de Rust para cenários onde você precisa ultrapassar os limites normais da linguagem de forma controlada.

---

## 📌 Tópicos do Capítulo

| Seção | Tópico | Código Exemplo | Comando de Execução |
|---|---|---|---|
| **19.1** | Unsafe Rust & Raw Pointers | `src/bin/01_unsafe_rust.rs` | `cargo run --bin 01_unsafe_rust` |
| **19.2** | Traits Avançados & Supertraits | `src/bin/02_advanced_traits.rs` | `cargo run --bin 02_advanced_traits` |
| **19.3** | Tipos Avançados & Function Pointers | `src/bin/03_advanced_types.rs` | `cargo run --bin 03_advanced_types` |
| **19.4** | Macros Declarativas (`macro_rules!`) | `src/bin/04_macros.rs` | `cargo run --bin 04_macros` |

---

## 💡 Principais Conceitos

1. **Unsafe Rust**: Usado para interoperabilidade FFI C, criar abstrações seguras de alto nível sobre ponteiros brutos ou interagir diretamente com o hardware.
2. **Associated Types vs Generics**: Tipos associados (`type Output`) evitam a necessidade de anotar parâmetros de tipos genéricos adicionais em cada uso.
3. **Macros**:
   - **Declarativas (`macro_rules!`)**: Metaprogramação baseada em casamento de padrões na árvore de sintaxe (AST).
   - **Procedurais**: Recebem código Rust como `TokenStream`, manipulam-no e retornam um novo `TokenStream` (`derive`, `attribute-like`, `function-like`).

---

## 🎯 Desafio Prático para Commit Diário
1. Crie uma macro declarativa chamada `mapa_hash!` que permita instanciar um `HashMap` com pares chave => valor similar à sintaxe `vec![]`.
