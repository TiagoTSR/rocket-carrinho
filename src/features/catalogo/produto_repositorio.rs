use rusqlite::{params, Connection, Result, types::Type};

use crate::features::catalogo::models::produto::Produto;

pub fn listar(conn: &Connection) -> Result<Vec<Produto>> {
    let mut stmt = conn.prepare("SELECT id,  nome, descricao, imagem, preco FROM produtos")?;
    let produtos_iter = stmt.query_map(params![], |row| {
        Produto::com_id(
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?,
            row.get(4)?,
        )
        .map_err(|error| rusqlite::Error::FromSqlConversionFailure(1, Type::Text, Box::new(error)))
    })?;

    produtos_iter.collect()
}

pub fn buscar_por_id(conn: &Connection, id: u32) -> Result<Produto> {
    conn.query_row(
        "SELECT id, nome, descricao, imagem, preco FROM produtos WHERE id = ?1",
        params![id],
        |row| {
            Produto::com_id(
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            )
            .map_err(|error| rusqlite::Error::FromSqlConversionFailure(1, Type::Text, Box::new(error)))
        },
    )
}
