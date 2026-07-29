# Módulo 05: Usando Structs para Estruturar Dados Relacionados

> Referência Oficial: [Capítulo 5 - Usando Structs](https://rust-br.github.io/rust-book-pt-br/ch05-00-structs.html)

Uma `struct` (estrutura) é um tipo de dado personalizado que permite nomear e agrupar múltiplos valores relacionados.

---

## 📌 Tópicos do Capítulo

| Seção | Tópico | Código Exemplo | Comando de Execução |
|---|---|---|---|
| **5.1** | Definindo e Instanciando Structs | `src/bin/01_definindo_structs.rs` | `cargo run --bin 01_definindo_structs` |
| **5.2** | Exemplo de Programa e `#[derive(Debug)]` | `src/bin/02_exemplo_retangulos.rs` | `cargo run --bin 02_exemplo_retangulos` |
| **5.3** | Sintaxe de Métodos e Funções Associadas | `src/bin/03_sintaxe_metodo.rs` | `cargo run --bin 03_sintaxe_metodo` |

---

## 💡 Conceitos Chave

1. **Tipos de Structs**:
   - **Named Struct**: `struct Usuario { nome: String, idade: u32 }`
   - **Tuple Struct**: `struct Cor(i32, i32, i32)`
   - **Unit Struct**: `struct SempreIgual`

2. **Atalho de Inicialização (*Field Init Shorthand*)**:
   - Se o nome da variável coincidir com o nome do campo da struct, podemos omitir a repetição (`nome` em vez de `nome: nome`).

3. **Struct Update Syntax**:
   - Reutiliza campos não especificados de outra instância: `Usuario { email: novo_email, ..usuario1 }`.

4. **Métodos (`impl`) vs Funções Associadas**:
   - **Método**: Recebe `&self`, `&mut self` ou `self` como primeiro parâmetro. Invocado com sintaxe de ponto (`ret.area()`).
   - **Função Associada**: Não recebe `self` (semelhante a métodos estáticos). Invocada com operador `::` (`Retangulo::quadrado(10)`).

---

## 🎯 Desafio Prático para Commit Diário
1. Crie uma struct `Livro` com campos `titulo`, `autor`, `paginas` e `disponivel`.
2. Adicione métodos `emprestar(&mut self)` e `devolver(&mut self)` que alterem o status do livro.
3. Adicione uma função associada `novo(titulo: &str, autor: &str, paginas: u32) -> Self`.
