# Módulo 07: Pacotes, Crates e Módulos

> Referência Oficial: [Capítulo 7 - Módulos](https://rust-br.github.io/rust-book-pt-br/ch07-00-modules.html)

Este capítulo explica o sistema de módulos em Rust, permitindo a organização e encapsulamento de código em projetos de médio e grande porte.

---

## 📌 Principais Conceitos

1. **Pacote (*Package*)**: Um recurso do Cargo que permite compilar, testar e compartilhar um ou mais crates. Contém um `Cargo.toml`.
2. **Crate**: Uma árvore de módulos que produz um executável (binário) ou uma biblioteca.
3. **Módulos (`mod`)**: Permitem organizar o código em escopos nomeados e controlar a privacidade.
4. **Visibilidade (`pub`)**: Por padrão, todos os itens (funções, structs, enums) em Rust são **privados**. A palavra-chave `pub` torna o item público.
5. **Caminhos (`crate::`, `super::`, `self::`)**:
   - **Absoluto**: Começa da raiz do crate usando `crate::`.
   - **Relativo**: Começa do módulo atual usando `self::` ou do módulo pai usando `super::`.
6. **Importação (`use` e `pub use`)**: Traz caminhos para o escopo atual para evitar repetições. `pub use` re-exporta o item para usuários externos.

---

## 🚀 Como Executar o Exemplo

```bash
cargo run --bin 01_modulos
```

---

## 🎯 Desafio Prático para Commit Diário
1. Divida o módulo de restaurante em arquivos separados no sistema de arquivos (`src/recepcao.rs` e `src/cozinha.rs`).
2. Crie uma struct com campos públicos e privados e verifique os erros de compilação ao tentar acessar um campo privado externamente.
