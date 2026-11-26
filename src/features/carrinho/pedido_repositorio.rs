use rusqlite::{params, Connection, Result, types::Type};
use chrono::NaiveDateTime;
use crate::features::carrinho::{pedido_view::PedidoView, produto_view::ProdutoView};
use crate::features::clientes::models::cliente::Cliente;
use crate::features::carrinho::models::pedido::Pedido;
use std::collections::HashMap;

pub fn criar(conn: &Connection, cliente_id: u32, valor_total: f64, data: NaiveDateTime, pago: bool) -> Result<()> {
    conn.execute(
        "INSERT INTO pedidos (valor_total, cliente_id, data, pago) VALUES (?1, ?2, ?3, ?4)",
        params![valor_total, cliente_id, data, pago],
    )?;
    Ok(())
}


pub fn ativo(conn: &Connection, cliente_id: u32) -> Result<Option<Pedido>> {
  
    let mut stmt = conn.prepare(
        "SELECT id, cliente_id, valor_total, data, pago FROM pedidos WHERE cliente_id = ?1 AND pago = 0"
    )?;

 
    let mut pedido_iter = stmt.query_map(params![cliente_id], |row| {
        Pedido::com_id(row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)
            .map_err(|error| rusqlite::Error::FromSqlConversionFailure(2, Type::Real, Box::new(error)))
    })?;


    let pedido_ativo = pedido_iter.next().transpose()?;

    Ok(pedido_ativo)
}


pub fn ativo_completo(conn: &Connection, cliente_id: u32) -> Result<Option<PedidoView>> {
    let mut stmt = conn.prepare("
        SELECT 
            p.id AS pedido_id, p.valor_total AS pedido_valor_total, p.data AS pedido_data, p.pago AS pedido_pago,
            c.id AS cliente_id, c.nome AS cliente_nome, c.telefone AS cliente_telefone,
            pr.id AS produto_id, pr.nome AS produto_nome, pr.descricao AS produto_descricao, 
            pr.imagem AS produto_imagem, pr.preco AS produto_preco, pp.quantidade AS produto_quantidade
        FROM pedidos p
        INNER JOIN clientes c ON p.cliente_id = c.id
        INNER JOIN pedido_produtos pp ON p.id = pp.pedido_id
        INNER JOIN produtos pr ON pp.produto_id = pr.id
        WHERE p.cliente_id = ?1 AND p.pago = 0")?;

    let mut rows = stmt.query(params![cliente_id])?;

    let mut produtos_por_pedido: HashMap<u32, PedidoView> = HashMap::new();

    while let Some(row) = rows.next()? {
        let pedido_id: u32 = row.get("pedido_id")?;
        let produto_id: u32 = row.get("produto_id")?;
        let pedido_valor_total: f64 = row.get("pedido_valor_total")?;
        let pedido_data = row.get("pedido_data")?;
        let pedido_pago = row.get("pedido_pago")?;
        let cliente = Cliente::com_id(
            cliente_id,
            row.get("cliente_nome")?,
            row.get("cliente_telefone")?,
        )
        .map_err(|error| {
            rusqlite::Error::FromSqlConversionFailure(5, Type::Text, Box::new(error))
        })?;

        let pedido_view = produtos_por_pedido.entry(pedido_id).or_insert_with(|| PedidoView {
            id: pedido_id,
            valor_total: pedido_valor_total,
            cliente_id,
            data: pedido_data,
            pago: pedido_pago,
            cliente,
            produtos: Vec::new(),
        });

        let produto_nome = row.get("produto_nome")?;
        let produto_descricao = row.get("produto_descricao")?;
        let produto_imagem = row.get("produto_imagem")?;
        let produto_preco = row.get("produto_preco")?;
        let produto_quantidade = row.get("produto_quantidade")?;

        pedido_view.produtos.push(ProdutoView {
            id: produto_id,
            nome: produto_nome,
            descricao: produto_descricao,
            imagem: produto_imagem,
            preco: produto_preco,
            quantidade: produto_quantidade,
        });
    }

    Ok(produtos_por_pedido.into_values().next())
}
