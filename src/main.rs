use std::error::Error;
use std::fmt::{Display, Formatter};
use regex::Regex;

#[derive(Debug)]
enum ValidationError {
    EmptyName,
    NonUniqueName,
    InvalidFormat,
}

impl Display for ValidationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl Error for ValidationError {}

fn validar_nome(nome: &str, nomes_existentes: &[&str]) -> Result<(), Box<dyn Error>> {
    if nome.is_empty() {
        return Err(Box::new(ValidationError::EmptyName));
    }

    if nomes_existentes.contains(&nome) {
        return Err(Box::new(ValidationError::NonUniqueName));
    }

    let regex = Regex::new(r"^[a-zA-Z\s]+$]").unwrap();
    if !regex.is_match(nome) {
        return Err(Box::new(ValidationError::InvalidFormat));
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
            match *e.downcast_ref::<ValidationError>().unwrap() {
                ValidationError::EmptyName => println!("Erro de validação: o nome está vazio"),
                ValidationError::NonUniqueName => {
                    println!("Erro de validação: o nome não é único");
                    println!("Por favor, escolha um nome diferente.");
                },
                ValidationError::InvalidFormat => println!("Erro de validação: o formato do nome é inválido"),
            }
        },
    }
}