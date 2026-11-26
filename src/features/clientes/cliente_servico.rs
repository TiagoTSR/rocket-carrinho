use crate::features::clientes::cliente_repositorio;
use crate::features::clientes::models::cliente::Cliente;
use crate::infrastructure::database::establish_connection;
use crate::errors::AppError;
use crate::features::clientes::cliente_error::ClienteError;
use rusqlite::Error as SqlError;

pub fn listar() -> Result<Vec<Cliente>, AppError> {
    let conn = establish_connection()?;
    Ok(cliente_repositorio::listar(&conn)?)
}

pub fn criar(nome: String, telefone: String) -> Result<(), AppError> {
    let cliente = Cliente::novo(nome, telefone)?;
    let conn = establish_connection()?;
    cliente_repositorio::criar(&conn, cliente.nome(), cliente.telefone())?;
    Ok(())
}

pub fn alterar(id: u32, nome: String, telefone: String) -> Result<(), AppError> {
    let cliente = Cliente::novo(nome, telefone)?;
    let conn = establish_connection()?;
    match cliente_repositorio::atualizar(&conn, id, cliente.nome(), cliente.telefone()) {
        Ok(()) => Ok(()),
        Err(SqlError::QueryReturnedNoRows) => Err(ClienteError::NaoEncontrado { id }.into()),
        Err(error) => Err(error.into()),
    }
}

pub fn excluir_por_id(id: u32) -> Result<(), AppError> {
    let conn = establish_connection()?;
    match cliente_repositorio::excluir(&conn, id) {
        Ok(()) => Ok(()),
        Err(SqlError::QueryReturnedNoRows) => Err(ClienteError::NaoEncontrado { id }.into()),
        Err(error) => Err(error.into()),
    }
}

pub fn buscar_por_id(id: u32) -> Result<Cliente, AppError> {
    let conn = establish_connection()?;
    match cliente_repositorio::buscar_por_id(&conn, id) {
        Ok(cliente) => Ok(cliente),
        Err(SqlError::QueryReturnedNoRows) => Err(ClienteError::NaoEncontrado { id }.into()),
        Err(error) => Err(error.into()),
    }
}
