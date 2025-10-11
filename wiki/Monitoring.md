# Monitoring

This document provides comprehensive information about monitoring and observability in Core Web, including metrics, tracing, logging, and alerting.

## 📊 Observability Overview

Core Web implements comprehensive observability using the "three pillars" of observability:

1. **Metrics** - Quantitative measurements of system behavior
2. **Tracing** - Detailed request flow and latency analysis
3. **Logging** - Structured event recording for debugging

## 📈 Metrics

Core Web exposes metrics through Prometheus-compatible endpoints and supports various metric types.

### Metric Types

#### Counters
Monotonically increasing values:

```rust
use metrics::counter;

// Increment a counter
counter!("http_requests_total", 1, "method" => "GET", "endpoint" => "/api/v1/users");
```

#### Gauges
Point-in-time values that can go up and down:

```rust
use metrics::gauge;

// Set a gauge value
gauge!("active_connections", connections.len() as f64);
```

#### Histograms
Distribution of values over time:

```rust
use metrics::histogram;

// Record a histogram value
histogram!("request_duration_seconds", duration.as_secs_f64());
```

### Built-in Metrics

Core Web automatically collects various metrics:

#### HTTP Metrics
- `http_requests_total` - Total HTTP requests by method and endpoint
- `http_request_duration_seconds` - HTTP request latency distribution
- `http_responses_total` - HTTP responses by status code
- `http_request_size_bytes` - HTTP request size distribution
- `http_response_size_bytes` - HTTP response size distribution

#### Database Metrics
- `database_queries_total` - Total database queries by operation
- `database_query_duration_seconds` - Database query latency
- `database_connections_active` - Active database connections
- `database_connections_idle` - Idle database connections

#### Cache Metrics
- `cache_hits_total` - Total cache hits
- `cache_misses_total` - Total cache misses
- `cache_evictions_total` - Total cache evictions
- `cache_entries` - Current cache entry count

#### System Metrics
- `process_cpu_seconds_total` - Total CPU time
- `process_resident_memory_bytes` - Resident memory size
- `process_open_fds` - Number of open file descriptors

### Custom Metrics

Add custom metrics to your application:

```rust
use metrics::{counter, gauge, histogram};

// Business metrics
counter!("users_created_total", 1);
gauge!("active_users", user_count as f64);
histogram!("order_processing_duration_seconds", processing_time);
```

### Prometheus Integration

#### Configuration

Configure Prometheus scraping:

```toml
# config.toml
[observability.metrics]
enabled = true
endpoint = "http://localhost:9090"
export_interval = "15s"
```

Environment variables:
```bash
OBSERVABILITY_METRICS_ENABLED=true
OBSERVABILITY_METRICS_ENDPOINT=http://localhost:9090
OBSERVABILITY_METRICS_EXPORT_INTERVAL=15s
```

#### Prometheus Configuration

Add Core Web to your Prometheus configuration:

```yaml
# prometheus.yml
scrape_configs:
  - job_name: 'core-web'
    static_configs:
      - targets: ['core-web:8081']
    metrics_path: '/metrics'
    scrape_interval: 15s
```

#### Grafana Dashboards

Create Grafana dashboards for Core Web metrics:

```json
{
  "dashboard": {
    "title": "Core Web Metrics",
    "panels": [
      {
        "title": "HTTP Request Rate",
        "type": "graph",
        "targets": [
          {
            "expr": "rate(http_requests_total[5m])",
            "legendFormat": "{{method}} {{endpoint}}"
          }
        ]
      },
      {
        "title": "Request Latency",
        "type": "heatmap",
        "targets": [
          {
            "expr": "histogram_quantile(0.95, rate(http_request_duration_seconds_bucket[5m]))",
            "legendFormat": "95th percentile"
          }
        ]
      }
    ]
  }
}
```

## 🔍 Distributed Tracing

Core Web implements distributed tracing using OpenTelemetry.

### Tracing Configuration

#### Basic Configuration

