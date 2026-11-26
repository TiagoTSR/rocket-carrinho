use serde::Serialize;
use chrono::{NaiveDateTime};
use crate::features::carrinho::pedido_validation;
use crate::features::regra_de_negocio_error::RegraDeNegocioError;

#[derive(Serialize)]
pub struct Pedido {
    id: u32,
    valor_total: f64,
    cliente_id: u32,
    data: NaiveDateTime,
    pago: bool,
}

impl Pedido {
    pub const fn id(&self) -> u32 {
        self.id
    }

    pub fn novo(
        cliente_id: u32,
        valor_total: f64,
        data: NaiveDateTime,
        pago: bool,
    ) -> Result<Self, RegraDeNegocioError> {
        let cliente_id = pedido_validation::validar_cliente_id(cliente_id)?;
        let valor_total = pedido_validation::validar_valor_total(valor_total)?;
        Ok(Self { id: 0, cliente_id, valor_total, data, pago })
    }

    pub fn com_id(
        id: u32,
        cliente_id: u32,
        valor_total: f64,
        data: NaiveDateTime,
        pago: bool,
    ) -> Result<Self, RegraDeNegocioError> {
        let mut pedido = Self::novo(cliente_id, valor_total, data, pago)?;
        pedido.id = id;
        Ok(pedido)
    }
}
