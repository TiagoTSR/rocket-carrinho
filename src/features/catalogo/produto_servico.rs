use crate::features::catalogo::models::produto::Produto;
use crate::features::catalogo::produto_repositorio;
use crate::infrastructure::database::establish_connection;

pub fn listar() -> Vec<Produto> {
    let conn = establish_connection();
    match produto_repositorio::listar(&conn) {
        Ok(produtos) => produtos,
        Err(err) => {
            eprintln!("Erro ao listar produtos: {}", err);
            Vec::new()
        }
    }
}
