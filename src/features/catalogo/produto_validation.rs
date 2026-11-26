use crate::features::regra_de_negocio_error::RegraDeNegocioError;

pub struct ProdutoValidation;

impl ProdutoValidation {
    pub const MAX_NOME_LENGTH: usize = 255;

    pub fn validar_nome(nome: String) -> Result<String, RegraDeNegocioError> {
        if nome.trim().is_empty() {
            return Err(RegraDeNegocioError::NomeVazio);
        }

        let tamanho = nome.chars().count();
        if tamanho > Self::MAX_NOME_LENGTH {
            return Err(RegraDeNegocioError::NomeMuitoLongo {
                limite: Self::MAX_NOME_LENGTH,
            });
        }

        Ok(nome)
    }

    pub fn validar_preco(preco: f64) -> Result<f64, RegraDeNegocioError> {
        if !preco.is_finite() {
            return Err(RegraDeNegocioError::ValorInvalido);
        }
        if preco < 0.0 {
            return Err(RegraDeNegocioError::ValorNegativo);
        }
        Ok(preco)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valida_nome_do_produto() {
        assert_eq!(ProdutoValidation::validar_nome("   ".into()), Err(RegraDeNegocioError::NomeVazio));
        assert_eq!(ProdutoValidation::validar_nome("Café".into()), Ok("Café".into()));
    }

    #[test]
    fn aceita_preco_zero_e_rejeita_precos_invalidos() {
        assert_eq!(ProdutoValidation::validar_preco(0.0), Ok(0.0));
        assert_eq!(ProdutoValidation::validar_preco(-0.01), Err(RegraDeNegocioError::ValorNegativo));
        assert_eq!(ProdutoValidation::validar_preco(f64::NAN), Err(RegraDeNegocioError::ValorInvalido));
        assert_eq!(ProdutoValidation::validar_preco(f64::INFINITY), Err(RegraDeNegocioError::ValorInvalido));
    }
}
