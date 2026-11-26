use serde::Serialize;
use crate::features::catalogo::produto_validation;
use crate::features::regra_de_negocio_error::RegraDeNegocioError;

#[derive(Serialize)]
pub struct Produto {
    id: u32,
    nome: String,
    descricao: String,
    imagem: String,
    preco: f64,
}

impl Produto {
    pub const fn id(&self) -> u32 {
        self.id
    }

    pub fn novo(
        nome: String,
        descricao: String,
        imagem: String,
        preco: f64,
    ) -> Result<Self, RegraDeNegocioError> {
        let nome = produto_validation::validar_nome(nome)?;
        let preco = produto_validation::validar_preco(preco)?;
        Ok(Self { id: 0, nome, descricao, imagem, preco })
    }

    pub fn com_id(
        id: u32,
        nome: String,
        descricao: String,
        imagem: String,
        preco: f64,
    ) -> Result<Self, RegraDeNegocioError> {
        let mut produto = Self::novo(nome, descricao, imagem, preco)?;
        produto.id = id;
        Ok(produto)
    }
}
