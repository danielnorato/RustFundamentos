// Capítulo 17.3: Padrão de Projeto State (Orientado a Objetos vs Idiomático em Rust)

// Implementação Idiomática em Rust usando o sistema de Tipos (Encoding State in Types)
pub struct PostRascunho {
    conteudo: String,
}

pub struct PostAguardandoRevisao {
    conteudo: String,
}

pub struct PostPublicado {
    conteudo: String,
}

impl PostRascunho {
    pub fn novo() -> PostRascunho {
        PostRascunho {
            conteudo: String::new(),
        }
    }

    pub fn adicionar_texto(&mut self, texto: &str) {
        self.conteudo.push_str(texto);
    }

    // Transição de estado consumindo a posse de 'self'!
    pub fn solicitar_revisao(self) -> PostAguardandoRevisao {
        PostAguardandoRevisao {
            conteudo: self.conteudo,
        }
    }
}

impl PostAguardandoRevisao {
    pub fn aprovar(self) -> PostPublicado {
        PostPublicado {
            conteudo: self.conteudo,
        }
    }
}

impl PostPublicado {
    pub fn conteudo(&self) -> &str {
        &self.conteudo
    }
}

fn main() {
    println!("=== 17.3 Padrão State Garantido em Tempo de Compilação ===");

    let mut post = PostRascunho::novo();
    post.adicionar_texto("Eu comi uma salada no almoço hoje.");

    // O compilador impede acessar post.conteudo() enquanto é um Rascunho!
    let post = post.solicitar_revisao();
    let post = post.aprovar();

    println!("Conteúdo do post publicado com segurança: '{}'", post.conteudo());
}
