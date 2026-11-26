use rocket_dyn_templates::{Template, context};
use crate::features::catalogo::produto_servico;

#[get("/comprar/<cliente_id>")]
pub fn index(cliente_id: u32) -> Template {
    let produtos = produto_servico::listar();
    Template::render("compras/index", context!{ produtos: &produtos, cliente_id: cliente_id })
}

