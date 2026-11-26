use crate::features::regra_de_negocio_error::RegraDeNegocioError;

pub struct PedidoValidation;

impl PedidoValidation {
    pub fn validar_cliente_id(cliente_id: u32) -> Result<u32, RegraDeNegocioError> {
        if cliente_id == 0 {
            return Err(RegraDeNegocioError::ClienteIdInvalido);
        }
        Ok(cliente_id)
    }

    pub fn validar_valor_total(valor_total: f64) -> Result<f64, RegraDeNegocioError> {
        if !valor_total.is_finite() {
            return Err(RegraDeNegocioError::ValorInvalido);
        }
        if valor_total < 0.0 {
            return Err(RegraDeNegocioError::ValorNegativo);
        }
        Ok(valor_total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejeita_cliente_id_zero() {
        assert_eq!(PedidoValidation::validar_cliente_id(0), Err(RegraDeNegocioError::ClienteIdInvalido));
        assert_eq!(PedidoValidation::validar_cliente_id(1), Ok(1));
    }

    #[test]
    fn valida_valor_total_do_pedido() {
        assert_eq!(PedidoValidation::validar_valor_total(0.0), Ok(0.0));
        assert_eq!(PedidoValidation::validar_valor_total(-1.0), Err(RegraDeNegocioError::ValorNegativo));
        assert_eq!(PedidoValidation::validar_valor_total(f64::NAN), Err(RegraDeNegocioError::ValorInvalido));
    }
}
