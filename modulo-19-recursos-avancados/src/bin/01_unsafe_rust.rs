// Capítulo 19.1: Unsafe Rust - Desativando as Garantias de Segurança do Compilador

fn main() {
    println!("=== 19.1 Unsafe Rust ===");

    // Superpoderes do Unsafe Rust:
    // 1. Desreferenciar ponteiros brutos (raw pointers *const T e *mut T)
    // 2. Chamar funções ou métodos unsafe (incluindo FFI C)
    // 3. Implementar um trait unsafe
    // 4. Acessar ou modificar uma variável estática mutável
    // 5. Acessar campos de uma union

    let mut num = 5;

    // Criando ponteiros brutos (seguro)
    let r1 = &num as *const i32;
    let r2 = &mut num as *mut i32;

    // Desreferenciando exige bloco unsafe!
    unsafe {
        println!("r1 aponta para: {}", *r1);
        println!("r2 aponta para: {}", *r2);
    }
}
