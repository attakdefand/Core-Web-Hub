# Configuration

This document explains how to configure Core Web for different environments and use cases. Core Web supports multiple configuration methods to provide flexibility and security.

## 📋 Configuration Methods

Core Web supports several configuration methods, which are applied in the following priority order:

1. **Command Line Arguments** - Highest priority
2. **Environment Variables** - Second priority
3. **Configuration Files** - Third priority
4. **Default Values** - Lowest priority

## 📁 Configuration Files

Core Web uses TOML configuration files organized by environment:

### File Locations

Configuration files are located in the `configs/` directory:

- `configs/development.toml` - Development environment
- `configs/staging.toml` - Staging environment
- `configs/production.toml` - Production environment
- `configs/config.example.toml` - Example configuration

### File Structure

Configuration files follow this structure:

```toml
# Server configuration
[server]
bind = "0.0.0.0:8080"
protocols = ["http1", "http2"]

# Database configuration
[database]
mysql = { url = "mysql://user:pass@localhost:3306/appdb" }
redis = { url = "redis://localhost:6379" }
mongodb = { url = "mongodb://localhost:27017/appdb" }
clickhouse = { url = "http://localhost:8123" }

# Authentication configuration
[auth]
jwt_secret = "your-jwt-secret-here"
jwt_expiry = "24h"

# Observability configuration
[observability]
enabled = true
endpoint = "http://localhost:4317"

# Feature flags
[features]
http3 = true
otel = true
pprof = false
```

### Loading Configuration

Specify which configuration file to use:

```bash
# Use development configuration
cargo run -- --config configs/development.toml

# Use production configuration
cargo run -- --config configs/production.toml
```

## 🌍 Environment Variables

Environment variables provide a secure way to configure sensitive information:

### Database Configuration

```bash
# MySQL
DATABASE_URL=mysql://user:pass@localhost:3306/appdb

# Redis
REDIS_URL=redis://localhost:6379

# MongoDB
MONGO_URL=mongodb://localhost:27017/appdb

# ClickHouse
CLICKHOUSE_URL=http://localhost:8123
```

### Server Configuration

```bash
# Server bind address
SERVER_BIND=0.0.0.0:8080

# Server protocols
SERVER_PROTOCOLS=http1,http2,http3

# Server port (alternative to bind)
SERVER_PORT=8080
```

### Security Configuration

```bash
# JWT secret
JWT_SECRET=your-jwt-secret-here

# TLS certificates (for HTTP/3)
TLS_CERT_PATH=/path/to/cert.pem
TLS_KEY_PATH=/path/to/key.pem
```

### Observability Configuration

```bash
# OpenTelemetry endpoint
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4317

# Enable observability
OBSERVABILITY_ENABLED=true
```

### Feature Flags

```bash
# Enable HTTP/3
FEATURE_HTTP3=true

# Enable OpenTelemetry
FEATURE_OTEL=true

# Enable profiling
FEATURE_PPROF=true
```

## ⚙️ Configuration Options

### Server Configuration

#### Basic Settings

```toml
[server]
# Bind address and port
bind = "0.0.0.0:8080"

# Supported protocols
protocols = ["http1", "http2", "http3"]

# Maximum request body size
max_request_body_size = "10MB"

# Request timeout
request_timeout = "30s"

# Idle timeout
idle_timeout = "60s"
```

#### TLS Configuration

```toml
[server.tls]
# TLS certificate path
cert_path = "/path/to/cert.pem"

# TLS private key path
key_path = "/path/to/key.pem"

# Enable TLS
enabled = true
```

#### HTTP/2 Settings

```toml
[server.http2]
# Enable HTTP/2
enabled = true

# HTTP/2 keep-alive interval
keep_alive_interval = "10s"

# HTTP/2 keep-alive timeout
keep_alive_timeout = "20s"
```

#### HTTP/3 Settings

```toml
[server.http3]
# Enable HTTP/3
enabled = true

# HTTP/3 port
port = 4433

# TLS configuration for HTTP/3
cert_path = "/path/to/cert.pem"
key_path = "/path/to/key.pem"
```

### Database Configuration

#### MySQL

```toml
[database.mysql]
# Connection URL
url = "mysql://user:pass@localhost:3306/appdb"

# Connection pool settings
max_connections = 10
min_connections = 2
acquire_timeout = "30s"
idle_timeout = "10m"
max_lifetime = "30m"

# Query settings
log_queries = false
```

#### Redis

