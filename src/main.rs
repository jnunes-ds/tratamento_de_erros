fn calcular_raiz_quadrada(numero: f64) -> Result<f64, String> {
    if numero >= 0.0 {
        Ok(numero.sqrt()) // Retorna a raiz quadrada do número
    } else {
        Err(String::from("Número negativo não tem raiz quadrada real")) // Retorna um erro
    }
}

fn main() {
    let numero = 9f64;
    match calcular_raiz_quadrada(numero) {
        Ok(raiz) => println!("A raiz quadrada de {} é {}", numero, raiz),
        Err(erro) => println!("Erro: {}", erro),
    }
}