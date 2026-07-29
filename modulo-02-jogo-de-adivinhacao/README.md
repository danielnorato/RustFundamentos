# Módulo 02: Jogo de Adivinhação

> Referência Oficial: [Capítulo 2 - Tutorial: Jogo de Adivinhação](https://rust-br.github.io/rust-book-pt-br/ch02-00-guessing-game-tutorial.html)

Este capítulo introduz um projeto completo em Rust combinando entrada/saída de dados, bibliotecas externas (`crates`), tratamento de erros e controle de fluxo com `match` e `loop`.

---

## 💡 Principais Conceitos Aprendidos

1. **Variáveis e Mutabilidade (`let` vs `let mut`)**:
   - Em Rust, variáveis são imutáveis por padrão.
   - Para permitir alteração de valor, utilizamos a palavra-chave `mut`: `let mut chute = String::new();`.

2. **Entrada de Dados (`std::io`)**:
   - `io::stdin().read_line(&mut chute)` lê a entrada do console e armazena na variável mutável por referência (`&mut`).

3. **Gerenciamento de Dependências com `rand`**:
   - Adicionado no `Cargo.toml`: `rand = "0.8"`.
   - Utilizado `rand::thread_rng().gen_range(1..=100)` para gerar o número secreto.

4. **Sombreamento de Variáveis (*Shadowing*)**:
   - Reutilizamos o nome `chute` para converter a `String` lida em um número inteiro (`u32`): `let chute: u32 = ...`.

5. **Tratamento de Erros com Enum `Result` e `match`**:
   - O método `parse()` retorna um `Result<T, E>`. Usamos `match` para capturar `Ok(num)` e tratar `Err(_)`.

6. **Comparação com Enum `Ordering`**:
   - O método `cmp` compara dois valores e retorna uma das variantes de `std::cmp::Ordering`: `Less`, `Greater` ou `Equal`.

---

## 🚀 Como Executar o Projeto

```bash
cargo run -p modulo-02-jogo-de-adivinhacao
```

---

## 🎯 Desafio Prático para Commit Diário
1. Adicione um contador de tentativas e exiba no final quantas tentativas o jogador precisou para acertar.
2. Defina limites personalizados de min/max configuráveis no início do jogo.
