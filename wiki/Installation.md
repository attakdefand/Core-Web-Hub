# Installation Guide

This guide provides detailed instructions for installing Core Web on your system.

## 📋 Prerequisites

Before installing Core Web, ensure you have the following prerequisites:

### System Requirements
- **Operating System**: Linux, macOS, or Windows (WSL recommended for Windows)
- **CPU**: Minimum 2 cores, recommended 4+ cores
- **RAM**: Minimum 4GB, recommended 8GB+
- **Disk Space**: Minimum 10GB free space

### Required Software
- **Rust** (latest stable version) - [Install Rust](https://www.rust-lang.org/tools/install)
- **Docker and Docker Compose** - [Install Docker](https://docs.docker.com/get-docker/)
- **Git** - [Install Git](https://git-scm.com/book/en/v2/Getting-Started-Installing-Git)
- **Node.js** (for frontend development) - [Install Node.js](https://nodejs.org/)

### Optional Tools
- **kubectl** - For Kubernetes deployments
- **Helm** - For Helm chart deployments
- **Terraform** - For infrastructure provisioning

## 🛠️ Installation Methods

### Option 1: Docker Installation (Recommended)

For production deployments, we recommend using Docker:

```bash
# Clone the repository
git clone https://github.com/your-org/core-web.git
cd core-web

# Build the Docker images
docker-compose build

# Start all services
docker-compose up -d
```

### Option 2: Source Installation

For development or custom deployments:

```bash
# Clone the repository
git clone https://github.com/your-org/core-web.git
cd core-web

# Install dependencies
cargo build

# Start supporting services
./scripts/dev-up.sh

# Run the application
cargo run
```

## 🔧 Configuration

After installation, configure Core Web by:

1. Copying `.env.example` to `.env` and adjusting values
2. Setting up database connections
3. Configuring authentication providers
4. Adjusting performance settings

Refer to the [Configuration Guide](Configuration.md) for detailed configuration options.

## 🧪 Verification

Verify your installation by:

1. Checking service health: `curl http://localhost:8080/healthz`
2. Running tests: `cargo test`
3. Accessing the admin dashboard at `http://localhost:8080/admin`

## 🆘 Troubleshooting

If you encounter issues during installation:

1. Check the [Troubleshooting Guide](Troubleshooting.md)
2. Ensure all prerequisites are met
3. Verify Docker daemon is running
4. Check firewall and network settings

## 📚 Next Steps

After successful installation:

1. Explore the [Quick Start Guide](Quick-Start-Guide.md)
2. Review the [API Reference](API-Reference.md)
3. Learn about [Deployment Options](Deployment.md)
4. Check out the [Admin Dashboard](Admin-Dashboard.md)

## 🔄 Updates

To update Core Web to the latest version:

```bash
# Pull the latest changes
git pull origin main

# Update dependencies
cargo update

# Rebuild and restart services
docker-compose up -d --build
```

For major version updates, refer to the [Changelog](Changelog.md) for breaking changes and migration guides.