use crate::routes::encrypt::encrypt_file;

mod routes;

#[macro_use]
extern crate rocket;

#[launch]
fn rocket() -> _ {
    rocket::build().mount("/encrypt", routes![encrypt_file])
}
