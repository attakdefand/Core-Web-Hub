# Feature Flags

Core Web uses feature flags to enable or disable functionality at compile time. This allows for flexible builds tailored to specific environments and requirements.

## 🚩 Available Feature Flags

### Protocol Support

| Feature Flag | Description | Default |
|--------------|-------------|---------|
| `http3` | Enable HTTP/3 support | Optional |
| `openapi` | Enable OpenAPI support | Optional |
| `graphql` | Enable GraphQL support | Optional |
| `grpc` | Enable gRPC support | Optional |

### Database Support

| Feature Flag | Description | Default |
|--------------|-------------|---------|
| `mysql` | Enable MySQL support | Enabled |
| `redis` | Enable Redis support | Enabled |
| `mongo` | Enable MongoDB support | Enabled |
| `clickhouse` | Enable ClickHouse support | Enabled |

### Observability

| Feature Flag | Description | Default |
|--------------|-------------|---------|
| `otel` | Enable OpenTelemetry support | Optional |
| `pprof` | Enable CPU profiling | Optional |

### WebAssembly

| Feature Flag | Description | Default |
|--------------|-------------|---------|
| `wasm-ui` | Enable WASM UI components | Optional |
| `wasm-plugins` | Enable WASM plugin system | Optional |

## 🛠️ Using Feature Flags

### Enabling Features

To enable specific features when building or running the application:

```bash
# Enable HTTP/3 and OpenTelemetry support
cd apps/core-web
cargo run --features "http3,otel"

# Enable all features
cargo run --all-features

# Enable specific features for building
cargo build --features "http3,otel,pprof"
```

### Default Features

By default, Core Web includes support for all four databases:

```toml
[features]
default = ["mysql", "redis", "mongo", "clickhouse", "openapi", "graphql", "grpc", "otel"]
```

### Conditional Compilation

In the code, features are used with conditional compilation attributes:

```rust
// Enable HTTP/3 support when the feature is enabled
#[cfg(feature = "http3")]
mod http3;

// Conditional code based on feature flags
#[cfg(feature = "pprof")]
{
    profiler::start_cpu_profiling(30)?;
}
```

## 📦 Feature Combinations

### Minimal Build

For a minimal build with only essential features:

```bash
cargo run --no-default-features --features "mysql"
```

### Database-Specific Builds

Build for specific database environments:

```bash
# MySQL only
cargo run --no-default-features --features "mysql,openapi"

# Redis and MongoDB
cargo run --no-default-features --features "redis,mongo,graphql"
```

### Production Build

Recommended production build with all features:

```bash
cargo build --release --features "http3,otel,pprof"
```

## ⚙️ Feature Dependencies

Some features have dependencies on others:

- `pprof` - Requires profiling infrastructure
- `http3` - Requires TLS certificates and HTTP/3 libraries
- `wasm-plugins` - Requires WASM runtime
- `otel` - Requires OpenTelemetry collector

## 🧪 Testing with Features

Run tests with specific feature combinations:

```bash
# Test with all features
cargo test --all-features

# Test with specific features
cargo test --features "http3,otel"

# Test without default features
cargo test --no-default-features --features "mysql"
```

## 📊 Feature Flag Matrix

The following matrix shows which features are enabled in different environments:

| Environment | MySQL | Redis | MongoDB | ClickHouse | HTTP/3 | OpenAPI | GraphQL | gRPC | OpenTelemetry | Profiling | WASM UI | WASM Plugins |
|-------------|-------|-------|---------|------------|--------|---------|---------|------|---------------|-----------|---------|--------------|
| Development | ✓ | ✓ | ✓ | ✓ | Optional | ✓ | ✓ | ✓ | Optional | Optional | Optional | Optional |
| Staging | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | Optional | Optional | Optional |
| Production | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | Optional | ✓ | ✓ |
| Minimal | ✓ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ |

## 🛠️ Custom Feature Flags

You can define custom feature flags in your `Cargo.toml`:

```toml
[features]
# Custom feature for your specific needs
enterprise = ["advanced-auth", "audit-logging"]
```

Then use them in your code:

```rust
#[cfg(feature = "enterprise")]
mod enterprise_features;
```

## 📈 Performance Impact

Different feature combinations can impact performance:

- **Minimal build**: Smallest binary size, fastest compile times
- **Full build**: Largest binary size, slowest compile times
- **HTTP/3**: Additional memory usage for QUIC connections
- **OpenTelemetry**: Slight performance overhead for tracing
- **Profiling**: Significant performance impact when active

## 🔧 Configuration with Features

Some features require additional configuration:

### HTTP/3 Configuration

When enabling HTTP/3, you need to provide TLS certificates:

```bash
# Generate development certificates
openssl req -x509 -newkey rsa:4096 -keyout key.pem -out cert.pem -days 365 -nodes
```

### OpenTelemetry Configuration

When enabling OpenTelemetry, configure the collector endpoint:

```bash
export OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4317
```

## 📚 Next Steps

To learn more about feature flags:

1. Review the [Cargo documentation](https://doc.rust-lang.org/cargo/reference/features.html) on features
2. Check the [Cargo.toml](https://github.com/your-org/core-web/blob/main/Cargo.toml) files for feature definitions
3. Explore the source code for conditional compilation examples
4. Learn about [Deployment](Deployment.md) with different feature sets