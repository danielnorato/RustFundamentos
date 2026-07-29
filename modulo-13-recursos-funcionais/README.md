# Módulo 13: Recursos de Linguagem Funcional em Rust

> Referência Oficial: [Capítulo 13 - Recursos Funcionais](https://rust-br.github.io/rust-book-pt-br/ch13-00-functional-features.html)

O design de Rust foi influenciado por linguagens funcionais. Closures e Iteradores permitem escrever código expressivo, conciso e com abstração de custo zero (*zero-cost abstraction*).

---

## 📌 Tópicos do Capítulo

| Seção | Tópico | Código Exemplo | Comando de Execução |
|---|---|---|---|
| **13.1** | Closures: Funções Anônimas & `move` | `src/bin/01_closures.rs` | `cargo run --bin 01_closures` |
| **13.2** | Iteradores & Pipelines (`map`, `filter`, `collect`) | `src/bin/02_iteradores.rs` | `cargo run --bin 02_iteradores` |

---

## 💡 Conceitos Chave

1. **Traits de Closures**:
   - `FnOnce`: Captura por valor (move posse). Pode ser chamada uma única vez.
   - `FnMut`: Captura por referência mutável (`&mut T`).
   - `Fn`: Captura por referência imutável (`&T`).

2. **Iteradores (Lazy Evaluation)**:
   - Iteradores não executam nenhuma computação até que um **método consumidor** (como `.sum()`, `.collect()`, `.next()`) seja chamado.
   - O compilador de Rust otimiza pipelines funcionais (`map`, `filter`) para produzir código de máquina equivalente a loops `for` manuais ultra-eficientes.

---

## 🎯 Desafio Prático para Commit Diário
1. Crie uma estrutura `Contador` personalizada que implemente a trait `Iterator`.
2. Reescreva a função de busca do `minigrep` (Módulo 12) utilizando iteradores e o adaptador `.filter()`.
