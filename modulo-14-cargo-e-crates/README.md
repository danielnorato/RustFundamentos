# Módulo 14: Mais sobre Cargo e Crates.io

> Referência Oficial: [Capítulo 14 - Mais sobre Cargo](https://rust-br.github.io/rust-book-pt-br/ch14-00-more-about-cargo.html)

Neste capítulo, exploramos os recursos avançados do Cargo para publicar bibliotecas no Crates.io, organizar ecossistemas com Workspaces e customizar o processo de build.

---

## 📌 Tópicos do Capítulo

1. **Perfis de Compilação (*Release Profiles*)**:
   - Configurações no `Cargo.toml` (`[profile.dev]` vs `[profile.release]`).
   - `opt-level`: Nível de otimização (0 a 3).

2. **Documentação com `rustdoc`**:
   - Comentários de documentação para o item seguinte: `///`.
   - Comentários de documentação para o módulo/crate pai: `//!`.
   - Testes de Documentação (*Doctests*): Exemplos em código Markdown dentro do `///` são compilados e executados durante o `cargo test`!
   - Gerar documentação local HTML: `cargo doc --open`.

3. **Publicação no Crates.io**:
   - `cargo login <token>`.
   - Metadados obrigatórios no `Cargo.toml`: `description`, `license`, `repository`.
   - Publicar crate: `cargo publish`.

4. **Cargo Workspaces**:
   - Permite gerenciar múltiplos pacotes relacionados em um único repositório Git.

---

## 🚀 Como Gerar a Documentação

```bash
cargo doc --open -p modulo-14-cargo-e-crates
```

---

## 🎯 Desafio Prático para Commit Diário
1. Adicione comentários de documentação no formato `///` com seções `# Panics` e `# Errors` na biblioteca do `minigrep` (Módulo 12).
2. Execute `cargo doc --open` e navegue pela documentação HTML gerada localmente.
