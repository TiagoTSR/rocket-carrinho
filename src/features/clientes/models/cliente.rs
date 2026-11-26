use serde::Serialize;
use crate::features::clientes::cliente_validation;
use crate::features::regra_de_negocio_error::RegraDeNegocioError;

#[derive(Serialize)]
pub struct Cliente {
    id: u32,
    nome: String,
    telefone: String,
}

impl Default for Cliente {
    fn default() -> Self {
        Self {
            id: 0, // Use valores padrão sensíveis para a estrutura
            nome: "Cliente não identificado".to_string(),
            telefone: String::new(),
            // Inclua outros campos conforme necessário, inicializando-os com valores padrão
        }
    }
}

impl Cliente {
    pub const fn nome(&self) -> &str {
        self.nome.as_str()
    }

    pub const fn telefone(&self) -> &str {
        self.telefone.as_str()
    }

    pub fn novo(nome: String, telefone: String) -> Result<Self, RegraDeNegocioError> {
        let nome = cliente_validation::validar_nome(nome)?;
        let telefone = cliente_validation::validar_telefone(telefone)?;
        Ok(Self { id: 0, nome, telefone })
    }

    pub fn com_id(id: u32, nome: String, telefone: String) -> Result<Self, RegraDeNegocioError> {
        let nome = cliente_validation::validar_nome(nome)?;
        let telefone = cliente_validation::validar_telefone(telefone)?;
        Ok(Self { id, nome, telefone })
    }
}
