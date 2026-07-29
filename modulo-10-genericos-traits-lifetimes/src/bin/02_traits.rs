// Capítulo 10.2: Traits: Definindo Comportamento Compartilhado

pub trait Resumivel {
    fn resumir_autor(&self) -> String;

    // Método com implementação padrão (default implementation)
    fn resumir(&self) -> String {
        format!("(Leia mais de {}...)", self.resumir_autor())
    }
}

pub struct ArtigoNoticia {
    pub titulo: String,
    pub localizacao: String,
    pub autor: String,
}

impl Resumivel for ArtigoNoticia {
    fn resumir_autor(&self) -> String {
        format!("{}", self.autor)
    }

    fn resumir(&self) -> String {
        format!("{}, por {} ({})", self.titulo, self.autor, self.localizacao)
    }
}

pub struct Tweet {
    pub usuario: String,
    pub conteudo: String,
}

impl Resumivel for Tweet {
    fn resumir_autor(&self) -> String {
        format!("@{}", self.usuario)
    }
}

// Aceitando Traits como Parâmetros (impl Trait)
pub fn notificar(item: &impl Resumivel) {
    println!("Notificação urgente! {}", item.resumir());
}

fn main() {
    println!("=== 10.2 Traits em Rust ===");

    let tweet = Tweet {
        usuario: String::from("rustlang"),
        conteudo: String::from("Rust 1.96 lançado com novidades incríveis!"),
    };

    let artigo = ArtigoNoticia {
        titulo: String::from("Avanços em IA e Rust"),
        localizacao: String::from("São Paulo"),
        autor: String::from("Daniel Souza"),
    };

    println!("Resumo do Tweet: {}", tweet.resumir());
    println!("Resumo do Artigo: {}", artigo.resumir());

    notificar(&tweet);
    notificar(&artigo);
}
