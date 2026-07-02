use std::{error, io};
use std::error::Error;
use std::fmt;
use std::fmt::{Display, Formatter};
use std::fs::File;
use std::io::Read;

fn ler_conteudo_arquivo(path_arquivo: &str) -> Result<String, io::Error> {
    let mut file = File::open(path_arquivo)?;
    let mut content = String::new();
    file.read_to_string(&mut content)?;
    Ok(content)
}

#[derive(Debug)]
enum ErroDeTransacao {
    SaldoInsificiente { saldo_atual: f64, tentativa_saque: f64 },
    ErroDeAutenticacao,
    ErroDeRede,
    ErroComFonte { mensagem: String, fonte: Box<dyn Error> }
}

impl Display for ErroDeTransacao {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            ErroDeTransacao::SaldoInsificiente { saldo_atual, tentativa_saque } =>
                write!(
                    f,
                    "Saldo insuficiente: saldo atual é R${}, tentativa de saque é R${}",
                    formatar_moeda(saldo_atual),
                    formatar_moeda(tentativa_saque)
                ),
            ErroDeTransacao::ErroDeAutenticacao => {
                write!(f, "Erro de autenticação: usuário não pôde ser autenticado")
            }
            ErroDeTransacao::ErroDeRede => {
                write!(f, "Erro de rede: não foi possível conectar ao servidor")
            }
            ErroDeTransacao::ErroComFonte { mensagem, fonte } => {
                write!(
                    f,
                    "\
                    Erro com fonte: \
                    {} \
                    ({})\
                    ",
                    mensagem,
                    fonte
                )
            }
        }
    }
}

impl error::Error for ErroDeTransacao {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ErroDeTransacao::ErroComFonte { fonte, .. } => Some(fonte.as_ref()),
            _ => None,
        }
    }
}

fn processar_transacao(
    valor: f64,
    autenticado: bool,
    conexao_estabelecida: bool,
    com_fonte: bool
) -> Result<(), ErroDeTransacao> {
    let saldo = 100.0;
    if valor > saldo {
        return Err(ErroDeTransacao::SaldoInsificiente { saldo_atual: saldo, tentativa_saque: valor })
    }

    if !autenticado {
        return Err(ErroDeTransacao::ErroDeAutenticacao);
    }

    if !conexao_estabelecida {
        return Err(ErroDeTransacao::ErroDeRede);
    }
    if com_fonte {
        let resultado_arquivo = ler_conteudo_arquivo("texto.txt");
        match resultado_arquivo {
            Ok(_) => {},
            Err(error) => {
                return Err(ErroDeTransacao::ErroComFonte {
                    mensagem: "Erro ao abrir arquivo".to_string(),
                    fonte: Box::new(error)
                });
            }
        }
    }

    Ok(())
}

fn main() {
    match processar_transacao(100.0, true, true, true) {
        Ok(()) => println!("Transação processada com sucesso"),
        Err(e) => {
            println!("Falha ao processar transação: {}", e);

            if let Some(source) = e.source() {
                println!("Erro de origem: {:?}", source);
            }
        }
    }
}

fn formatar_moeda(valor: &f64) -> String {
    format!("{:.2}", valor).replace(".", ",")
}