```toml
[database.redis]
# Connection URL
url = "redis://localhost:6379"

# Connection pool settings
max_connections = 20
connection_timeout = "30s"

# Cache settings
default_ttl = "1h"
```

#### MongoDB

```toml
[database.mongodb]
# Connection URL
url = "mongodb://localhost:27017/appdb"

# Connection pool settings
max_pool_size = 10
min_pool_size = 1
```

#### ClickHouse

```toml
[database.clickhouse]
# Connection URL
url = "http://localhost:8123"

# Connection settings
timeout = "30s"
```

### Authentication Configuration

#### JWT Settings

```toml
[auth.jwt]
# Secret key for signing tokens
secret = "your-jwt-secret-here"

# Token expiration time
expiry = "24h"

# Issuer
issuer = "core-web"

# Audience
audience = "core-web-users"
```

#### API Key Settings

```toml
[auth.api_key]
# Enable API key authentication
enabled = true

# API key header name
header_name = "X-API-Key"

# API key length
key_length = 32
```

#### OAuth2 Settings

```toml
[auth.oauth2]
# Enable OAuth2
enabled = true

# OAuth2 providers
[auth.oauth2.providers.google]
client_id = "google-client-id"
client_secret = "google-client-secret"
redirect_uri = "http://localhost:8080/auth/google/callback"

[auth.oauth2.providers.github]
client_id = "github-client-id"
client_secret = "github-client-secret"
redirect_uri = "http://localhost:8080/auth/github/callback"
```

### Observability Configuration

#### Tracing

```toml
[observability.tracing]
# Enable tracing
enabled = true

# Tracing endpoint
endpoint = "http://localhost:4317"

# Sampling rate (0.0 to 1.0)
sampling_rate = 0.1

# Service name
service_name = "core-web"
```

#### Metrics

```toml
[observability.metrics]
# Enable metrics
enabled = true

# Metrics endpoint
endpoint = "http://localhost:9090"

# Export interval
export_interval = "15s"
```

#### Logging

```toml
[observability.logging]
# Log level
level = "info"

# Log format (json, text)
format = "json"

# Log file path (optional)
file_path = "/var/log/core-web.log"

# Enable console logging
console = true
```

### Caching Configuration

#### In-Memory Cache

```toml
[cache.memory]
# Enable in-memory cache
enabled = true

# Maximum cache size
max_size = "100MB"

# Default TTL
default_ttl = "1h"

# Cleanup interval
cleanup_interval = "5m"
```

#### Redis Cache

```toml
[cache.redis]
# Enable Redis cache
enabled = true

# Redis URL
url = "redis://localhost:6379"

# Default TTL
default_ttl = "1h"

# Prefix for cache keys
key_prefix = "core-web:"
```

### Rate Limiting Configuration

```toml
[rate_limiting]
# Enable rate limiting
enabled = true

# Rate limiting algorithm (token_bucket, leaky_bucket)
algorithm = "token_bucket"

# Requests per second
requests_per_second = 100

# Burst size
burst_size = 50

# Rate limiting key (ip, user, api_key)
key_type = "ip"
```

### Feature Flags Configuration

```toml
[features]
# Enable HTTP/3
http3 = true

# Enable OpenTelemetry
otel = true

# Enable profiling
pprof = false

# Enable WASM UI
wasm_ui = true

# Enable WASM plugins
wasm_plugins = true
```

## 🔐 Secret Management

### Environment-Based Secrets

Store secrets in environment variables:

```bash
# Set secrets as environment variables
export JWT_SECRET="your-super-secret-jwt-key"
export DATABASE_URL="mysql://user:password@host:3306/database"
export REDIS_URL="redis://:password@host:6379"
```

### File-Based Secrets

Store secrets in separate files:

```bash
# Create secret files
echo "your-super-secret-jwt-key" > /run/secrets/jwt_secret
echo "mysql://user:password@host:3306/database" > /run/secrets/database_url
```

Reference in configuration:
```toml
[auth.jwt]
secret_file = "/run/secrets/jwt_secret"

[database.mysql]
url_file = "/run/secrets/database_url"
```

### HashiCorp Vault Integration

Configure Vault integration:

```toml
[secrets.vault]
# Enable Vault integration
enabled = true

# Vault address
address = "https://vault.example.com"

# Vault token
token = "vault-token"

# Secret paths
[secrets.vault.paths]
jwt_secret = "secret/core-web/jwt-secret"
database_url = "secret/core-web/database-url"
```

### AWS Secrets Manager Integration

