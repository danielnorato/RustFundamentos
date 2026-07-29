// Capítulo 6.2: O Operador match (Casamento de Padrões e Exaustividade)

#[derive(Debug)]
enum Estado {
    SaoPaulo,
    RioDeJaneiro,
    MinasGerais,
}

enum Moeda {
    UmCentavo,
    CincoCentavos,
    DezCentavos,
    VinteCincoCentavos(Estado), // Variante com valor associado
}

fn valor_em_centavos(moeda: Moeda) -> u8 {
    match moeda {
        Moeda::UmCentavo => 1,
        Moeda::CincoCentavos => 5,
        Moeda::DezCentavos => 10,
        Moeda::VinteCincoCentavos(estado) => {
            println!("Moeda comemorativa do estado: {:?}!", estado);
            25
        }
    }
}

fn mais_um(x: Option<i32>) -> Option<i32> {
    // match em Rust exige tratar TODOS os casos possíveis (Exaustividade)
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

fn main() {
    println!("=== 6.2 Operador match ===");

    let m1 = Moeda::VinteCincoCentavos(Estado::SaoPaulo);
    println!("Valor: {} centavos", valor_em_centavos(m1));

    let cinco = Some(5);
    let seis = mais_um(cinco);
    let nenhum = mais_um(None);

    println!("seis: {:?}, nenhum: {:?}", seis, nenhum);

    // Coringa / Padrão genérico (_) para capturar qualquer outro valor
    let valor_dado = 9;
    match valor_dado {
        1 => println!("Tirou 1"),
        6 => println!("Tirou 6"),
        _ => println!("Tirou outro valor ({})", valor_dado),
    }
}
