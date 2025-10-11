# WASM Plugins

The WASM Plugin System enables extensibility and customization of the Core Web platform through WebAssembly modules. This allows developers to write plugins in multiple languages that compile to WASM and safely execute within the Core Web runtime.

## 🏗️ Architecture

The WASM plugin system is built on top of the Wasmer runtime and provides:

- **Sandboxed Execution**: Secure isolation of plugin code
- **Multi-language Support**: Write plugins in Rust, AssemblyScript, C/C++, and more
- **Host Function Interface**: Access to Core Web services and data
- **Plugin Lifecycle Management**: Load, unload, and update plugins dynamically
- **Performance Isolation**: Resource limits and monitoring
- **Observability**: Tracing and metrics for plugin execution

## 🔧 Plugin Development

### Creating a Plugin in Rust

```rust
// Cargo.toml
[package]
name = "my-coreweb-plugin"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
core-web-plugin-api = "0.1"
serde = { version = "1.0", features = ["derive"] }

// src/lib.rs
use core_web_plugin_api::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Config {
    message: String,
}

#[plugin_main]
fn main(context: &PluginContext) -> PluginResult {
    let config: Config = context.get_config()?;
    
    context.register_handler("greet", move |req: HttpRequest| -> HttpResponse {
        HttpResponse {
            status: 200,
            body: format!("Hello from plugin! {}", config.message),
            headers: Default::default(),
        }
    })?;
    
    Ok(())
}
```

### Creating a Plugin in AssemblyScript

```typescript
// assembly/index.ts
import { PluginContext, HttpRequest, HttpResponse } from "core-web-plugin-api";

export function greet(request: HttpRequest): HttpResponse {
    return {
        status: 200,
        body: "Hello from AssemblyScript plugin!",
        headers: new Map()
    };
}

export function _start(context: PluginContext): void {
    context.registerHandler("greet", greet);
}
```

## 📦 Plugin Management

### Installing Plugins
```bash
# Install from local file
core-cli plugins install ./my-plugin.wasm

# Install from URL
core-cli plugins install https://example.com/plugins/my-plugin.wasm

# Install from registry
core-cli plugins install @coreweb/my-plugin
```

### Managing Plugins
```bash
# List installed plugins
core-cli plugins list

# Enable a plugin
core-cli plugins enable [plugin-id]

# Disable a plugin
core-cli plugins disable [plugin-id]

# Update a plugin
core-cli plugins update [plugin-id]

# Remove a plugin
core-cli plugins remove [plugin-id]
```

### Plugin Configuration
```yaml
# plugins/my-plugin.yaml
plugin:
  id: my-plugin
  version: 1.0.0
  enabled: true
  
config:
  message: "Custom message"
  
permissions:
  - http.client
  - database.read
  - filesystem.read
  
resources:
  memory: 128MB
  cpu: 0.5
```

## 🔌 Plugin Interfaces

### HTTP Handlers
Plugins can register HTTP endpoints:

```rust
context.register_handler("my-endpoint", |req: HttpRequest| -> HttpResponse {
    HttpResponse {
        status: 200,
        body: "Hello from plugin endpoint!".to_string(),
        headers: [("Content-Type".to_string(), "text/plain".to_string())].into()
    }
})?;
```

### Event Handlers
Plugins can subscribe to system events:

```rust
context.subscribe("user.created", |event: Event| -> Result<(), Error> {
    // Process user creation event
    println!("New user created: {:?}", event.data);
    Ok(())
})?;
```

### Middleware
Plugins can provide middleware functions:

```rust
context.register_middleware(|req: HttpRequest, next: NextFn| -> HttpResponse {
    // Pre-processing
    println!("Request to: {}", req.path);
    
    // Call next middleware/handler
    let response = next(req);
    
    // Post-processing
    println!("Response status: {}", response.status);
    
    response
})?;
```

## 🔒 Security Model

### Sandboxing
- Memory isolation
- No direct system calls
- Controlled resource access
- Time-based execution limits

### Permissions System
Plugins declare required permissions:
- **http.client**: Make outbound HTTP requests
- **database.read/write**: Access database
- **filesystem.read/write**: File system access
- **network.bind**: Bind to network ports
- **env.vars**: Access environment variables

### Validation
- WASM module validation
- Signature verification
- Static analysis
- Runtime monitoring

## ⚡ Performance Considerations

### Resource Limits
```yaml
resources:
  memory: 256MB      # Maximum memory usage
  cpu: 1.0           # CPU shares (relative to system)
  execution_time: 30s # Maximum execution time per call
```

### Caching
- Module compilation caching
- Instance pooling
- Result caching
- Memory pre-allocation

### Optimization
- Ahead-of-time (AOT) compilation
- Module preloading
- Concurrent execution
- Memory-efficient data exchange

## 📊 Monitoring & Observability

### Metrics
- Plugin execution time
- Memory usage
- Error rates
- Invocation counts

### Tracing
- Distributed tracing integration
- Plugin execution spans
- Error tracing
- Performance bottleneck identification

### Logging
- Structured plugin logs
- Log level configuration
- Contextual log fields
- Audit trails

## 🛠️ Plugin Registry

### Self-hosted Registry
```bash
# Start a plugin registry
core-cli registry start --port 8085

# Publish a plugin
core-cli registry publish ./my-plugin.wasm
```

### Public Registry Integration
- Integration with wasmhub.io
- Custom registry support
- Private registry authentication
- Version management

## 📚 Related Documentation

- [Development Setup](Development-Setup.md) - Setting up for plugin development
- [API Reference](API-Reference.md) - Plugin API documentation
- [Security Guide](Security.md) - Security considerations
- [Monitoring Guide](Monitoring.md) - Observability setup

## 🆘 Troubleshooting

Common issues and solutions:

1. **Plugin fails to load**
   - Check WASM module validity
   - Verify plugin API compatibility
   - Review permission requirements

2. **Performance issues**
   - Monitor resource usage metrics
   - Check execution time limits
   - Optimize plugin code

3. **Security violations**
   - Review permission declarations
   - Check sandboxing configuration
   - Audit plugin code

For more troubleshooting information, see the [Troubleshooting Guide](Troubleshooting.md).