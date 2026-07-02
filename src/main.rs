use std::error;
use std::error::Error;
use std::fmt;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
enum ErroDeTransacao {
    SaldoInsificiente { saldo_atual: f64, tentativa_saque: f64 },
    ErroDeAutenticacao,
    ErroDeRede,
}

impl Display for ErroDeTransacao {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            ErroDeTransacao::SaldoInsificiente { saldo_atual, tentativa_saque } =>
                write!(
                    f,
                    "Saldo insuficiente: saldo atual é {}, tentativa de saque é {}",
                    saldo_atual,
                    tentativa_saque
                ),
            ErroDeTransacao::ErroDeAutenticacao => {
                write!(f, "Erro de autenticação: usuário não pôde ser autenticado")
            }
            ErroDeTransacao::ErroDeRede => {
                write!(f, "Erro de rede: não foi possível conectar ao servidor")
            }
        }
    }
}

impl error::Error for ErroDeTransacao {}

fn processar_transacao(valor: f64) -> Result<(), ErroDeTransacao> {
    let saldo = 100.0;
    if valor > saldo {
        return Err(ErroDeTransacao::SaldoInsificiente { saldo_atual: saldo, tentativa_saque: valor })
    }

    let autenticado = false;
    if !autenticado {
        return Err(ErroDeTransacao::ErroDeAutenticacao);
    }
    
    let conexao_estabelecida = false;
    if !conexao_estabelecida {
        return Err(ErroDeTransacao::ErroDeRede);
    }
    
    Ok(())
}

fn main() {
    match processar_transacao(200.0) { 
        Ok(_) => println!("Transação processada com sucesso"),
        Err(e) => {
            println!("Falha ao processar transação: {}", e);
            
            if let Some(source) = e.source() {
                println!("Erro de origem: {:?}", source);
            }
        }
    }
}