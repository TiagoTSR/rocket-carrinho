use serde::Serialize;
use crate::features::catalogo::produto_validation::ProdutoValidation;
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
    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn novo(
        nome: String,
        descricao: String,
        imagem: String,
        preco: f64,
    ) -> Result<Self, RegraDeNegocioError> {
        let nome = ProdutoValidation::validar_nome(nome)?;
        let preco = ProdutoValidation::validar_preco(preco)?;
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
