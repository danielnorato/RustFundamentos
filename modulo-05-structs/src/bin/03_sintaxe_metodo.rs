// Capítulo 5.3: Sintaxe do Método (Blocos impl, &self e Funções Associadas)

#[derive(Debug)]
struct Retangulo {
    largura: u32,
    altura: u32,
}

// Bloco impl contém métodos e funções associadas à struct Retangulo
impl Retangulo {
    // Método: Recebe &self como primeiro parâmetro
    fn area(&self) -> u32 {
        self.largura * self.altura
    }

    fn contem(&self, outro: &Retangulo) -> bool {
        self.largura > outro.largura && self.altura > outro.altura
    }

    // Função Associada (Construtor / Factory function): Não recebe self!
    // É chamada com a sintaxe :: (ex: Retangulo::quadrado(10))
    fn quadrado(tamanho: u32) -> Self {
        Self {
            largura: tamanho,
            altura: tamanho,
        }
    }
}

fn main() {
    println!("=== 5.3 Sintaxe do Método ===");

    let ret1 = Retangulo {
        largura: 30,
        altura: 50,
    };
    let ret2 = Retangulo {
        largura: 10,
        altura: 40,
    };
    let ret3 = Retangulo {
        largura: 60,
        altura: 45,
    };

    println!("Área de ret1 via método .area(): {}", ret1.area());
    println!("ret1 consegue conter ret2? {}", ret1.contem(&ret2));
    println!("ret1 consegue conter ret3? {}", ret1.contem(&ret3));

    // Chamando função associada (sem self)
    let q = Retangulo::quadrado(25);
    println!("Quadrado criado via função associada: {:?}", q);
}
