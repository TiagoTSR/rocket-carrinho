use rusqlite::{params, Connection, Result, types::Type};
use crate::features::clientes::models::cliente::Cliente;


pub fn criar(conn: &Connection, nome_str: &str, telefone_str: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO clientes (nome, telefone) VALUES (?1, ?2)",
        params![nome_str, telefone_str],
    )?;
    Ok(())
}

pub fn listar(conn: &Connection) -> Result<Vec<Cliente>> {
    let mut stmt = conn.prepare("SELECT id, nome, telefone FROM clientes")?;
    let clientes_iter = stmt.query_map(params![], |row| {
        Cliente::com_id(row.get(0)?, row.get(1)?, row.get(2)?)
            .map_err(|error| rusqlite::Error::FromSqlConversionFailure(1, Type::Text, Box::new(error)))
    })?;

    clientes_iter.collect()
}

pub fn buscar_por_id(conn: &Connection, id: u32) -> Result<Cliente> {
    conn.query_row(
        "SELECT id, nome, telefone FROM clientes WHERE id = ?1",
        params![id],
        |row| {
            Cliente::com_id(row.get(0)?, row.get(1)?, row.get(2)?)
                .map_err(|error| rusqlite::Error::FromSqlConversionFailure(1, Type::Text, Box::new(error)))
        },
    )
}

pub fn atualizar(conn: &Connection, id_cliente: u32, novo_nome: &str, novo_telefone: &str) -> Result<()> {
    let linhas_alteradas = conn.execute(
        "UPDATE clientes SET nome = ?1, telefone = ?2 WHERE id = ?3",
        params![novo_nome, novo_telefone, id_cliente],
    )?;
    if linhas_alteradas == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    Ok(())
}

pub fn excluir(conn: &Connection, id_cliente: u32) -> Result<()> {
    let linhas_excluidas = conn.execute(
        "DELETE FROM clientes WHERE id = ?1",
        params![id_cliente],
    )?;
    if linhas_excluidas == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    Ok(())
}
