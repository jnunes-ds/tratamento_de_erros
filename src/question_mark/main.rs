use std::fs::File;
use std::io::{Error, Read};

fn ler_arquivo(nome: &str) -> Result<String, Error> {
    let mut file = File::open(nome)?;
    let mut buffer = String::new();
    file.read_to_string(&mut buffer)?;
    Ok(buffer)
}

fn e_par(numero: i32) -> Result<bool, String> {
    if numero % 2 == 0 {
        Ok(true)
    } else {
        Err(format!("O número {} é ímpar", numero))
    }
}

fn testando_se_numero_e_par(numero: i32) -> Result<i32, String> {
    e_par(numero)?;
    Ok(numero)
}

fn main() {
    match ler_arquivo("meu_arquivo.txt") {
        Ok(conteudo) => {
            println!("Conteúdo do arquivo:");
            println!();
            println!("{}", conteudo)
        },
        Err(erro) => println!("Erro ao ler o arquivo: {}", erro),
    }

    match testando_se_numero_e_par(5) {
        Ok(numero) => println!("O número {} é par", numero),
        Err(erro) => println!("Erro: {}", erro),
    }
}