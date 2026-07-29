# Módulo 08: Coleções Comuns em Rust

> Referência Oficial: [Capítulo 8 - Coleções Comuns](https://rust-br.github.io/rust-book-pt-br/ch08-00-common-collections.html)

Diferente dos tipos de array ou tupla integrados, os dados das coleções são armazenados na **Heap**, o que significa que o volume de dados não precisa ser conhecido em tempo de compilação e pode crescer ou encolher dinamicamente.

---

## 📌 Tópicos do Capítulo

| Seção | Tópico | Código Exemplo | Comando de Execução |
|---|---|---|---|
| **8.1** | Vetores (`Vec<T>`) | `src/bin/01_vetores.rs` | `cargo run --bin 01_vetores` |
| **8.2** | Strings UTF-8 (`String` & `&str`) | `src/bin/02_strings.rs` | `cargo run --bin 02_strings` |
| **8.3** | Hash Maps (`HashMap<K, V>`) | `src/bin/03_hashmaps.rs` | `cargo run --bin 03_hashmaps` |

---

## 💡 Resumo Teórico

### 1. Vetores (`Vec<T>`)
- Armazenam múltiplos valores do mesmo tipo seguidos na memória Heap.
- Acessar via `&v[i]` pode causar panic se o índice for inválido; usar `v.get(i)` é seguro pois retorna `Option<&T>`.
- Podemos usar Enums para armazenar múltiplos tipos conceituais dentro de um mesmo `Vec`.

### 2. Strings
- Rust `String` é uma coleção de bytes codificados em UTF-8.
- Indexação direta `s[0]` é **proibida** em Rust para evitar bugs com caracteres Unicode multibyte.
- Métodos `.chars()` (para caracteres Unicode) e `.bytes()` (para bytes brutos).

### 3. Hash Maps (`HashMap<K, V>`)
- Mapeia chaves de tipo `K` para valores de tipo `V` usando uma função de hashing.
- `mapa.entry(chave).or_insert(valor_padrao)` garante inserção apenas quando a chave estiver ausente.

---

## 🎯 Desafio Prático para Commit Diário
1. Dadas 3 listas de inteiros, crie funções para calcular a **média**, a **mediana** (valor do meio ordenado) e a **moda** (valor que ocorre com mais frequência usando Hash Map).
2. Converta strings para Pig Latin (Ex: "primeiro" -> "rimeiro-pay", "apple" -> "apple-hay").
