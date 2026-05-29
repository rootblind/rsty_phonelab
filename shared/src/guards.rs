use std::convert::Infallible;

use rocket::{
    Request,
    request::{self, FromRequest},
};

pub struct RequestHeaders {
    pub file_id: Option<String>,
}

#[rocket::async_trait]
impl<'r> FromRequest<'r> for RequestHeaders {
    type Error = Infallible;

    async fn from_request(request: &'r Request<'_>) -> request::Outcome<Self, Self::Error> {
        let file_id = request
            .headers()
            .get_one("X-File-Id")
            .map(|s| s.to_string());
        request::Outcome::Success(RequestHeaders { file_id })
    }
}
