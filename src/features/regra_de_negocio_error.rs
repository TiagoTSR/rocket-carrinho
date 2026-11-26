use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum RegraDeNegocioError {
    NomeVazio,
    NomeMuitoLongo { limite: usize },
    TelefoneInvalido,
    ValorNegativo,
    ValorInvalido,
    ClienteIdInvalido,
}

impl fmt::Display for RegraDeNegocioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NomeVazio => write!(f, "O nome não pode ficar vazio"),
            Self::NomeMuitoLongo { limite } => {
                write!(f, "O nome excede o limite de {limite} caracteres")
            }
            Self::TelefoneInvalido => write!(f, "O telefone deve conter apenas números"),
            Self::ValorNegativo => write!(f, "O valor não pode ser negativo"),
            Self::ValorInvalido => write!(f, "O valor precisa ser finito"),
            Self::ClienteIdInvalido => write!(f, "O cliente informado é inválido"),
        }
    }
}

impl std::error::Error for RegraDeNegocioError {}
