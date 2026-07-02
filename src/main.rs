use std::error::Error;
use std::fmt::{Display, Formatter};
use regex::Regex;

#[derive(Debug)]
enum ValidationError<'a> {
    EmptyName(&'a str),
    NonUniqueName(&'a str),
    InvalidFormat(&'a str),
}

impl<'a> Display for ValidationError<'a> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl<'a> Error for ValidationError<'a> {}

fn validar_nome(nome: &str, nomes_existentes: &[&str]) -> Result<(), Box<dyn Error>> {
    if nome.is_empty() {
        return Err(Box::new(ValidationError::EmptyName("O nome deve ser único.")));
    }

    if nomes_existentes.contains(&nome) {
        return Err(Box::new(ValidationError::NonUniqueName("O nome deve ser válido.")));
    }

    let regex = Regex::new(r"^[a-zA-Z\s]+$").unwrap();
    if !regex.is_match(nome) {
        return Err(Box::new(ValidationError::InvalidFormat("O nome não pode ser vazio.")));
    }
    Ok(())
}

fn main() {
    let nomes_existentes = vec!["Alice", "Bob"];
    match validar_nome("Bob", &nomes_existentes) {
        Ok(_) => println!("Nome válido"),
        Err(e) => println!("Erro de validação: {}", e),
    }

    match validar_nome("", &nomes_existentes) {
        Ok(_) => println!("Nome válido"),
        Err(e) => println!("Erro de validação: {}", e),
    }

    match validar_nome("123 Denison", &nomes_existentes) {
        Ok(_) => println!("Nome válido"),
        Err(e) => println!("Erro de validação: {}", e),
    }

    match validar_nome("Denison", &nomes_existentes) {
        Ok(_) => println!("Nome válido"),
        Err(e) => println!("Erro de validação: {}", e),
    }

    match validar_nome("Alice", &nomes_existentes) {
        Ok(_) => println!("Nome válido"),
        Err(e) => {
            match e.downcast_ref::<ValidationError>().unwrap() {
                ValidationError::EmptyName(err) => println!("Erro de validação: {}", err),
                ValidationError::NonUniqueName(err) => {
                    println!("Erro de validação: {}", err);
                    println!("Por favor, escolha um nome diferente.");
                }
                ValidationError::InvalidFormat(err) => println!("Erro de validação: {}", err),
            }
        },
    }
}