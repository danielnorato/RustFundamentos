# Módulo 10: Genéricos, Traits e Lifetimes

> Referência Oficial: [Capítulo 10 - Tipos Genéricos, Traits e Lifetimes](https://rust-br.github.io/rust-book-pt-br/ch10-00-generics.html)

Genéricos, Traits e Lifetimes são as ferramentas de abstração fundamentais de Rust que garantem reutilização de código sem custo de desempenho em tempo de execução (*zero-cost abstractions*).

---

## 📌 Tópicos do Capítulo

| Seção | Tópico | Código Exemplo | Comando de Execução |
|---|---|---|---|
| **10.1** | Tipos Genéricos de Dados (Monomorfização) | `src/bin/01_genericos.rs` | `cargo run --bin 01_genericos` |
| **10.2** | Traits: Comportamento Compartilhado e Trait Bounds | `src/bin/02_traits.rs` | `cargo run --bin 02_traits` |
| **10.3** | Lifetimes (`'a`): Validação de Tempo de Vida de Referências | `src/bin/03_lifetimes.rs` | `cargo run --bin 03_lifetimes` |

---

## 💡 Conceitos Chave

1. **Monomorfização (*Monomorphization*)**:
   - O compilador do Rust transforma código genérico em código específico para cada tipo concreto durante a compilação, tornando a execução ultra-rápida.

2. **Traits e Trait Bounds**:
   - Similar a interfaces em outras linguagens.
   - Podem ter implementações padrão (*default implementations*).
   - Trait Bounds (`T: Display + PartialOrd`) restringem tipos genéricos a apenas aqueles que possuem certos comportamentos.

3. **Lifetimes (`'a`)**:
   - Evitam referências inválidas (*dangling references*).
   - Não alteram quanto tempo uma variável vive, apenas informam ao verificador de empréstimos (*borrow checker*) as relações de tempo de vida entre referências.

---

## 🎯 Desafio Prático para Commit Diário
1. Defina um trait `Imprimivel` com o método `imprimir_detalhes(&self)` e implemente-o para duas structs diferentes.
2. Escreva uma função genérica com lifetime que compare três referências de string e retorne a mais longa.
