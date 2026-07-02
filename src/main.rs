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
