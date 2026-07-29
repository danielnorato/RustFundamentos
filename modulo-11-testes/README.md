# Módulo 11: Escrevendo Testes Automatizados

> Referência Oficial: [Capítulo 11 - Escrevendo Testes](https://rust-br.github.io/rust-book-pt-br/ch11-00-testing.html)

Testes em Rust são cidadãos de primeira classe na linguagem. O suporte a testes unitários e de integração vem embutido por padrão.

---

## 📌 Tópicos do Capítulo

1. **Estrutura de um Teste**:
   - Atributo `#[test]` identifica funções de teste.
   - Macros de asserção: `assert!`, `assert_eq!`, `assert_ne!`.
   - Atributo `#[should_panic]` para testar condições de erro.
   - Retorno de `Result<(), E>` em funções de teste.

2. **Controlando a Execução dos Testes (`cargo test`)**:
   - Rodar testes em paralelo (padrão) ou em thread única: `cargo test -- --test-threads=1`.
   - Mostrar saída do `println!` em testes que passam: `cargo test -- --nocapture`.
   - Rodar apenas testes específicos por nome: `cargo test nome_do_teste`.
   - Ignorar testes demorados com `#[ignore]` e rodá-los com `cargo test -- --ignored`.

3. **Organização de Testes**:
   - **Testes Unitários**: Ficam no próprio arquivo do código fonte dentro do módulo `#[cfg(test)] mod tests`. Podem testar funções privadas!
   - **Testes de Integração**: Ficam na pasta `tests/` na raiz do crate e testam a API pública.

---

## 🚀 Como Executar os Testes

```bash
cargo test -p modulo-11-testes
```

---

## 🎯 Desafio Prático para Commit Diário
1. Crie uma pasta `tests/` dentro do `modulo-11-testes` e adicione um arquivo de teste de integração `integracao_test.rs`.
2. Implemente uma função com lógica complexa e adicione uma suíte com pelo menos 5 cenários de testes unitários cobrindo casos de borda.
