use reqwest::Client;
use rocket::data::ByteUnit;
use rocket::futures::StreamExt;
use rocket::tokio;
use rocket::tokio::io::AsyncWriteExt;
use rocket::{fs::NamedFile, post};
use tokio_util::io::ReaderStream;

#[post("/process", data = "<data>")]
pub async fn encrypt_file(data: rocket::data::Data<'_>) -> Result<NamedFile, std::io::Error> {
    let id = uuid::Uuid::new_v4().to_string();
    let input_path = format!("backend/tmp/{}_input.bin", id);
    let output_path = format!("backend/tmp/{}_output.bin", id);

    // save client file
    let mut input = tokio::fs::File::create(&input_path).await?;
    let mut incoming_data = data.open(ByteUnit::from(8 * 1024 * 1024));

    tokio::io::copy(&mut incoming_data, &mut input).await?;
    input.flush().await?;

    // stream saved file to workers
    let worker_file = tokio::fs::File::open(input_path).await?;
    let stream = ReaderStream::new(worker_file);

    // send file to be processed by workers
    let client = Client::new();

    let response = client
        .post("http://localhost:8001/encrypt/process")
        .body(reqwest::Body::wrap_stream(stream))
        .header("X-File-Id", id)
        .send()
        .await
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::Other, err))?;

    // save worker response

    let mut output = tokio::fs::File::create(&output_path).await?;

    let mut response_stream = response.bytes_stream();

    while let Some(chunk) = response_stream.next().await {
        let chunk = chunk.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

        output.write_all(&chunk).await?;
    }

    output.flush().await?;

    // return the resulting file to the client
    NamedFile::open(output_path).await
}
