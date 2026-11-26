use rocket_dyn_templates::{Template, context};
use crate::features::catalogo::produto_servico;
use crate::errors::AppError;

#[get("/comprar/<cliente_id>")]
pub fn index(cliente_id: u32) -> Result<Template, AppError> {
    let produtos = produto_servico::listar()?;
    Ok(Template::render("compras/index", context!{ produtos: &produtos, cliente_id: cliente_id }))
}

