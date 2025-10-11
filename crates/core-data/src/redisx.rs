use redis::{Client};

pub async fn make_conn(url:&str)->redis::RedisResult<impl redis::aio::ConnectionLike>{
    let client = Client::open(url)?;
    client.get_multiplexed_tokio_connection().await
}
