/// # Operador Option
/// encontrar_divisor
/// coloque um número do tipo i32 e receba um Option<i32>
/// ## Exemplo
/// ```rust
///fn main() {
///   let numero = 6;
///   match encontrar_divisor(numero) {
///       Some(divisor) => println!("O divisor é: {}", divisor),
///       None => println!("Nenhum divisor encontrado para {}", numero),
///   }
/// }
/// ```
fn encontrar_divisor(numero: i32) -> Option<i32> {
    for divisor in 2..numero {
        if numero % divisor == 0 {
            return Some(divisor);
        }
    }
    None
}

fn main() {
    let numero = 6;
    match encontrar_divisor(numero) {
        Some(divisor) => println!("O divisor é: {}", divisor),
        None => println!("Nenhum divisor encontrado para {}", numero),
    }
}
