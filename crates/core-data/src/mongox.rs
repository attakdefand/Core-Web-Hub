use mongodb::{Client, options::ClientOptions};
pub async fn make_client(url:&str)->mongodb::error::Result<Client>{
    let opts = ClientOptions::parse(url).await?; Client::with_options(opts)
}
