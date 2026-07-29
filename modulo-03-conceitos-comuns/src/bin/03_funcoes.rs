// Capítulo 3.3: Funções, Parâmetros e Expressões vs Instruções

fn main() {
    println!("=== 3.3 Funções ===");

    outra_funcao(5, '🦀');

    // Instruções (Statements) executam ações e NÃO retornam valor.
    // Expressões (Expressions) avaliam para um valor resultante.
    let y = {
        let x = 3;
        x + 1 // Sem ponto e vírgula no final = Expressão retornada
    };

    println!("O valor de y vindo do bloco de expressão é: {}", y);

    let soma = somar(10, 20);
    println!("Resultado da soma: {}", soma);
}

// Parâmetros em funções devem obrigatoriamente ter seus tipos anotados
fn outra_funcao(valor: i32, unidade: char) {
    println!("O valor passado é: {}{}", valor, unidade);
}

// O tipo de retorno é especificado com ->
fn somar(a: i32, b: i32) -> i32 {
    a + b // Retorno implícito da expressão
}
