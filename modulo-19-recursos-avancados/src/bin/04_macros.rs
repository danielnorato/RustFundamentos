// Capítulo 19.4: Macros Declarativas (macro_rules!) e Procedurais

// Definindo uma Macro Declarativa com macro_rules!
#[macro_export]
macro_rules! meu_vetor {
    ( $( $x:expr ),* ) => {
        {
            let mut temp_vec = Vec::new();
            $(
                temp_vec.push($x);
            )*
            temp_vec
        }
    };
}

fn main() {
    println!("=== 19.4 Macros em Rust ===");

    let v = meu_vetor![1, 2, 3, 4, 5];
    println!("Vetor criado com a macro meu_vetor!: {:?}", v);
}
