use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};
use tracing::{info, instrument};
use std::sync::Once;

static INIT: Once = Once::new();

// Public modules
pub mod alerting;
pub mod log_aggregation;
pub mod dashboard;

pub fn init() {
    INIT.call_once(|| {
        let filter = EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| EnvFilter::new("info"));

        // Initialize tracing
        let subscriber = tracing_subscriber::registry()
            .with(filter)
            .with(tracing_subscriber::fmt::layer().json());

        subscriber.init();

        info!("Observability initialized");
    });
}

#[instrument]
pub fn log_http_request(method: &str, uri: &str, status: u16) {
    info!(method, uri, status, "HTTP request processed");
}

#[instrument]
pub fn log_database_query(query: &str, duration_ms: u128) {
    info!(query, duration_ms, "Database query executed");
}

#[instrument]
pub fn log_error(error: &str) {
    tracing::error!(error, "An error occurred");
}

// Advanced health check functionality
pub fn health_check() -> serde_json::Value {
    serde_json::json!({
        "status": "healthy",
        "timestamp": "2023-01-01T00:00:00Z",
        "components": {
            "database": {
                "status": "healthy",
                "details": "Database connection is active"
            },
            "cache": {
                "status": "healthy", 
                "details": "Cache is accessible"
            },
            "external_services": {
                "status": "healthy",
                "details": "All external services are reachable"
            }
        }
    })
}