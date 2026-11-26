use crate::features::catalogo::produto_error::ProdutoError;

pub const MAX_NOME_LENGTH: usize = 255;

pub fn validar_nome(nome: String) -> Result<String, ProdutoError> {
    if nome.trim().is_empty() {
        return Err(ProdutoError::NomeVazio);
    }

    let tamanho = nome.chars().count();
    if tamanho > MAX_NOME_LENGTH {
        return Err(ProdutoError::NomeMuitoLongo {
            limite: MAX_NOME_LENGTH,
        });
    }

    Ok(nome)
}

pub fn validar_preco(preco: f64) -> Result<f64, ProdutoError> {
    if !preco.is_finite() {
        return Err(ProdutoError::PrecoInvalido);
    }
    if preco < 0.0 {
        return Err(ProdutoError::PrecoNegativo);
    }
    Ok(preco)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valida_nome_do_produto() {
        assert_eq!(validar_nome("   ".into()), Err(ProdutoError::NomeVazio));
        assert_eq!(validar_nome("Café".into()), Ok("Café".into()));
    }

    #[test]
    fn aceita_preco_zero_e_rejeita_precos_invalidos() {
        assert_eq!(validar_preco(0.0), Ok(0.0));
        assert_eq!(validar_preco(-0.01), Err(ProdutoError::PrecoNegativo));
        assert_eq!(validar_preco(f64::NAN), Err(ProdutoError::PrecoInvalido));
        assert_eq!(validar_preco(f64::INFINITY), Err(ProdutoError::PrecoInvalido));
    }
}
