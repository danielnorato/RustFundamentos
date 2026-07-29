// Capítulo 5.1: Definindo e Instanciando Structs (Named Structs, Tuple Structs, Unit Structs)

struct Usuario {
    ativo: bool,
    nome_usuario: String,
    email: String,
    contagem_acessos: u64,
}

// Tuple Structs (Structs de Tupla)
struct Cor(i32, i32, i32);
struct Ponto(i32, i32, i32);

// Unit-like Struct (Struct Sem Campos)
struct SempreIgual;

fn main() {
    println!("=== 5.1 Definindo e Instanciando Structs ===");

    // Instanciação imutável
    let usuario1 = criar_usuario(
        String::from("dev@rust.br"),
        String::from("rustacean123"),
    );

    println!("Usuário 1: {} ({})", usuario1.nome_usuario, usuario1.email);

    // Sintaxe de Atualização de Struct (Struct Update Syntax)
    let usuario2 = Usuario {
        email: String::from("novo@rust.br"),
        ..usuario1 // Copia/Move os demais campos de usuario1
    };

    println!("Usuário 2 criado a partir de usuario1: {}", usuario2.email);

    // Instanciando Tuple Structs
    let preto = Cor(0, 0, 0);
    let origem = Ponto(0, 0, 0);
    println!("Cor RGB: ({}, {}, {})", preto.0, preto.1, preto.2);
    println!("Ponto 3D: ({}, {}, {})", origem.0, origem.1, origem.2);

    let _sujeito = SempreIgual;
}

fn criar_usuario(email: String, nome_usuario: String) -> Usuario {
    Usuario {
        ativo: true,
        nome_usuario, // Field Init Shorthand quando a variável tem o mesmo nome do campo
        email,
        contagem_acessos: 1,
    }
}
