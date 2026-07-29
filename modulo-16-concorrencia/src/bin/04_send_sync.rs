// Capítulo 16.4: Traits Extensíveis Send e Sync

// Trait Send: Indica que a posse do tipo pode ser transferida entre threads.
// Trait Sync: Indica que é seguro referenciar o tipo a partir de múltiplas threads (&T).

fn main() {
    println!("=== 16.4 Traits Send e Sync ===");

    println!("Praticamente todos os tipos primitivos em Rust implementam Send e Sync!");
    println!("Tipos como Rc<T> e RefCell<T> NÃO implementam Send/Sync para evitar data races em threads.");
    println!("Para concorrência multithread segura, utilize Arc<T> e Mutex<T> ou canais mpsc.");
}
