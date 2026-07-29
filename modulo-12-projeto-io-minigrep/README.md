# Módulo 12: Projeto Prático de E/S (`minigrep`)

> Referência Oficial: [Capítulo 12 - Um Projeto de E/S](https://rust-br.github.io/rust-book-pt-br/ch12-00-an-io-project.html)

Neste capítulo prático, construímos uma versão simplificada da ferramenta de linha de comando `grep` (`minigrep`), aplicando conceitos de manipulação de arquivos, argumentos CLI, variáveis de ambiente e mensagens para `stderr`.

---

## 📌 Funcionalidades Desenvolvidas

1. **Leitura de Argumentos de Linha de Comando (`env::args`)**.
2. **Leitura do Conteúdo de Arquivos (`fs::read_to_string`)**.
3. **Refatoração Modular**: Separação clara entre `main.rs` (análise de entrada e tratamento de saída) e `lib.rs` (lógica de negócios).
4. **Desenvolvimento Guiado por Testes (TDD)** para a função de busca.
5. **Busca Sensível e Insensível a Maiúsculas/Minúsculas** ativada por Variável de Ambiente (`IGNORE_CASE=1`).
6. **Direcionamento de Erros para a Saída de Erro Padrão (`eprintln!`)**.

---

## 🚀 Como Executar o Projetinho

```bash
# Busca comum (Case Sensitive)
cargo run -p modulo-12-projeto-io-minigrep -- "para" modulo-12-projeto-io-minigrep/src/lib.rs

# Busca ignorando Maiúsculas/Minúsculas (Case Insensitive)
IGNORE_CASE=1 cargo run -p modulo-12-projeto-io-minigrep -- "RUST" modulo-12-projeto-io-minigrep/src/lib.rs
```

---

## 🎯 Desafio Prático para Commit Diário
1. Adicione suporte para exibir o **número da linha** em que a ocorrência foi encontrada.
2. Adicione uma nova flag `-c` ou `--count` para apenas contar o total de ocorrências encontradas.
