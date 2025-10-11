# CLI Tool

The Core Web CLI Tool is a powerful command-line interface for managing, monitoring, and interacting with the Core Web platform. It provides developers and operators with convenient access to common tasks without needing to use the web interface.

## 🏗️ Architecture

The CLI tool is built using the Clap crate for argument parsing and provides:

- **Command Structure**: Hierarchical command organization
- **Configuration Management**: Environment-aware configuration loading
- **Service Interaction**: Direct API calls to Core Web services
- **Output Formatting**: JSON, table, and human-readable output formats
- **Interactive Mode**: REPL-style interactive session support

## 🔧 Installation

The CLI tool can be installed in several ways:

### From Source
```bash
# Navigate to the CLI crate
cd crates/core-cli

# Install globally
cargo install --path .

# Or run directly
cargo run -- [commands]
```

### Using Pre-built Binaries
```bash
# Download the latest release
curl -L https://github.com/your-org/core-web/releases/latest/download/core-cli -o core-cli
chmod +x core-cli
sudo mv core-cli /usr/local/bin/
```

## 📦 Commands

### Help System
```bash
# Show general help
core-cli --help

# Show help for specific command
core-cli [command] --help

# Show version information
core-cli --version
```

### Server Management
```bash
# Start the server
core-cli server start

# Stop the server
core-cli server stop

# Restart the server
core-cli server restart

# Check server status
core-cli server status

# View server logs
core-cli server logs [--follow] [--lines N]
```

### Database Operations
```bash
# Run database migrations
core-cli db migrate

# Create a new migration
core-cli db create-migration [name]

# Rollback last migration
core-cli db rollback

# Seed database with test data
core-cli db seed

# Backup database
core-cli db backup [--output PATH]
```

### User Management
```bash
# List users
core-cli users list [--format json|table]

# Create a new user
core-cli users create --email EMAIL --name NAME [--role ROLE]

# Update user information
core-cli users update [user-id] [--email EMAIL] [--name NAME] [--role ROLE]

# Delete a user
core-cli users delete [user-id]

# Reset user password
core-cli users reset-password [user-id]
```

### Configuration Management
```bash
# View current configuration
core-cli config show

# Set configuration value
core-cli config set [key] [value]

# Reset configuration to defaults
core-cli config reset

# Validate configuration
core-cli config validate
```

### Monitoring & Diagnostics
```bash
# Check system health
core-cli health check

# Run diagnostics
core-cli diag run

# View metrics
core-cli metrics [--format json]

# Test connectivity to services
core-cli ping [service]
```

### Job Management
```bash
# List queued jobs
core-cli jobs list

# Cancel a job
core-cli jobs cancel [job-id]

# Retry failed job
core-cli jobs retry [job-id]

# Schedule a new job
core-cli jobs schedule [cron-expression] [command]
```

## ⚙️ Configuration

The CLI tool can be configured through multiple methods:

### Configuration File
Create `~/.config/core-cli/config.yaml`:
```yaml
server:
  host: localhost
  port: 8080
  tls: false
  
database:
  url: mysql://user:pass@localhost:3306/coreweb
  
output:
  format: table
  color: true
  
logging:
  level: info
```

### Environment Variables
```bash
export CORE_CLI_SERVER_HOST=localhost
export CORE_CLI_SERVER_PORT=8080
export CORE_CLI_DATABASE_URL=mysql://user:pass@localhost:3306/coreweb
```

### Command Line Flags
```bash
core-cli --host localhost --port 8080 server status
```

## 🛠️ Custom Commands

You can extend the CLI with custom commands:

```rust
use clap::{Args, Subcommand};
use core_cli::{CliCommand, CliResult};

#[derive(Subcommand)]
pub enum CustomCommands {
    /// Custom analytics command
    Analytics(AnalyticsArgs),
}

#[derive(Args)]
pub struct AnalyticsArgs {
    /// Date range for analytics
    #[arg(long)]
    date_range: Option<String>,
    
    /// Output format
    #[arg(long, default_value = "table")]
    format: String,
}

impl CliCommand for AnalyticsArgs {
    async fn execute(&self) -> CliResult {
        // Implementation here
        println!("Running analytics...");
        Ok(())
    }
}
```

## 🔒 Security Features

### Authentication
- Token-based authentication
- API key support
- Certificate-based authentication (for secure environments)

### Authorization
- Role-based access control
- Command-level permissions
- Audit logging for sensitive operations

### Secure Communication
- TLS/SSL support for all connections
- Certificate pinning
- Secure credential storage

## ⚡ Performance Optimization

### Caching
- Command result caching
- Configuration caching
- API response caching

### Parallel Execution
- Concurrent API calls
- Parallel job processing
- Batch operations support

### Resource Management
- Connection pooling
- Memory-efficient output formatting
- Streaming for large data operations

## 📊 Output Formats

The CLI supports multiple output formats for better integration:

### Table Format (Default)
```
ID    Name           Email                 Role      Status
----  -------------  --------------------  --------  --------
1     John Doe       john@example.com      admin     active
2     Jane Smith     jane@example.com      user      active
```

### JSON Format
```json
[
  {
    "id": 1,
    "name": "John Doe",
    "email": "john@example.com",
    "role": "admin",
    "status": "active"
  }
]
```

### CSV Format
```
id,name,email,role,status
1,John Doe,john@example.com,admin,active
2,Jane Smith,jane@example.com,user,active
```

## 📚 Related Documentation

- [Development Setup](Development-Setup.md) - Setting up for CLI development
- [Configuration Guide](Configuration.md) - Configuration options
- [API Reference](API-Reference.md) - Underlying API endpoints
- [Deployment Guide](Deployment.md) - Deployment considerations

## 🆘 Troubleshooting

Common issues and solutions:

1. **Command not found**
   - Verify installation path
   - Check PATH environment variable
   - Reinstall the CLI tool

2. **Authentication failures**
   - Verify credentials
   - Check token expiration
   - Review server configuration

3. **Connection timeouts**
   - Check server availability
   - Review network connectivity
   - Adjust timeout settings

For more troubleshooting information, see the [Troubleshooting Guide](Troubleshooting.md).