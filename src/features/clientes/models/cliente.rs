use serde::Serialize;
use crate::features::clientes::cliente_validation::ClienteValidation;
use crate::features::regra_de_negocio_error::RegraDeNegocioError;

#[derive(Serialize)]
pub struct Cliente {
    id: u32,
    nome: String,
    telefone: String,
}

impl Default for Cliente {
    fn default() -> Self {
        Cliente {
            id: 0, // Use valores padrão sensíveis para a estrutura
            nome: "Cliente não identificado".to_string(),
            telefone: String::new(),
            // Inclua outros campos conforme necessário, inicializando-os com valores padrão
        }
    }
}

impl Cliente {
    pub fn novo(nome: String, telefone: String) -> Result<Self, RegraDeNegocioError> {
        let nome = ClienteValidation::validar_nome(nome)?;
        let telefone = ClienteValidation::validar_telefone(telefone)?;
        Ok(Self { id: 0, nome, telefone })
    }

    pub fn com_id(id: u32, nome: String, telefone: String) -> Result<Self, RegraDeNegocioError> {
        let nome = ClienteValidation::validar_nome(nome)?;
        let telefone = ClienteValidation::validar_telefone(telefone)?;
        Ok(Self { id, nome, telefone })
    }
}
