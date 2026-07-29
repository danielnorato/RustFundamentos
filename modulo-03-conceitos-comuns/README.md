# Módulo 03: Conceitos Comuns de Programação

> Referência Oficial: [Capítulo 3 - Conceitos Comuns de Programação](https://rust-br.github.io/rust-book-pt-br/ch03-00-common-programming-concepts.html)

Este módulo cobre a sintaxe fundamental da linguagem Rust: variáveis, mutabilidade, tipos primitivos escalares e compostos, funções, expressões vs instruções e todas as estruturas de controle de fluxo.

---

## 📌 Tópicos do Capítulo

| Seção | Tópico | Código Exemplo | Comando de Execução |
|---|---|---|---|
| **3.1** | Variáveis, Mutabilidade & Sombreamento | `src/bin/01_variaveis.rs` | `cargo run --bin 01_variaveis` |
| **3.2** | Tipos de Dados (Escalares e Compostos) | `src/bin/02_tipos_dados.rs` | `cargo run --bin 02_tipos_dados` |
| **3.3** | Funções & Expressões vs Instruções | `src/bin/03_funcoes.rs` | `cargo run --bin 03_funcoes` |
| **3.4** | Comentários em Rust | `src/bin/04_comentarios.rs` | `cargo run --bin 04_comentarios` |
| **3.5** | Controle de Fluxo (`if`, `loop`, `while`, `for`) | `src/bin/05_controle_fluxo.rs` | `cargo run --bin 05_controle_fluxo` |

---

## 💡 Resumo Teórico

### 1. Imutabilidade e Shadowing
- Por padrão, variáveis em Rust são **imutáveis**.
- `const`: Valores constantes conhecidos em tempo de compilação; exigem tipo explícito.
- **Shadowing**: Redefinir uma variável no mesmo escopo com `let`, permitindo inclusive alterar o tipo original.

### 2. Tipos de Dados
- **Escalares**: Representam um único valor (`i32`/`u32`, `f64`, `bool`, `char`).
- **Compostos**: Agrupam múltiplos valores:
  - **Tupla**: Tamanho fixo, suporta tipos mistos `(i32, f64, char)`.
  - **Array**: Tamanho fixo, exige todos os elementos do mesmo tipo `[i32; 5]`.

### 3. Funções e Expressões
- Parâmetros **sempre** exigem anotação de tipo.
- **Instrução (*Statement*)**: Executa uma ação sem retornar valor (termina com `;`).
- **Expressão (*Expression*)**: Retorna um valor resultante (sem `;` no final).

### 4. Controle de Fluxo
- A condição do `if` deve avaliar estritamente para `bool`.
- `loop`: Loop infinito que pode retornar um valor utilizando `break valor;`.
- `for`: A forma recomendada de iterar sobre coleções ou intervalos (`(1..5)`).

---

## 🎯 Desafio Prático para Commit Diário
1. Crie uma função que converta temperaturas entre Fahrenheit e Celsius (`C = (F - 32) * 5/9`).
2. Escreva um programa que gere o n-ésimo número da sequência de Fibonacci utilizando um loop `for`.
3. Escreva um programa que exiba a letra da canção "The Twelve Days of Christmas", aproveitando a repetição nos loops.
