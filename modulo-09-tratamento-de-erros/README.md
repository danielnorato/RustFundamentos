# Módulo 09: Tratamento de Erros em Rust

> Referência Oficial: [Capítulo 9 - Tratamento de Erros](https://rust-br.github.io/rust-book-pt-br/ch09-00-error-handling.html)

Rust divide os erros em duas categorias principais: **Erros Recuperáveis** (`Result<T, E>`) e **Erros Irrecuperáveis** (`panic!`).

---

## 📌 Tópicos do Capítulo

| Seção | Tópico | Código Exemplo | Comando de Execução |
|---|---|---|---|
| **9.1** | Erros Irrecuperáveis com `panic!` | `src/bin/01_panic.rs` | `cargo run --bin 01_panic` |
| **9.2** | Erros Recuperáveis com `Result` e o operador `?` | `src/bin/02_result.rs` | `cargo run --bin 02_result` |
| **9.3** | `panic!` vs `Result` & Tipos de Validação | `src/bin/03_panic_vs_result.rs` | `cargo run --bin 03_panic_vs_result` |

---

## 💡 Diretrizes de Tratamento de Erros

1. **Quando usar `panic!`**:
   - Exemplos, protótipos e testes unitários.
   - Quando o estado do sistema se torna invalido, inconsistente ou irreparável.

2. **Quando usar `Result<T, E>`**:
   - Falhas esperadas ao operar no mundo real (ex: arquivo não encontrado, falha de rede, input de usuário inválido).

3. **Propagação de Erros com `?`**:
   - O operador `?` pode ser usado em funções que retornam `Result` ou `Option`. Se for `Ok(val)`, desempacota o valor; se for `Err(err)`, faz um retorno antecipado (*early return*) com o erro.

---

## 🎯 Desafio Prático para Commit Diário
1. Crie uma função que leia um arquivo JSON simples e retorne um `Result<String, String>` personalizado.
2. Defina uma struct de domínio `Idade` que garanta no construtor que o valor esteja no intervalo `0..=120`, lançando um erro de validação tratado em vez de dar panic.
