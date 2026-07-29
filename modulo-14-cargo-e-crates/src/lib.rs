//! # Módulo 14 - Coleção de Utilitários e Documentação com Rustdoc
//!
//! `modulo_14_cargo_e_crates` é um exemplo de como documentar bibliotecas públicas
//! em Rust utilizando comentários `///` e `//!`.

/// Adiciona um ao número fornecido.
///
/// # Exemplos
///
/// ```
/// let resposta = modulo_14_cargo_e_crates::adicionar_um(5);
/// assert_eq!(6, resposta);
/// ```
pub fn adicionar_um(x: i32) -> i32 {
    x + 1
}
