// Capítulo 18.2: Refutabilidade: Quando um Padrão Pode Falhar no Match

fn main() {
    println!("=== 18.2 Refutabilidade em Padrões ===");

    // Padrões Irrefutáveis: Casam com qualquer valor possível.
    // Exemplo: `let x = 5;` (x aceita qualquer i32).

    // Padrões Refutáveis: Podem falhar para alguns valores.
    // Exemplo: `Some(x)` falha se o valor for `None`.

    let algum_opcao: Option<i32> = Some(5);

    // O compilador exige padrões irrefutáveis em `let` comum.
    // Descomentar a linha abaixo gera ERRO DE COMPILAÇÃO:
    // let Some(x) = algum_opcao;

    // Para padrões refutáveis, use `if let` ou `match`:
    if let Some(x) = algum_opcao {
        println!("Casamento seguro com padrão refutável: {}", x);
    }
}
