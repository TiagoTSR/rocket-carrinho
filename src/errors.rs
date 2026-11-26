use std::fmt;

use rocket::http::Status;
use rocket::request::Request;
use rocket::response::{self, Responder, status};
use rocket_dyn_templates::{Template, context};

use crate::features::carrinho::pedido_error::PedidoError;
use crate::features::catalogo::produto_error::ProdutoError;
use crate::features::clientes::cliente_error::ClienteError;
use crate::infrastructure::database::DatabaseError;

#[derive(Debug)]
pub enum AppError {
    Cliente(ClienteError),
    Produto(ProdutoError),
    Pedido(PedidoError),
    Banco(DatabaseError),
    Sql(rusqlite::Error),
}

impl AppError {
    const fn status(&self) -> Status {
        match self {
            Self::Cliente(ClienteError::NaoEncontrado { .. })
            | Self::Produto(ProdutoError::NaoEncontrado { .. })
            | Self::Pedido(
                PedidoError::ClienteNaoEncontrado { .. }
                | PedidoError::ItemNaoEncontrado { .. },
            ) => Status::NotFound,
            Self::Cliente(_) | Self::Produto(_) | Self::Pedido(_) => Status::UnprocessableEntity,
            Self::Banco(_) | Self::Sql(_) => Status::InternalServerError,
        }
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cliente(error) => write!(f, "{error}"),
            Self::Produto(error) => write!(f, "{error}"),
            Self::Pedido(error) => write!(f, "{error}"),
            Self::Banco(_) | Self::Sql(_) => {
                write!(f, "Ocorreu um erro interno. Tente novamente mais tarde.")
            }
        }
    }
}

impl std::error::Error for AppError {}

impl From<ClienteError> for AppError {
    fn from(error: ClienteError) -> Self { Self::Cliente(error) }
}

impl From<ProdutoError> for AppError {
    fn from(error: ProdutoError) -> Self { Self::Produto(error) }
}

impl From<PedidoError> for AppError {
    fn from(error: PedidoError) -> Self { Self::Pedido(error) }
}

impl From<DatabaseError> for AppError {
    fn from(error: DatabaseError) -> Self { Self::Banco(error) }
}

impl From<rusqlite::Error> for AppError {
    fn from(error: rusqlite::Error) -> Self { Self::Sql(error) }
}

pub fn error_page(status_code: Status, message: impl Into<String>) -> status::Custom<Template> {
    status::Custom(
        status_code,
        Template::render(
            "errors/index",
            context! { codigo: status_code.code, mensagem: message.into() },
        ),
    )
}

#[rocket::async_trait]
impl<'r> Responder<'r, 'static> for AppError {
    fn respond_to(self, request: &'r Request<'_>) -> response::Result<'static> {
        let status = self.status();
        if status == Status::InternalServerError {
            match &self {
                Self::Banco(error) => eprintln!("Erro de configuração/conexão do banco: {error}"),
                Self::Sql(error) => eprintln!("Erro SQL: {error}"),
                _ => eprintln!("Erro interno da aplicação: {self:?}"),
            }
        }
        error_page(status, self.to_string()).respond_to(request)
    }
}

#[catch(404)]
pub fn not_found() -> status::Custom<Template> {
    error_page(Status::NotFound, "A página solicitada não foi encontrada.")
}

#[catch(422)]
pub fn unprocessable_entity() -> status::Custom<Template> {
    error_page(Status::UnprocessableEntity, "Os dados enviados são inválidos.")
}

#[catch(500)]
pub fn internal_server_error() -> status::Custom<Template> {
    error_page(Status::InternalServerError, "Ocorreu um erro interno. Tente novamente mais tarde.")
}
