// Capítulo 15.3: A Trait Drop - Código de Limpeza de Recursos

struct PonteiroCustomizado {
    dados: String,
}

impl Drop for PonteiroCustomizado {
    fn drop(&mut self) {
        println!("Limpando PonteiroCustomizado com os dados: `{}`!", self.dados);
    }
}

fn main() {
    println!("=== 15.3 Trait Drop ===");

    let c = PonteiroCustomizado {
        dados: String::from("meus dados c"),
    };
    let _d = PonteiroCustomizado {
        dados: String::from("meus dados d"),
    };

    println!("Ponteiros criados no escopo.");

    // Forçando a liberação antecipada da memória com std::mem::drop
    drop(c);
    println!("c foi descartado manualmente antes do fim do escopo main.");
}