```toml
# config.toml
[observability.tracing]
enabled = true
endpoint = "http://localhost:4317"
sampling_rate = 0.1
service_name = "core-web"
```

Environment variables:
```bash
OBSERVABILITY_TRACING_ENABLED=true
OBSERVABILITY_TRACING_ENDPOINT=http://localhost:4317
OBSERVABILITY_TRACING_SAMPLING_RATE=0.1
OBSERVABILITY_TRACING_SERVICE_NAME=core-web
```

#### Advanced Configuration

```toml
[observability.tracing]
enabled = true
endpoint = "http://otel-collector:4317"
sampling_rate = 0.5
service_name = "core-web"
service_version = "1.2.3"

# Exporter settings
[observability.tracing.exporter]
timeout = "10s"
max_batch_size = 512
scheduled_delay = "5s"

# Resource attributes
[observability.tracing.resource]
environment = "production"
region = "us-west-2"
```

### Instrumenting Code

Add tracing to your code:

```rust
use tracing::{info, instrument};

#[instrument]
async fn process_user(id: UserId) -> Result<(), Error> {
    info!("Processing user: {}", id);
    
    // Add custom attributes
    tracing::Span::current().record("user_id", &id.to_string());
    
    // Your business logic here
    let result = do_something(id).await?;
    
    info!("User processed successfully");
    Ok(result)
}
```

### Trace Context Propagation

Core Web automatically propagates trace context:

```rust
use tracing::info;

// Trace context is automatically propagated through async calls
async fn handle_request(request: Request) -> Result<Response, Error> {
    info!("Handling request");
    
    // This call will be part of the same trace
    let result = process_data().await?;
    
    Ok(Response::new(result))
}
```

### Jaeger Integration

Configure Jaeger for trace visualization:

```yaml
# docker-compose.yml
version: "3.8"
services:
  jaeger:
    image: jaegertracing/all-in-one:latest
    ports:
      - "16686:16686"  # UI
      - "4317:4317"    # OTLP gRPC
      - "4318:4318"    # OTLP HTTP
```

Access Jaeger UI at `http://localhost:16686`

## 📝 Structured Logging

Core Web uses structured logging with multiple output formats.

### Log Configuration

#### Basic Configuration

```toml
# config.toml
[observability.logging]
level = "info"
format = "json"
file_path = "/var/log/core-web.log"
console = true
```

Environment variables:
```bash
RUST_LOG=info
RUST_LOG_FORMAT=json
LOG_FILE_PATH=/var/log/core-web.log
LOG_CONSOLE=true
```

#### Advanced Configuration

```toml
[observability.logging]
level = "debug"
format = "json"
file_path = "/var/log/core-web.log"
console = true

# File rotation
[observability.logging.rotation]
max_size = "100MB"
max_files = 10
compress = true

# Filtering
[observability.logging.filter]
exclude = ["hyper", "tokio"]
```

### Logging Usage

Use structured logging in your code:

```rust
use tracing::{info, warn, error};

// Basic logging
info!("User logged in");

// Structured logging with fields
info!(
    user_id = %user.id,
    email = %user.email,
    "User login successful"
);

// Warning with context
warn!(
    error = ?login_error,
    attempt_count = login_attempts,
    "Failed login attempt"
);

// Error with backtrace
error!(
    error = ?e,
    backtrace = %e.backtrace(),
    "Critical error occurred"
);
```

### Log Levels

Core Web supports standard log levels:

- **TRACE** - Very detailed diagnostic information
- **DEBUG** - Detailed information for debugging
- **INFO** - General information about application operation
- **WARN** - Warning conditions that may indicate problems
- **ERROR** - Error conditions that prevent normal operation

### Log Aggregation

#### ELK Stack Integration

Configure Filebeat for log shipping:

```yaml
# filebeat.yml
filebeat.inputs:
- type: log
  enabled: true
  paths:
    - /var/log/core-web/*.log
  json.keys_under_root: true
  json.add_error_key: true

output.elasticsearch:
  hosts: ["elasticsearch:9200"]
```