Configure AWS Secrets Manager:

```toml
[secrets.aws]
# Enable AWS integration
enabled = true

# AWS region
region = "us-west-2"

# Secret names
[secrets.aws.secrets]
jwt_secret = "core-web/jwt-secret"
database_url = "core-web/database-url"
```

## 🔄 Configuration Reloading

### Hot Reloading

Core Web supports hot reloading of configuration files:

```bash
# Start with configuration watching
cargo run -- --config configs/development.toml --watch-config
```

### Signal-Based Reloading

Reload configuration using signals:

```bash
# Send SIGHUP to reload configuration
kill -HUP $(pgrep core-web)
```

### API-Based Reloading

Reload configuration via API:

```bash
# Reload configuration via HTTP request
curl -X POST http://localhost:8080/admin/reload-config \
  -H "Authorization: Bearer $ADMIN_TOKEN"
```

## 🧪 Configuration Validation

### Validation at Startup

Core Web validates configuration at startup:

```bash
# Start with configuration validation
cargo run -- --config configs/production.toml --validate-config
```

### Programmatic Validation

Validate configuration programmatically:

```rust
use core_config::Config;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::load("configs/production.toml")?;
    config.validate()?;
    println!("Configuration is valid!");
    Ok(())
}
```

## 📊 Configuration Examples

### Development Configuration

```toml
# configs/development.toml
[server]
bind = "127.0.0.1:8080"
protocols = ["http1", "http2"]

[database]
mysql = { url = "mysql://user:pass@localhost:3306/appdb" }
redis = { url = "redis://localhost:6379" }
mongodb = { url = "mongodb://localhost:27017/appdb" }
clickhouse = { url = "http://localhost:8123" }

[auth]
jwt_secret = "development-jwt-secret"
jwt_expiry = "1h"

[observability]
enabled = true
endpoint = "http://localhost:4317"

[features]
http3 = false
otel = false
pprof = true
```

### Production Configuration

```toml
# configs/production.toml
[server]
bind = "0.0.0.0:8080"
protocols = ["http1", "http2", "http3"]

[server.tls]
enabled = true
cert_path = "/etc/ssl/certs/core-web.pem"
key_path = "/etc/ssl/private/core-web.key"

[database]
mysql = { url = "mysql://user:pass@mysql.internal:3306/appdb" }
redis = { url = "redis://redis.internal:6379" }
mongodb = { url = "mongodb://mongo.internal:27017/appdb" }
clickhouse = { url = "http://clickhouse.internal:8123" }

[auth]
jwt_secret = "/run/secrets/jwt_secret"
jwt_expiry = "24h"

[observability]
enabled = true
endpoint = "http://otel-collector.internal:4317"

[features]
http3 = true
otel = true
pprof = false

[cache.redis]
enabled = true
url = "redis://redis.internal:6379"
default_ttl = "30m"

[rate_limiting]
enabled = true
requests_per_second = 1000
burst_size = 2000
```

### Staging Configuration

```toml
# configs/staging.toml
[server]
bind = "0.0.0.0:8080"
protocols = ["http1", "http2"]

[database]
mysql = { url = "mysql://user:pass@mysql.staging:3306/appdb" }
redis = { url = "redis://redis.staging:6379" }
mongodb = { url = "mongodb://mongo.staging:27017/appdb" }
clickhouse = { url = "http://clickhouse.staging:8123" }

[auth]
jwt_secret = "/run/secrets/jwt_secret"
jwt_expiry = "12h"

[observability]
enabled = true
endpoint = "http://otel-collector.staging:4317"

[features]
http3 = false
otel = true
pprof = true
```

## 🛠️ Configuration Management Tools

### Configuration Generator

Generate configuration files:

```bash
# Generate a new configuration file
cargo run --bin config-gen -- --output configs/custom.toml
```

### Configuration Validator

Validate configuration files:

```bash
# Validate a configuration file
cargo run --bin config-validator -- configs/production.toml
```

### Configuration Migrator

Migrate configuration between versions:

```bash
# Migrate configuration to new version
cargo run --bin config-migrator -- \
  --from configs/old.toml \
  --to configs/new.toml
```

## 📚 Next Steps

To learn more about configuration:

1. Review the [Deployment](Deployment.md) documentation
2. Check the [Security](Security.md) guidelines
3. Explore the [Observability](Monitoring.md) setup
4. Learn about [Feature Flags](Feature-Flags.md)
5. Review the [Environment Variables](#) documentation