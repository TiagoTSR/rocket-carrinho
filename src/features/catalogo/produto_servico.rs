use crate::features::catalogo::models::produto::Produto;
use crate::features::catalogo::produto_repositorio;
use crate::infrastructure::database::establish_connection;
use crate::errors::AppError;

pub fn listar() -> Result<Vec<Produto>, AppError> {
    let conn = establish_connection()?;
    Ok(produto_repositorio::listar(&conn)?)
}
