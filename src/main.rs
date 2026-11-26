#[macro_use]
extern crate rocket;

mod features;
mod infrastructure;
use rocket::{get, launch};
use rocket_dyn_templates::{context, Template};

#[get("/")]
fn index() -> Template {
    Template::render("home/index", context! { })
}

#[launch]
fn rocket() -> _ {
    rocket::build().mount("/", routes![
        index
    ])
    .attach(Template::fairing())
}