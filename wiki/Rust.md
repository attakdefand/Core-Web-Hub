# Rust in Core Web

Core Web is built entirely with Rust, leveraging its performance, safety, and concurrency features to create a robust and efficient web platform.

## 🦀 Why Rust?

Rust was chosen for Core Web because of its unique combination of features:

### Memory Safety
- **Zero-cost abstractions**: High-level features without runtime overhead
- **No garbage collector**: Predictable performance and memory usage
- **Ownership system**: Prevents null pointer dereferences and buffer overflows
- **Thread safety**: Data race prevention at compile time

### Performance
- **Near C/C++ performance**: Compiled to efficient machine code
- **Zero-cost concurrency**: Async/await support with minimal overhead
- **Optimizing compiler**: LLVM-based optimizations
- **Minimal runtime**: Small footprint and fast startup

### Ecosystem
- **Cargo**: Excellent package management and build system
- **Crates.io**: Large ecosystem of high-quality libraries
- **Cross-compilation**: Easy deployment to multiple platforms
- **Tooling**: Excellent development tools (rustfmt, clippy, RLS)

## 🏗️ Project Structure

Core Web follows a Cargo workspace structure:

```
core-web/
├── Cargo.toml              # Workspace configuration
├── crates/
│   ├── core-api/          # API layer implementations
│   ├── core-auth/         # Authentication and authorization
│   ├── core-cache/        # Caching implementations
│   ├── core-cli/          # Command-line interface
│   ├── core-config/       # Configuration management
│   ├── core-db/           # Database abstractions
│   ├── core-jobs/         # Background job processing
│   ├── core-logging/      # Structured logging
│   ├── core-metrics/      # Metrics collection
│   ├── core-plugins/      # Plugin system
│   ├── core-security/     # Security utilities
│   ├── core-tracing/      # Distributed tracing
│   └── core-web-server/   # Main web server
├── apps/
│   ├── core-web/          # Main application binary
│   ├── jobs-worker/       # Background worker binary
│   ├── websocket-gw/      # WebSocket gateway binary
│   └── cli/               # CLI tool binary
└── examples/              # Example applications
```

## 🛠️ Key Rust Features Used

### Async/Await
Core Web extensively uses async/await for non-blocking I/O:

```rust
async fn handle_request(
    State(state): State<AppState>,
    Json(payload): Json<RequestPayload>
) -> Result<Json<ResponsePayload>, AppError> {
    // Non-blocking database query
    let result = state.db.find_user(&payload.user_id).await?;
    
    // Non-blocking cache operation
    let cached = state.cache.get(&payload.cache_key).await?;
    
    Ok(Json(ResponsePayload {
        user: result,
        cached_data: cached,
    }))
}
```

### Error Handling
Using `thiserror` and `anyhow` for comprehensive error handling:

```rust
#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    
    #[error("Cache error: {0}")]
    Cache(#[from] redis::RedisError),
    
    #[error("Validation error: {0}")]
    Validation(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match self {
            AppError::Validation(_) => StatusCode::BAD_REQUEST,
            AppError::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::Cache(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        
        (status, format!("{}", self)).into_response()
    }
}
```

### Memory Management
Leveraging Rust's ownership system for efficient memory usage:

```rust
// Efficient string handling with Cow
use std::borrow::Cow;

fn process_text(input: &str) -> Cow<str> {
    if input.contains("unsafe") {
        // Only allocate when needed
        Cow::Owned(input.replace("unsafe", "safe"))
    } else {
        // No allocation for safe strings
        Cow::Borrowed(input)
    }
}
```

## 📦 Important Crates

### Web Framework
- **Axum**: Main web framework for HTTP handling
- **Tokio**: Async runtime
- **Tower**: Service abstraction layer

### Database
- **SQLx**: Type-safe SQL database access
- **MongoDB**: Official MongoDB driver
- **Redis**: Redis client library
- **ClickHouse**: ClickHouse database driver

### Serialization
- **Serde**: Serialization framework
- **serde_json**: JSON support
- **prost**: Protocol Buffers support

### Security
- **jsonwebtoken**: JWT implementation
- **ring**: Cryptographic primitives
- **rustls**: TLS implementation
- **casbin**: Authorization library

### Observability
- **tracing**: Structured logging and tracing
- **opentelemetry**: OpenTelemetry integration
- **metrics**: Metrics collection

### Utilities
- **clap**: Command-line argument parsing
- **config**: Configuration management
- **chrono**: Date and time handling
- **uuid**: UUID generation

## ⚡ Performance Optimizations

### Zero-Copy Deserialization
```rust
// Using Cow for zero-copy when possible
#[derive(Deserialize)]
struct UserDto {
    #[serde(borrow)]
    name: Cow<'a, str>,
    #[serde(borrow)]
    email: Cow<'a, str>,
}
```

### Efficient Collections
```rust
// Using SmallVec for small collections to avoid allocation
use smallvec::SmallVec;

let mut items: SmallVec<[String; 8]> = SmallVec::new();
items.push("item1".to_string());
```

### Custom Allocators
```rust
// Using jemallocator for better performance
use jemallocator::Jemalloc;

#[global_allocator]
static GLOBAL: Jemalloc = Jemalloc;
```

## 🔒 Safety Features

### Compile-Time Guarantees
- **No null pointer dereferences**
- **No buffer overflows**
- **No data races**
- **No use-after-free errors**

### Static Analysis
- **Clippy**: Linting for common mistakes
- **Rustfmt**: Code formatting consistency
- **Audit**: Security vulnerability scanning

### Testing
- **Unit tests**: Per-module testing
- **Integration tests**: Cross-module testing
- **Property-based testing**: Using proptest
- **Fuzz testing**: Using cargo-fuzz

## 🛠️ Development Workflow

### Building
```bash
# Development build
cargo build

# Release build
cargo build --release

# Build with specific features
cargo build --features "mysql,redis"
```

### Testing
```bash
# Run all tests
cargo test

# Run specific test
cargo test test_user_authentication

# Run with coverage
cargo tarpaulin --out Html
```

### Code Quality
```bash
# Format code
cargo fmt

# Run lints
cargo clippy

# Check for security issues
cargo audit
```

## 📚 Learning Resources

### Official Documentation
- [The Rust Programming Language Book](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Async Book](https://rust-lang.github.io/async-book/)

### Core Web Specific
- [API Documentation](API-Reference.md)
- [Development Setup Guide](Development-Setup.md)
- [Code Style Guide](Code-Style.md)

### Community Resources
- [Rust Users Forum](https://users.rust-lang.org/)
- [Rust Discord](https://discord.gg/rust-lang)
- [This Week in Rust](https://this-week-in-rust.org/)

## 🆘 Troubleshooting

Common Rust-related issues and solutions:

1. **Borrow checker errors**
   - Use `Rc<RefCell<T>>` for shared ownership
   - Consider `Cow<T>` for copy-on-write semantics
   - Restructure code to minimize borrowing conflicts

2. **Async deadlock**
   - Avoid blocking operations in async context
   - Use `tokio::task::spawn_blocking` for CPU-intensive work
   - Check for circular await dependencies

3. **Compilation performance**
   - Use `sccache` for compilation caching
   - Enable incremental compilation
   - Consider using nightly compiler for faster builds

For more troubleshooting information, see the [Troubleshooting Guide](Troubleshooting.md).