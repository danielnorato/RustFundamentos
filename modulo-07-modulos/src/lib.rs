// Capítulo 7: Gerenciando Projetos com Pacotes, Crates e Módulos

// Definição do módulo de restaurante
pub mod recepcao {
    pub mod hospedagem {
        pub fn adicionar_na_lista_espera() {
            println!("Adicionado à lista de espera!");
        }

        fn acomodar_na_mesa() {
            println!("Acomodado na mesa.");
        }
    }

    pub mod atendimento {
        pub fn anotar_pedido() {
            println!("Pedido anotado!");
        }
    }
}

pub mod cozinha {
    pub struct CafeManha {
        pub torrada: String,
        fruta_do_dia: String, // Campo privado
    }

    impl CafeManha {
        pub fn preparar(torrada: &str) -> CafeManha {
            CafeManha {
                torrada: String::from(torrada),
                fruta_do_dia: String::from("Maçã"),
            }
        }
    }
}

// Re-exportando com 'pub use'
pub use crate::recepcao::hospedagem;
