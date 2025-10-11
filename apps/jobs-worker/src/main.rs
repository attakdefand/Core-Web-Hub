use anyhow::Result;
use tokio;
use tracing::{info, error};
use tracing_subscriber;

mod outbox;
mod scheduler;
mod redis_streams;
mod clickhouse_analytics;
mod error_handling;
mod graceful_degradation;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt::init();
    
    info!("jobs-worker starting up");
    
    // Initialize components
    let outbox_processor = outbox::OutboxProcessor::new();
    let scheduler = scheduler::TaskScheduler::new();
    let redis_stream_handler = redis_streams::RedisStreamHandler::new();
    let analytics_processor = clickhouse_analytics::AnalyticsProcessor::new();
    let error_handler = error_handling::ErrorHandler::new();
    let degradation_manager = graceful_degradation::DegradationManager::new();
    
    // Start outbox processing
    let outbox_handle = tokio::spawn(async move {
        outbox_processor.run().await
    });
    
    // Start scheduled tasks
    let scheduler_handle = tokio::spawn(async move {
        scheduler.run().await
    });
    
    // Start Redis Streams processing
    let redis_handle = tokio::spawn(async move {
        redis_stream_handler.run().await
    });
    
    // Start ClickHouse analytics processing
    let analytics_handle = tokio::spawn(async move {
        analytics_processor.run().await
    });
    
    // Start error handling
    let error_handle = tokio::spawn(async move {
        error_handler.run().await
    });
    
    // Start graceful degradation manager
    let degradation_handle = tokio::spawn(async move {
        degradation_manager.run().await
    });
    
    info!("jobs-worker components started");
    
    // Wait for all tasks to complete (they shouldn't in a real app)
    tokio::select! {
        _ = outbox_handle => info!("Outbox processor finished"),
        _ = scheduler_handle => info!("Scheduler finished"),
        _ = redis_handle => info!("Redis stream handler finished"),
        _ = analytics_handle => info!("Analytics processor finished"),
        _ = error_handle => info!("Error handler finished"),
        _ = degradation_handle => info!("Degradation manager finished"),
    }
    
    Ok(())
}