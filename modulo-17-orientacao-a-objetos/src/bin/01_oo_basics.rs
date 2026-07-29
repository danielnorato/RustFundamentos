// Capítulo 17.1: Características de POO em Rust - Encapsulamento com Structs e pub

pub struct ColecaoAveriguada {
    lista: Vec<i32>,
    media: f64,
}

impl ColecaoAveriguada {
    pub fn new() -> ColecaoAveriguada {
        ColecaoAveriguada {
            lista: vec![],
            media: 0.0,
        }
    }

    pub fn adicionar(&mut self, valor: i32) {
        self.lista.push(valor);
        self.atualizar_media();
    }

    pub fn remover(&mut self) -> Option<i32> {
        let resultado = self.lista.pop();
        match resultado {
            Some(val) => {
                self.atualizar_media();
                Some(val)
            }
            None => None,
        }
    }

    pub fn media(&self) -> f64 {
        self.media
    }

    fn atualizar_media(&mut self) {
        let total: i32 = self.lista.iter().sum();
        self.media = total as f64 / self.lista.len() as f64;
    }
}

fn main() {
    println!("=== 17.1 Encapsulamento em Rust ===");

    let mut colecao = ColecaoAveriguada::new();
    colecao.adicionar(10);
    colecao.adicionar(20);
    colecao.adicionar(30);

    println!("Média calculada com estado encapsulado: {}", colecao.media());
}
