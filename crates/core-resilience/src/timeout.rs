use std::time::Duration;
use tokio::time::timeout as tokio_timeout;

pub async fn with_timeout<T, F>(duration: Duration, future: F) -> Result<T, tokio::time::error::Elapsed>
where
    F: std::future::Future<Output = T>,
{
    tokio_timeout(duration, future).await
}