use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum PedidoError {
    ClienteIdInvalido,
    ValorNegativo,
    ValorInvalido,
    ClienteNaoEncontrado { id: u32 },
    ItemNaoEncontrado { pedido_id: u32, produto_id: u32 },
}

impl fmt::Display for PedidoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ClienteIdInvalido => write!(f, "Informe um cliente válido para o pedido."),
            Self::ValorNegativo => write!(f, "O total do pedido não pode ser negativo."),
            Self::ValorInvalido => write!(f, "O total do pedido deve ser um número finito."),
            Self::ClienteNaoEncontrado { id } => {
                write!(f, "Não foi possível criar o pedido: cliente {id} não encontrado.")
            }
            Self::ItemNaoEncontrado { pedido_id, produto_id } => {
                write!(f, "O produto {produto_id} não está no pedido {pedido_id}.")
            }
        }
    }
}

impl std::error::Error for PedidoError {}
