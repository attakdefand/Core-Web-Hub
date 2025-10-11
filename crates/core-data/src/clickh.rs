use clickhouse::{Client};
pub fn make_client(url:&str)->Client{ Client::default().with_url(url) }
