use rocket::data::ByteUnit;
use rocket::tokio;
use rocket::tokio::io::AsyncWriteExt;
use rocket::{fs::NamedFile, post};
use shared::guards::RequestHeaders;

#[post("/process", data = "<data>")]
pub async fn encrypt_file(
    data: rocket::data::Data<'_>,
    headers: RequestHeaders,
) -> Result<NamedFile, std::io::Error> {
    let file_name = headers.file_id.unwrap_or(String::from("unknown"));

    let out_path = format!("worker_api/tmp/{}_input.bin", file_name);
    let mut out = tokio::fs::File::create(&out_path).await?;
    let mut stream = data.open(ByteUnit::from(2 * 1024 * 1024)); // 2MB

    tokio::io::copy(&mut stream, &mut out).await?;
    out.flush().await?;
    // TODO: encrypt file

    // return encryped file

    NamedFile::open(out_path).await
}
