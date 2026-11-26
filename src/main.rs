#[macro_use]
extern crate rocket;

mod features;
mod infrastructure;
mod errors;

mod controllers {
    pub use crate::features::clientes::clientes_controller;
    pub use crate::features::home::home_controller;

    pub mod compras_controller {
        pub use crate::features::carrinho::carrinho_controller::{
            adicionar, carrinho, excluir_item,
        };
        pub use crate::features::catalogo::catalogo_controller::index;
    }
}

use controllers::{clientes_controller, compras_controller, home_controller};
use rocket::fs::{FileServer, relative};
use rocket::launch;
use rocket_dyn_templates::Template;

#[launch]
fn rocket() -> _ {
    rocket::build().mount("/", routes![
        home_controller::index,
        compras_controller::index,
        compras_controller::adicionar,
        compras_controller::carrinho,
        compras_controller::excluir_item,
        clientes_controller::index,
        clientes_controller::novo,
        clientes_controller::criar,
        clientes_controller::editar,
        clientes_controller::alterar,
        clientes_controller::excluir,
    ])
    .mount("/static", FileServer::from(relative!("static")))
    .register("/", catchers![
        errors::not_found,
        errors::unprocessable_entity,
        errors::internal_server_error,
    ])
    .attach(Template::fairing())
}
