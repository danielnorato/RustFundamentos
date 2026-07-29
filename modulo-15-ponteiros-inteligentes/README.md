# Módulo 15: Ponteiros Inteligentes (Smart Pointers)

> Referência Oficial: [Capítulo 15 - Ponteiros Inteligentes](https://rust-br.github.io/rust-book-pt-br/ch15-00-smart-pointers.html)

Ponteiros inteligentes são estruturas de dados que atuam como ponteiros, mas possuem metadados e recursos adicionais (como contagem de referências e código de limpeza automática).

---

## 📌 Tópicos do Capítulo

| Seção | Tópico | Código Exemplo | Comando de Execução |
|---|---|---|---|
| **15.1** | `Box<T>`: Alocação no Heap | `src/bin/01_box.rs` | `cargo run --bin 01_box` |
| **15.2** | Trait `Deref`: Tratando Smart Pointers como Referências | `src/bin/02_deref.rs` | `cargo run --bin 02_deref` |
| **15.3** | Trait `Drop`: Limpeza Automática de Recursos | `src/bin/03_drop.rs` | `cargo run --bin 03_drop` |
| **15.4** | `Rc<T>`: Contagem de Referências Múltiplas | `src/bin/04_rc.rs` | `cargo run --bin 04_rc` |
| **15.5** | `RefCell<T>`: Mutabilidade Interior (*Runtime Borrowing*) | `src/bin/05_refcell.rs` | `cargo run --bin 05_refcell` |
| **15.6** | Prevenindo Ciclos de Referência com `Weak<T>` | `src/bin/06_reference_cycles.rs` | `cargo run --bin 06_reference_cycles` |

---

## 💡 Matriz Comparativa de Smart Pointers

| Smart Pointer | Propriedade | Mutabilidade | Verificação de Borrowing | Uso Principal |
|---|---|---|---|---|
| `Box<T>` | Posse única | Imutável / Mutável | Tempo de Compilação | Dados grandes na Heap ou tipos recursivos |
| `Rc<T>` | Posse múltipla | Apenas Imutável | Tempo de Compilação | Múltiplos donos na mesma thread |
| `RefCell<T>` | Posse única | Mutabilidade Interior | **Tempo de Execução** | Mutar dados internos através de `&T` |

---

## 🎯 Desafio Prático para Commit Diário
1. Implemente uma árvore binária onde cada nó contém um valor, ponteiros para os filhos esquerdo/direito com `Option<Box<No<T>>>` e um ponteiro opcional fraco para o pai `Weak<RefCell<No<T>>>`.
