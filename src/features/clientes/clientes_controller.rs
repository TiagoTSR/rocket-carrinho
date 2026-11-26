use rocket_dyn_templates::{Template, context};
use crate::features::clientes::cliente_servico;
use crate::errors::AppError;
use rocket::form::Form;
use rocket::response::Redirect;
use crate::features::clientes::cliente_dto::ClienteDto;

#[get("/clientes")]
pub fn index() -> Result<Template, AppError> {
    let clientes = cliente_servico::listar()?;
    Ok(Template::render("clientes/index", context!{ clientes: &clientes }))
}

#[get("/clientes/novo")]
pub fn novo() -> Template {
    Template::render("clientes/novo", context!{ erro: "" })
}

#[post("/clientes/criar", data = "<cliente_dto_form>")]
pub fn criar(cliente_dto_form: Form<ClienteDto>) -> Result<Redirect, AppError> {
    let cliente_dto = cliente_dto_form.into_inner();
    cliente_servico::criar(cliente_dto.nome, cliente_dto.telefone)?;
    Ok(Redirect::to("/clientes"))
}

#[get("/clientes/<id>/editar")]
pub fn editar(id: u32) -> Result<Template, AppError> {
    let cliente = cliente_servico::buscar_por_id(id)?;
    Ok(Template::render("clientes/editar", context! {
        cliente: &cliente,
        erro: ""
    }))
}

#[post("/clientes/<id>/alterar", data = "<cliente_dto_form>")]
pub fn alterar(id: u32, cliente_dto_form: Form<ClienteDto>) -> Result<Redirect, AppError> {
    let cliente_dto = cliente_dto_form.into_inner();
    cliente_servico::alterar(id, cliente_dto.nome, cliente_dto.telefone)?;
    Ok(Redirect::to("/clientes"))
}

#[get("/clientes/<id>/excluir")]
pub fn excluir(id: u32) -> Result<Redirect, AppError> {
    cliente_servico::excluir_por_id(id)?;
    Ok(Redirect::to("/clientes"))
}
