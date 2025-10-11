# Development Setup

This guide provides detailed instructions for setting up a complete development environment for Core Web.

## 📋 Prerequisites

Before setting up your development environment, ensure you have the following installed:

### Required Tools

- **Rust** (latest stable version) - [Install Rust](https://www.rust-lang.org/tools/install)
- **Docker and Docker Compose** - [Install Docker](https://docs.docker.com/get-docker/)
- **Git** - [Install Git](https://git-scm.com/book/en/v2/Getting-Started-Installing-Git)
- **Text Editor or IDE** - VS Code, IntelliJ IDEA, or any Rust-compatible editor

### Recommended Tools

- **rust-analyzer** - Language server for Rust
- **cargo-watch** - Watch for changes and automatically rebuild
- **cargo-edit** - Manage dependencies from the command line
- **just** - Command runner (alternative to Make)

## 🛠️ Environment Setup

### 1. Clone the Repository

```bash
git clone https://github.com/your-org/core-web.git
cd core-web
```

### 2. Install Rust Toolchain

Ensure you have the latest stable Rust version:

```bash
rustup update
rustc --version
```

Install additional components:

```bash
rustup component add rustfmt clippy
```

### 3. Verify Installation

Check that all required tools are installed:

```bash
rustc --version
cargo --version
docker --version
docker-compose --version
git --version
```

## 🐳 Docker Development Environment

Core Web uses Docker Compose to manage development dependencies.

### Starting Development Services

Start all required services:

```bash
./scripts/dev-up.sh
```

This script will:
- Create necessary data directories
- Start MySQL, Redis, MongoDB, ClickHouse, and OpenTelemetry collector
- Display the ports on which each service is running

### Stopping Development Services

Stop all services when you're done:

```bash
./scripts/dev-down.sh
```

### Service Ports

The development environment includes the following services:

| Service | Port | Description |
|---------|------|-------------|
| MySQL | 3306 | Primary database |
| Redis | 6379 | Caching and messaging |
| MongoDB | 27017 | Document database |
| ClickHouse | 8123, 9000 | Analytics database |
| OpenTelemetry | 4317, 4318 | Observability collector |

## 🧪 Database Setup

### MySQL Configuration

The development environment automatically creates a MySQL database with:

- Database: `appdb`
- User: `user`
- Password: `pass`
- Root Password: `pass`

### Running Migrations

Apply database migrations:

```bash
./scripts/migrate.sh
```

### Seeding Data

Insert sample data:

```bash
./scripts/ch-insert-sample.sh
```

## 🔧 Configuration

### Environment Variables

Core Web can be configured using environment variables. Create a `.env` file in the project root:

```bash
cp .env.example .env
```

Edit the `.env` file to customize your configuration:

```bash
# Database URLs
DATABASE_URL=mysql://user:pass@localhost:3306/appdb
REDIS_URL=redis://localhost:6379
MONGO_URL=mongodb://localhost:27017/appdb
CLICKHOUSE_URL=http://localhost:8123

# JWT Secret
JWT_SECRET=my_secret_key

# Server Configuration
SERVER_PORT=8080
```

### Configuration Files

Alternative to environment variables, you can use TOML configuration files:

- `configs/development.toml` - Development configuration
- `configs/staging.toml` - Staging configuration
- `configs/production.toml` - Production configuration

## 🚀 Running the Application

### Main Web Server

Start the main web server:

```bash
cd apps/core-web
cargo run
```

With specific features:

```bash
cargo run --features "http3,otel,pprof"
```

### Jobs Worker

Start the background jobs worker:

```bash
cd apps/jobs-worker
cargo run
```

### WebSocket Gateway

Start the WebSocket gateway:

```bash
cd apps/ws-gateway
cargo run
```

### CLI Tool

Use the CLI tool for various operations:

```bash
cd crates/core-cli
cargo run -- --help
```

## 🧪 Testing

### Running Tests

Run all tests:

```bash
cargo test
```

Run tests for a specific crate:

```bash
cd crates/core-analytics
cargo test
```

Run tests with specific features:

```bash
cargo test --features "http3,otel"
```

### Continuous Testing

Watch for changes and automatically run tests:

```bash
cargo watch -x test
```

### Test Coverage

Generate test coverage report:

```bash
cargo tarpaulin --out Html
```

## 📝 Code Quality

### Formatting

Format the codebase:

```bash
cargo fmt
```

Check formatting without making changes:

```bash
cargo fmt -- --check
```

### Linting

Run Clippy for linting:

```bash
cargo clippy --all-targets --all-features
```

Fix Clippy suggestions:

```bash
cargo clippy --all-targets --all-features --fix
```

### Documentation

Build documentation:

```bash
cargo doc --no-deps --all-features
```

Open documentation in browser:

```bash
cargo doc --no-deps --all-features --open
```

## 🛠️ Development Tools

### Cargo Extensions

Install useful Cargo extensions:

```bash
cargo install cargo-watch
cargo install cargo-edit
cargo install cargo-audit
cargo install cargo-outdated
```

### Editor Setup

#### VS Code

Install the Rust extension pack:

1. Install the [Rust](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust) extension
2. Install [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=matklad.rust-analyzer)
3. Configure settings for optimal Rust development

#### IntelliJ IDEA

1. Install the Rust plugin
2. Configure the Rust toolchain
3. Enable Cargo check on file save

### Debugging

#### Debugging with GDB

Debug a binary with GDB:

```bash
cargo build
gdb target/debug/core-web
```

#### Debugging with LLDB

Debug with LLDB:

```bash
cargo build
lldb target/debug/core-web
```

## 📊 Profiling

### CPU Profiling

Enable CPU profiling:

```bash
cd apps/core-web
cargo run --features "pprof"
```

### Memory Profiling

Use Valgrind for memory profiling:

```bash
valgrind --tool=massif cargo run
```

### Benchmarking

Run benchmarks:

```bash
cargo bench
```

## 🐛 Troubleshooting

### Common Issues

#### Port Conflicts

If you see port conflicts, stop existing services:

```bash
./scripts/dev-down.sh
```

Or change the ports in the Docker Compose file and configuration.

#### Database Connection Errors

Verify that all services are running:

```bash
docker-compose -f docker/compose.dev.yml ps
```

Check the connection strings in your configuration.

#### Compilation Errors

Update dependencies:

```bash
cargo update
```

Clean and rebuild:

```bash
cargo clean
cargo build
```

### Logs

View application logs:

```bash
# For the main web server
cd apps/core-web
RUST_LOG=debug cargo run

# For Docker services
docker-compose -f docker/compose.dev.yml logs -f
```

## 🔄 Development Workflow

### Typical Development Cycle

1. **Start services**: `./scripts/dev-up.sh`
2. **Make changes**: Edit code in your editor
3. **Format code**: `cargo fmt`
4. **Run linter**: `cargo clippy`
5. **Run tests**: `cargo test`
6. **Run application**: `cargo run`
7. **Commit changes**: `git add . && git commit`

### Hot Reloading

Use cargo-watch for automatic rebuilding:

```bash
cargo watch -x run
```

### Feature Development

When developing with specific features:

```bash
# Run with specific features
cargo run --features "http3,otel"

# Test with specific features
cargo test --features "http3,otel"
```

## 🧰 Useful Scripts

### Development Scripts

The `scripts/` directory contains useful development scripts:

- `dev-up.sh` - Start development environment
- `dev-down.sh` - Stop development environment
- `migrate.sh` - Run database migrations
- `generate-code.sh` - Generate code from specifications
- `ch-insert-sample.sh` - Insert sample data into ClickHouse

### Custom Scripts

Create custom scripts for your workflow:

```bash
#!/bin/bash
# scripts/my-workflow.sh

# Start services
./scripts/dev-up.sh

# Run migrations
./scripts/migrate.sh

# Start the application
cd apps/core-web
cargo run
```

Make the script executable:

```bash
chmod +x scripts/my-workflow.sh
```

## 🌐 Network Configuration

### Local Development URLs

Access services at these URLs during development:

- **Main Web Server**: http://localhost:8080
- **Metrics Endpoint**: http://localhost:8081/metrics
- **GraphQL API**: http://localhost:8080/graphql
- **gRPC API**: http://localhost:9090
- **WebSocket**: ws://localhost:8080/realtime

### Docker Network

Services communicate through the Docker network. Use service names for inter-container communication:

```rust
// Connect to MySQL from another service
let database_url = "mysql://user:pass@mysql:3306/appdb";
```

## 🔐 TLS Certificates

For HTTPS development, generate certificates:

```bash
# Generate development certificates
openssl req -x509 -newkey rsa:4096 -keyout key.pem -out cert.pem -days 365 -nodes
```

## 📚 Next Steps

After setting up your development environment:

1. Run through the [Quick Start Guide](Quick-Start-Guide.md)
2. Explore the [API Reference](API-Reference.md)
3. Review the [Testing](Testing.md) documentation
4. Learn about [Debugging](#) techniques
5. Check out the [Contributing](Contributing.md) guide