#### Fluentd Integration

Configure Fluentd for log collection:

```xml
<!-- fluent.conf -->
<source>
  @type tail
  path /var/log/core-web/*.log
  pos_file /var/log/core-web.log.pos
  tag core-web
  format json
  time_key timestamp
</source>

<match core-web>
  @type elasticsearch
  host elasticsearch
  port 9200
  logstash_format true
</match>
```

## ⚠️ Alerting

Core Web can be integrated with various alerting systems.

### Alert Rules

#### Prometheus Alerting Rules

```yaml
# alerts.yml
groups:
- name: core-web-alerts
  rules:
  - alert: HighErrorRate
    expr: rate(http_requests_total{status=~"5.."}[5m]) / rate(http_requests_total[5m]) > 0.05
    for: 5m
    labels:
      severity: warning
    annotations:
      summary: "High error rate (instance {{ $labels.instance }})"
      description: "HTTP error rate is above 5% for more than 5 minutes"

  - alert: HighLatency
    expr: histogram_quantile(0.95, rate(http_request_duration_seconds_bucket[5m])) > 1
    for: 5m
    labels:
      severity: warning
    annotations:
      summary: "High request latency (instance {{ $labels.instance }})"
      description: "95th percentile request latency is above 1 second"

  - alert: LowAvailability
    expr: up{job="core-web"} == 0
    for: 1m
    labels:
      severity: critical
    annotations:
      summary: "Core Web service down (instance {{ $labels.instance }})"
      description: "Core Web service has been down for more than 1 minute"
```

#### Health Check Alerts

Monitor health check endpoints:

```yaml
- alert: ServiceUnhealthy
  expr: probe_success{job="core-web-health"} == 0
  for: 2m
  labels:
    severity: critical
  annotations:
    summary: "Core Web health check failed"
    description: "Core Web health check endpoint is not responding"
```

### Alertmanager Configuration

Configure Alertmanager for alert routing:

```yaml
# alertmanager.yml
route:
  group_by: ['alertname']
  group_wait: 10s
  group_interval: 10s
  repeat_interval: 1h
  receiver: 'slack-notifications'

receivers:
- name: 'slack-notifications'
  slack_configs:
  - api_url: 'https://hooks.slack.com/services/YOUR/SLACK/WEBHOOK'
    channel: '#alerts'
    send_resolved: true
```

## 📊 Monitoring Tools

### Prometheus Setup

Deploy Prometheus for metrics collection:

```yaml
# docker-compose.yml
version: "3.8"
services:
  prometheus:
    image: prom/prometheus:latest
    ports:
      - "9090:9090"
    volumes:
      - ./prometheus.yml:/etc/prometheus/prometheus.yml
      - prometheus_data:/prometheus
    command:
      - '--config.file=/etc/prometheus/prometheus.yml'
      - '--storage.tsdb.path=/prometheus'
      - '--web.console.libraries=/etc/prometheus/console_libraries'
      - '--web.console.templates=/etc/prometheus/consoles'

volumes:
  prometheus_data:
```

### Grafana Setup

Deploy Grafana for dashboard visualization:

```yaml
# docker-compose.yml
version: "3.8"
services:
  grafana:
    image: grafana/grafana:latest
    ports:
      - "3000:3000"
    volumes:
      - grafana_data:/var/lib/grafana
    environment:
      - GF_SECURITY_ADMIN_PASSWORD=admin
      - GF_USERS_ALLOW_SIGN_UP=false

volumes:
  grafana_data:
```

### OpenTelemetry Collector

Deploy OpenTelemetry Collector for trace collection:

```yaml
# otel-collector-config.yaml
receivers:
  otlp:
    protocols:
      grpc:
      http:

processors:
  batch:

exporters:
  jaeger:
    endpoint: jaeger:14250
    tls:
      insecure: true

service:
  pipelines:
    traces:
      receivers: [otlp]
      processors: [batch]
      exporters: [jaeger]
```

## 🧪 Health Checks

