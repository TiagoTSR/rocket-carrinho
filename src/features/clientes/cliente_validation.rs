use crate::features::regra_de_negocio_error::RegraDeNegocioError;

pub struct ClienteValidation;

impl ClienteValidation {
    pub const MAX_NOME_LENGTH: usize = 100;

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

    pub fn validar_telefone(telefone: String) -> Result<String, RegraDeNegocioError> {
        if telefone.is_empty() || !telefone.chars().all(|caractere| caractere.is_ascii_digit()) {
            return Err(RegraDeNegocioError::TelefoneInvalido);
        }

        Ok(telefone)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejeita_nome_vazio_ou_com_espacos() {
        assert_eq!(ClienteValidation::validar_nome("".into()), Err(RegraDeNegocioError::NomeVazio));
        assert_eq!(ClienteValidation::validar_nome("   ".into()), Err(RegraDeNegocioError::NomeVazio));
    }

    #[test]
    fn aceita_nome_no_limite_contando_caracteres_unicode() {
        let nome = "ç".repeat(ClienteValidation::MAX_NOME_LENGTH);
        assert_eq!(ClienteValidation::validar_nome(nome.clone()), Ok(nome));
    }

    #[test]
    fn rejeita_nome_acima_do_limite() {
        let nome = "a".repeat(ClienteValidation::MAX_NOME_LENGTH + 1);
        assert_eq!(
            ClienteValidation::validar_nome(nome),
            Err(RegraDeNegocioError::NomeMuitoLongo {
                limite: ClienteValidation::MAX_NOME_LENGTH,
            })
        );
    }

    #[test]
    fn aceita_telefone_composto_por_digitos() {
        assert_eq!(ClienteValidation::validar_telefone("11987654321".into()), Ok("11987654321".into()));
    }

    #[test]
    fn rejeita_telefone_vazio_ou_com_caracteres_que_nao_sejam_digitos() {
        for telefone in ["", "11 98765-4321", "+5511987654321", "abc123"] {
            assert_eq!(
                ClienteValidation::validar_telefone(telefone.into()),
                Err(RegraDeNegocioError::TelefoneInvalido)
            );
        }
    }
}
