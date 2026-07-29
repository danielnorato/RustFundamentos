// Capítulo 9.3: Entrar em panic! ou Não Entrar em panic! (Validação com Tipos Customizados)

pub struct Guess {
    valor: i32,
}

impl Guess {
    // Encapsulando a regra de negócio no construtor para garantir invariantes
    pub fn new(valor: i32) -> Guess {
        if valor < 1 || valor > 100 {
            panic!("O valor do palpite deve estar entre 1 e 100, recebido {}", valor);
        }

        Guess { valor }
    }

    pub fn valor(&self) -> i32 {
        self.valor
    }
}

fn main() {
    println!("=== 9.3 Quando Entrar em Panic vs Retornar Result ===");

    let palpite_valido = Guess::new(42);
    println!("Palpite válido criado: {}", palpite_valido.valor());

    println!("Tentando criar palpite inválido que dispara panic de contrato...");
    // let palpite_invalido = Guess::new(200); // Dispara o panic de validação!
}
