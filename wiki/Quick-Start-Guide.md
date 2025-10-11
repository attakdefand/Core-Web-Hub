# Quick Start Guide

This guide will help you get Core Web up and running quickly on your local machine.

## 📋 Prerequisites

Before you begin, ensure you have the following installed:

- **Rust** (latest stable version) - [Install Rust](https://www.rust-lang.org/tools/install)
- **Docker and Docker Compose** - [Install Docker](https://docs.docker.com/get-docker/)
- **Git** - [Install Git](https://git-scm.com/book/en/v2/Getting-Started-Installing-Git)

## 🚀 Installation Steps

### 1. Clone the Repository

```bash
git clone https://github.com/your-org/core-web.git
cd core-web
```

### 2. Start Supporting Services

Core Web requires several services to run. Start them using the development script:

```bash
./scripts/dev-up.sh
```

This script will:
- Create necessary data directories
- Start MySQL, Redis, MongoDB, ClickHouse, and OpenTelemetry collector using Docker Compose
- Display the ports on which each service is running

### 3. Run the Main Web Server

In a new terminal, start the main web server:

```bash
cd apps/core-web
cargo run
```

The server will start on port 8080 by default. You can access the API at `http://localhost:8080`.

### 4. Verify Installation

Check that the server is running by accessing the health endpoint:

```bash
curl http://localhost:8080/healthz
```

You should receive a response indicating the service is healthy.

## 🧪 Testing

Run the full test suite to ensure everything is working correctly:

```bash
cargo test
```

## 🛠️ CLI Tool

Core Web includes a powerful CLI tool for managing the application:

```bash
# Navigate to the CLI crate
cd crates/core-cli

# Run CLI commands
cargo run -- --help        # Show help
cargo run -- start         # Start the server
cargo run -- status        # Check server status
cargo run -- health        # Run health checks
cargo run -- logs          # View logs
```

## 🌐 Accessing Services

Once everything is running, you can access the following services:

| Service | URL | Description |
|---------|-----|-------------|
| Main Web Server | http://localhost:8080 | Primary application server |
| Metrics | http://localhost:8081/metrics | Prometheus metrics endpoint |
| MySQL Database | localhost:3306 | Primary relational database |
| Redis | localhost:6379 | In-memory data structure store |
| MongoDB | localhost:27017 | Document-based database |
| ClickHouse | http://localhost:8123 | Analytical database |
| OpenTelemetry | http://localhost:4318 | Observability collector |

## 📚 Next Steps

After completing the quick start:

1. Explore the [API Reference](API-Reference.md) to learn about available endpoints
2. Check out the [Configuration](Configuration.md) guide to customize your setup
3. Review the [Development Setup](Development-Setup.md) for a full development environment
4. Learn about [Deployment](Deployment.md) options for production environments

## 🤔 Need Help?

If you encounter any issues during the quick start process:

1. Check the [Troubleshooting](Troubleshooting.md) guide
2. Review the [FAQ](FAQ.md)
3. [Open an issue](https://github.com/your-org/core-web/issues) on GitHub

Happy coding with Core Web!