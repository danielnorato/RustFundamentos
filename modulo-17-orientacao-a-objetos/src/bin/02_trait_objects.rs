// Capítulo 17.2: Usando Trait Objects (dyn Trait) para Polimorfismo Dinâmico

pub trait Desenhavel {
    fn desenhar(&self);
}

pub struct Tela {
    // Box<dyn Desenhavel> é um Trait Object que permite armazenar tipos HETEROGÊNEOS
    // que implementam a trait Desenhavel!
    pub componentes: Vec<Box<dyn Desenhavel>>,
}

impl Tela {
    pub fn executar(&self) {
        for componente in self.componentes.iter() {
            componente.desenhar();
        }
    }
}

pub struct Botao {
    pub largura: u32,
    pub altura: u32,
    pub rotulo: String,
}

impl Desenhavel for Botao {
    fn desenhar(&self) {
        println!("Desenhando Botão '{}' ({}x{})", self.rotulo, self.largura, self.altura);
    }
}

pub struct CaixaTexto {
    pub texto: String,
}

impl Desenhavel for CaixaTexto {
    fn desenhar(&self) {
        println!("Desenhando CaixaTexto com conteúdo: '{}'", self.texto);
    }
}

fn main() {
    println!("=== 17.2 Trait Objects e Polimorfismo Dinâmico ===");

    let tela = Tela {
        componentes: vec![
            Box::new(Botao {
                largura: 50,
                altura: 10,
                rotulo: String::from("OK"),
            }),
            Box::new(CaixaTexto {
                texto: String::from("Digite seu e-mail aqui..."),
            }),
        ],
    };

    tela.executar();
}
