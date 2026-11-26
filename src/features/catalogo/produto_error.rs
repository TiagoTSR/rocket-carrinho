use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum ProdutoError {
    NomeVazio,
    NomeMuitoLongo { limite: usize },
    PrecoNegativo,
    PrecoInvalido,
    NaoEncontrado { id: u32 },
}

impl fmt::Display for ProdutoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NomeVazio => write!(f, "O nome do produto é obrigatório."),
            Self::NomeMuitoLongo { limite } => {
                write!(f, "O nome do produto deve ter no máximo {limite} caracteres.")
            }
            Self::PrecoNegativo => write!(f, "O preço do produto não pode ser negativo."),
            Self::PrecoInvalido => write!(f, "O preço do produto deve ser um número finito."),
            Self::NaoEncontrado { id } => write!(f, "Produto {id} não encontrado."),
        }
    }
}

impl std::error::Error for ProdutoError {}
