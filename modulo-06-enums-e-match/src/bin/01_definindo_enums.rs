// Capítulo 6.1: Definindo uma Enum e o tipo Option<T>

// Enums em Rust podem carregar dados de diferentes tipos em cada variante!
#[derive(Debug)]
enum Mensagem {
    Sair,
    Mover { x: i32, y: i32 }, // Anônima com campos nomeados
    Escrever(String),         // Contém uma String
    MudarCor(i32, i32, i32),  // Contém uma tupla (RGB)
}

impl Mensagem {
    fn chamar(&self) {
        println!("Chamando mensagem: {:?}", self);
    }
}

fn main() {
    println!("=== 6.1 Definindo uma Enum ===");

    let m1 = Mensagem::Escrever(String::from("Olá Rustaceans"));
    let m2 = Mensagem::Mover { x: 10, y: 20 };
    let m3 = Mensagem::MudarCor(255, 0, 0);
    let m4 = Mensagem::Sair;

    m1.chamar();
    m2.chamar();
    m3.chamar();
    m4.chamar();

    // --- O Enum Option<T> (Substituto seguro para null em Rust) ---
    let algum_numero: Option<i32> = Some(5);
    let alguma_string: Option<&str> = Some("uma string");
    let numero_ausente: Option<i32> = None;

    println!("Option Some: {:?}", algum_numero);
    println!("Option None: {:?}", numero_ausente);
}
