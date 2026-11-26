use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum ClienteError {
    NomeVazio,
    NomeMuitoLongo { limite: usize },
    TelefoneInvalido,
    NaoEncontrado { id: u32 },
}

impl fmt::Display for ClienteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NomeVazio => write!(f, "O nome do cliente é obrigatório."),
            Self::NomeMuitoLongo { limite } => {
                write!(f, "O nome do cliente deve ter no máximo {limite} caracteres.")
            }
            Self::TelefoneInvalido => {
                write!(f, "O telefone do cliente deve conter apenas números.")
            }
            Self::NaoEncontrado { id } => write!(f, "Cliente {id} não encontrado."),
        }
    }
}

impl std::error::Error for ClienteError {}
