use crate::features::carrinho::pedido_view::PedidoView;
use crate::features::carrinho::{pedido_produto_repositorio, pedido_repositorio};
use crate::features::catalogo::produto_repositorio;
use crate::features::carrinho::models::pedido::Pedido;
use crate::infrastructure::database::establish_connection;
use crate::errors::AppError;
use crate::features::carrinho::pedido_error::PedidoError;
use crate::features::catalogo::produto_error::ProdutoError;
use rusqlite::Error as SqlError;

pub fn adicionar(cliente_id: u32, produto_id: u32) -> Result<(), AppError> {
    let conn = establish_connection()?;

    let pedido = match pedido_repositorio::ativo(&conn, cliente_id) {
        Ok(Some(pedido)) => pedido,
        Ok(None) => {
            Pedido::novo(
                cliente_id,
                0.0,
                chrono::Local::now().naive_local(),
                false,
            )?;
            match crate::features::clientes::cliente_repositorio::buscar_por_id(&conn, cliente_id) {
                Ok(_) => {}
                Err(SqlError::QueryReturnedNoRows) => {
                    return Err(PedidoError::ClienteNaoEncontrado { id: cliente_id }.into());
                }
                Err(error) => return Err(error.into()),
            }
            pedido_repositorio::criar(&conn, cliente_id, 0.0, chrono::Local::now().naive_local(), false)?;
            return adicionar(cliente_id, produto_id);
        },
        Err(error) => return Err(error.into()),
    };

    let produto = match produto_repositorio::buscar_por_id(&conn, produto_id) {
        Ok(produto) => produto,
        Err(SqlError::QueryReturnedNoRows) => {
            return Err(ProdutoError::NaoEncontrado { id: produto_id }.into());
        }
        Err(error) => return Err(error.into()),
    };

    pedido_produto_repositorio::cria_se_nao_existir_ou_atualiza_quantidade(
        &conn,
        pedido.id(),
        produto.id(),
    )?;
    Ok(())
}

pub fn ativo(cliente_id: u32) -> Result<PedidoView, AppError> {
    let conn = establish_connection()?;

    match pedido_repositorio::ativo_completo(&conn, cliente_id) {
        Ok(Some(pedido_view)) => Ok(pedido_view),
        Ok(None) => Ok(PedidoView::default()),
        Err(error) => Err(error.into()),
    }
}

pub fn remover_produto(pedido_id: u32, produto_id: u32) -> Result<(), AppError> {
    let conn = establish_connection()?;
    match pedido_produto_repositorio::remove_quantidade_por_id(&conn, pedido_id, produto_id) {
        Ok(()) => Ok(()),
        Err(SqlError::QueryReturnedNoRows) => {
            Err(PedidoError::ItemNaoEncontrado { pedido_id, produto_id }.into())
        }
        Err(error) => Err(error.into()),
    }
}
