# Módulo 06: Enums e Casamento de Padrões (Pattern Matching)

> Referência Oficial: [Capítulo 6 - Enums e Casamento de Padrões](https://rust-br.github.io/rust-book-pt-br/ch06-00-enums.html)

Enums (*Enumerations*) permitem definir um tipo ao enumerar seus possíveis valores. Em Rust, enums são extremamente poderosos porque cada variante pode carregar dados associados de tipos arbitrários.

---

## 📌 Tópicos do Capítulo

| Seção | Tópico | Código Exemplo | Comando de Execução |
|---|---|---|---|
| **6.1** | Definindo uma Enum e o tipo `Option<T>` | `src/bin/01_definindo_enums.rs` | `cargo run --bin 01_definindo_enums` |
| **6.2** | Operador `match` e Exhaustiveness | `src/bin/02_operador_match.rs` | `cargo run --bin 02_operador_match` |
| **6.3** | Controle Conciso com `if let` | `src/bin/03_if_let.rs` | `cargo run --bin 03_if_let` |

---

## 💡 Principais Conceitos

1. **Variantes com Dados**:
   - Cada variante de um `enum` pode armazenar dados diferentes: escalares, tuplas, structs.

2. **Enum `Option<T>`**:
   - Rust **não possui `null`**. Em seu lugar, a biblioteca padrão provê `Option<T>` com as variantes `Some(T)` e `None`.

3. **Operador `match`**:
   - O `match` garante **exaustividade**: a compilação falhará se você esquecer de tratar qualquer variante do enum.
   - O padrão coringa `_` é utilizado para capturar todos os casos restantes.

4. **Sintaxe `if let`**:
   - Uma forma simplificada e concisa de testar um único padrão sem a verbosidade de um `match` completo.

---

## 🎯 Desafio Prático para Commit Diário
1. Defina um enum `StatusPedido` com variantes `Pendente`, `Processando`, `Enviado(String)` (código de rastreio) e `Entregue`.
2. Escreva uma função que use `match` para imprimir mensagens personalizadas de acordo com o status.
