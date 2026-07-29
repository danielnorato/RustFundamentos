# Módulo 04: Entendendo Ownership

> Referência Oficial: [Capítulo 4 - Entendendo Ownership](https://rust-br.github.io/rust-book-pt-br/ch04-00-understanding-ownership.html)

Ownership (posse) é a funcionalidade mais distinta do Rust. Ela garante segurança de memória sem precisar de um alocador de lixo (*garbage collector*).

---

## 📌 Tópicos do Capítulo

| Seção | Tópico | Código Exemplo | Comando de Execução |
|---|---|---|---|
| **4.1** | O Que É Ownership? (Move, Copy, Clone) | `src/bin/01_ownership.rs` | `cargo run --bin 01_ownership` |
| **4.2** | Referências e Borrowing (`&` vs `&mut`) | `src/bin/02_referencias_borrowing.rs` | `cargo run --bin 02_referencias_borrowing` |
| **4.3** | O Tipo Slice (`&str`, `&[T]`) | `src/bin/03_slices.rs` | `cargo run --bin 03_slices` |

---

## 💡 Regras de Ouro do Rust

### Regras de Ownership:
1. Cada valor em Rust tem uma variável que é chamada de seu **dono** (*owner*).
2. Só pode haver **um dono por vez**.
3. Quando o dono sai de escopo, o valor é descartado (*dropped*).

### Regras de Referências (Borrowing):
1. Em qualquer momento dado, você pode ter **uma** referência mutável (`&mut T`) **OU** **qualquer número** de referências imutáveis (`&T`).
2. Referências devem **sempre ser válidas** (o compilador impede referências nulas ou soltas - *dangling pointers*).

---

## 🎯 Desafio Prático para Commit Diário
1. Crie uma função que receba uma `String` e inverta seus caracteres utilizando referências e retorne a nova `String`.
2. Implemente a função `segunda_palavra(s: &str) -> &str` que retorna a fatia referente à segunda palavra de uma frase.
