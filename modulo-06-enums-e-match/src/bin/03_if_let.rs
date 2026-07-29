// Capítulo 6.3: Controle de Fluxo Conciso com if let

fn main() {
    println!("=== 6.3 Controle de Fluxo Conciso com if let ===");

    let algum_valor_u8 = Some(3u8);

    // Usando match tradicional (mais verboso quando nos importamos apenas com 1 caso)
    match algum_valor_u8 {
        Some(3) => println!("match: Três!"),
        _ => (),
    }

    // Usando 'if let' para sintaxe mais limpa quando queremos tratar apenas um padrão
    if let Some(3) = algum_valor_u8 {
        println!("if let: Três!");
    } else {
        println!("if let: Outro valor");
    }
}