Core Web provides comprehensive health checking endpoints.

### Built-in Health Endpoints

#### Basic Health Check
```
GET /healthz
```

Response:
```json
{
  "status": "ok"
}
```

#### Detailed Health Check
```
GET /health
```

Response:
```json
{
  "status": "healthy",
  "timestamp": "2023-01-01T00:00:00Z",
  "components": {
    "database": {
      "status": "healthy",
      "details": {
        "connection_pool": "active"
      }
    },
    "redis": {
      "status": "healthy",
      "details": {
        "connection": "active"
      }
    },
    "mongodb": {
      "status": "healthy",
      "details": {
        "connection": "active"
      }
    },
    "clickhouse": {
      "status": "healthy",
      "details": {
        "connection": "active"
      }
    }
  }
}
```

#### Readiness Check
```
GET /readyz
```

Response:
```json
{
  "status": "ready",
  "services": {
    "database": "ready",
    "cache": "ready",
    "external_apis": "ready"
  }
}
```

### Custom Health Checks

Add custom health checks:

```rust
use core_observability::health::{HealthCheck, HealthStatus};

struct CustomHealthCheck;

#[async_trait]
impl HealthCheck for CustomHealthCheck {
    fn name(&self) -> &'static str {
        "custom_service"
    }

    async fn check(&self) -> HealthStatus {
        match custom_service.ping().await {
            Ok(_) => HealthStatus::Healthy {
                details: serde_json::json!({"status": "connected"}),
            },
            Err(e) => HealthStatus::Unhealthy {
                error: e.to_string(),
                details: serde_json::json!({"status": "disconnected"}),
            },
        }
    }
}

// Register the health check
core_observability::health::register_check(CustomHealthCheck);
```

## 📈 Performance Monitoring

### Benchmarking

Run performance benchmarks:

```bash
# Run benchmarks
cargo bench

# Run specific benchmark
cargo bench http_request_handling
```

### Profiling

Enable profiling for performance analysis:

```bash
# Enable CPU profiling
cargo run --features "pprof"

# Generate flamegraph
cargo pprof --bench benchmark_name
```

### Load Testing

Perform load testing with tools like wrk or hey:

```bash
# Test with hey
hey -z 30s -c 50 http://localhost:8080/healthz

# Test with wrk
wrk -t12 -c400 -d30s http://localhost:8080/healthz
```

## 🛠️ Monitoring Best Practices

### Metric Naming

Follow consistent naming conventions:

```rust
// Good
counter!("http_requests_total");
histogram!("request_duration_seconds");
gauge!("active_connections");

// Avoid
counter!("reqs");
histogram!("latency");
gauge!("conns");
```

### Label Usage

Use labels judiciously to avoid high cardinality:

```rust
// Good - limited cardinality
counter!("http_requests_total", 1, "method" => "GET", "status" => "200");

// Avoid - high cardinality
counter!("http_requests_total", 1, "user_id" => &user_id); // User IDs are high cardinality
```

### Trace Context

Always propagate trace context:

```rust
// Good
#[instrument]
async fn process_request(request: Request) -> Result<Response, Error> {
    // Context is automatically propagated
    let data = fetch_data().await?;
    Ok(Response::new(data))
}

// Avoid - losing trace context
tokio::spawn(async move {
    // This creates a new trace context
    process_background_task().await;
});
```

### Log Structuring

Use structured logging for better searchability:

```rust
// Good
info!(
    user_id = %user.id,
    action = "login",
    ip_address = %request.ip(),
    "User login attempt"
);

// Avoid - unstructured logging
info!("User {} logged in from {}", user.id, request.ip());
```

## 📚 Next Steps

To learn more about monitoring and observability:

1. Review the [Configuration](Configuration.md) documentation for observability settings
2. Check the [Deployment](Deployment.md) guides for production monitoring setup
3. Explore the [Security](Security.md) monitoring considerations
4. Learn about [Performance Testing](#) techniques
5. Review the [Troubleshooting](Troubleshooting.md) guide for common monitoring issues