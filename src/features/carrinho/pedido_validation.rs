use crate::features::carrinho::pedido_error::PedidoError;

pub const fn validar_cliente_id(cliente_id: u32) -> Result<u32, PedidoError> {
    if cliente_id == 0 {
        return Err(PedidoError::ClienteIdInvalido);
    }
    Ok(cliente_id)
}

pub fn validar_valor_total(valor_total: f64) -> Result<f64, PedidoError> {
    if !valor_total.is_finite() {
        return Err(PedidoError::ValorInvalido);
    }
    if valor_total < 0.0 {
        return Err(PedidoError::ValorNegativo);
    }
    Ok(valor_total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejeita_cliente_id_zero() {
        assert_eq!(validar_cliente_id(0), Err(PedidoError::ClienteIdInvalido));
        assert_eq!(validar_cliente_id(1), Ok(1));
    }

    #[test]
    fn valida_valor_total_do_pedido() {
        assert_eq!(validar_valor_total(0.0), Ok(0.0));
        assert_eq!(validar_valor_total(-1.0), Err(PedidoError::ValorNegativo));
        assert_eq!(validar_valor_total(f64::NAN), Err(PedidoError::ValorInvalido));
    }
}
