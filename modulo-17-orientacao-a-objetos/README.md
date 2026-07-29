# Módulo 17: Recursos de Orientação a Objetos em Rust

> Referência Oficial: [Capítulo 17 - Recursos de POO em Rust](https://rust-br.github.io/rust-book-pt-br/ch17-00-oop.html)

Rust combina paradigmas imperativos, funcionais e orientados a objetos. Neste capítulo, comparamos conceitos de POO tradicional com as abordagens idiomáticas de Rust.

---

## 📌 Tópicos do Capítulo

| Seção | Tópico | Código Exemplo | Comando de Execução |
|---|---|---|---|
| **17.1** | Encapsulamento com Structs e `pub` | `src/bin/01_oo_basics.rs` | `cargo run --bin 01_oo_basics` |
| **17.2** | Trait Objects (`dyn Trait`) & Polimorfismo Dinâmico | `src/bin/02_trait_objects.rs` | `cargo run --bin 02_trait_objects` |
| **17.3** | Padrão State: POO Clássica vs Sistema de Tipos Rust | `src/bin/03_state_pattern.rs` | `cargo run --bin 03_state_pattern` |

---

## 💡 Comparativo POO vs Rust Idiomático

1. **Encapsulamento**:
   - Alcançado definindo módulos, structs e campos como públicos (`pub`) ou privados (padrão).

2. **Herança vs Traits**:
   - Rust **não possui herança de código**.
   - O polimorfismo é atingido via **Generics + Trait Bounds** (*static dispatch*) ou **Trait Objects `Box<dyn Trait>`** (*dynamic dispatch*).

3. **Padrão State Idiomático**:
   - Em vez de alterar um ponteiro de estado interno em tempo de execução, codificamos cada estado como um **tipo diferente em Rust**. A transição consome o estado anterior (`self`), tornando inválido chamar métodos de um estado inapropriado em tempo de compilação!

---

## 🎯 Desafio Prático para Commit Diário
1. Crie uma interface GUI com Trait Objects que contenha componentes `Botao`, `CaixaTexto` e `Checkbox`, desenhando-os em uma tela.
