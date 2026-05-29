use std::time::Duration;

use crate::routes::encrypt::encrypt_file;
use shared::protocol::cleanup_tmp_dir;
mod routes;

#[macro_use]
extern crate rocket;

#[launch]
async fn rocket() -> _ {
    rocket::tokio::spawn(async {
        let interval = Duration::from_mins(10);
        let max_age = Duration::from_hours(1);

        let mut timer = rocket::tokio::time::interval(interval);

        loop {
            timer.tick().await;
            cleanup_tmp_dir("backend/tmp", max_age).await;
            cleanup_tmp_dir("worker_api/tmp", max_age).await;
        }
    });
    rocket::build().mount("/encrypt", routes![encrypt_file])
}
