# Módulo 18: Padrões e Matching (Pattern Matching)

> Referência Oficial: [Capítulo 18 - Padrões e Matching](https://rust-br.github.io/rust-book-pt-br/ch18-00-patterns.html)

Padrões são uma sintaxe especial em Rust para fazer o casamento de tipos complexos e desestruturar dados em componentes.

---

## 📌 Tópicos do Capítulo

| Seção | Tópico | Código Exemplo | Comando de Execução |
|---|---|---|---|
| **18.1** | Onde Padrões Podem Ser Usados (`match`, `if let`, `while let`, `for`, `let`, `fn`) | `src/bin/01_pattern_places.rs` | `cargo run --bin 01_pattern_places` |
| **18.2** | Refutabilidade (Irrefutáveis vs Refutáveis) | `src/bin/02_refutability.rs` | `cargo run --bin 02_refutability` |
| **18.3** | Sintaxe Avançada (`\|`, `..=`, Guards `if`, `@` Bindings) | `src/bin/03_pattern_syntax.rs` | `cargo run --bin 03_pattern_syntax` |

---

## 💡 Recursos de Sintaxe de Padrões

1. **Combinação de Múltiplos Padrões**: `1 | 2 => ...`
2. **Intervalos Inclusivos**: `'a'..='z' => ...`
3. **Desestruturação**: Quebra structs, enums, tuplas e referências em variáveis individuais.
4. **Ignorar Valores**: `_` para ignorar um valor, ou `..` para ignorar partes restantes.
5. **Match Guards**: Condições booleans adicionais anexadas a um braço do `match` (`Some(x) if x > 10`).
6. **`@` Bindings**: Permite criar uma variável que mantém o valor ao mesmo tempo em que testa um padrão (`id @ 3..=7`).

---

## 🎯 Desafio Prático para Commit Diário
1. Crie uma função que receba uma lista de pontos 2D `(i32, i32)` e use `match` e `@` bindings para filtrar apenas pontos situados nos eixos ou em quadrantes específicos.
