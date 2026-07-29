// Capítulo 11: Escrevendo e Organizando Testes Automatizados em Rust

pub struct Retangulo {
    pub largura: u32,
    pub altura: u32,
}

impl Retangulo {
    pub fn pode_conter(&self, outro: &Retangulo) -> bool {
        self.largura > outro.largura && self.altura > outro.altura
    }
}

pub fn somar_dois(a: i32) -> i32 {
    a + 2
}

pub fn saudacao(nome: &str) -> String {
    format!("Olá {}!", nome)
}

pub struct Palpite {
    valor: i32,
}

impl Palpite {
    pub fn novo(valor: i32) -> Palpite {
        if valor < 1 {
            panic!("O valor do palpite deve ser maior ou igual a 1, recebido {}.", valor);
        } else if valor > 100 {
            panic!("O valor do palpite deve ser menor ou igual a 100, recebido {}.", valor);
        }

        Palpite { valor }
    }
}

// Módulo de Testes Unitários
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maior_pode_conter_menor() {
        let maior = Retangulo { largura: 8, altura: 7 };
        let menor = Retangulo { largura: 5, altura: 1 };

        // assert! avalia para um booleano
        assert!(maior.pode_conter(&menor));
    }

    #[test]
    fn menor_nao_pode_conter_maior() {
        let maior = Retangulo { largura: 8, altura: 7 };
        let menor = Retangulo { largura: 5, altura: 1 };

        assert!(!menor.pode_conter(&maior));
    }

    #[test]
    fn it_adds_two() {
        // assert_eq! verifica igualdade
        assert_eq!(4, somar_dois(2));
    }

    #[test]
    fn saudacao_contem_nome() {
        let resultado = saudacao("Carol");
        // Mensagens personalizadas de falha no teste
        assert!(
            resultado.contains("Carol"),
            "A saudação não continha o nome, o valor foi '{}'",
            resultado
        );
    }

    #[test]
    #[should_panic(expected = "menor ou igual a 100")]
    fn maior_que_100_dispara_panic() {
        Palpite::novo(200);
    }

    #[test]
    fn teste_com_result() -> Result<(), String> {
        if 2 + 2 == 4 {
            Ok(())
        } else {
            Err(String::from("dois mais dois não foi igual a quatro"))
        }
    }
}
