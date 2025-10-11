# Web Server

The Core Web Server is the primary application server that handles HTTP requests and serves as the entry point for all client interactions.

## 🏗️ Architecture

The web server is built on top of the Axum framework and provides:

- **Multi-protocol support**: REST API, GraphQL, gRPC
- **Authentication & Authorization**: JWT, OIDC, API keys with RBAC/ABAC
- **Caching**: In-memory (Moka) and Redis distributed caching
- **Rate Limiting**: Token bucket algorithm for request throttling
- **Resilience Patterns**: Retry, Circuit Breaker, Bulkhead, Timeout
- **Observability**: OpenTelemetry tracing, metrics, and structured logging

## 🔧 Configuration

The web server can be configured through:

1. **Environment Variables**: Defined in `.env` file
2. **Configuration Files**: YAML/JSON files in the `configs/` directory
3. **Command Line Arguments**: Passed to the binary at startup

### Key Configuration Options

| Option | Environment Variable | Default | Description |
|--------|---------------------|---------|-------------|
| Port | `SERVER_PORT` | 8080 | HTTP port for the server |
| Host | `SERVER_HOST` | 0.0.0.0 | Host binding address |
| TLS | `SERVER_TLS_ENABLED` | false | Enable HTTPS |
| CORS | `SERVER_CORS_ENABLED` | true | Enable CORS headers |
| Compression | `SERVER_COMPRESSION_ENABLED` | true | Enable response compression |

## 🌐 Endpoints

### Health & Monitoring
- `GET /healthz` - Health check endpoint
- `GET /readyz` - Readiness probe for Kubernetes
- `GET /metrics` - Prometheus metrics endpoint

### API Endpoints
- `GET /api/v1/*` - REST API endpoints
- `POST /graphql` - GraphQL endpoint
- `POST /grpc/*` - gRPC endpoints

### Admin Dashboard
- `GET /admin` - Web-based administration interface
- `GET /admin/metrics` - Detailed metrics dashboard
- `GET /admin/logs` - Real-time log viewer

## 🔒 Security Features

The web server implements several security measures:

1. **Authentication**
   - JWT token validation
   - OIDC/OAuth2 integration
   - API key authentication

2. **Authorization**
   - Role-Based Access Control (RBAC)
   - Attribute-Based Access Control (ABAC)
   - Casbin/Cedar policy engine

3. **Security Headers**
   - Content Security Policy (CSP)
   - HTTP Strict Transport Security (HSTS)
   - X-Content-Type-Options
   - X-Frame-Options

4. **Protection Mechanisms**
   - Rate limiting
   - CSRF protection
   - Input validation and sanitization

## ⚡ Performance Optimization

The web server is optimized for performance through:

1. **Caching Strategies**
   - In-memory caching with Moka
   - Redis-based distributed caching
   - HTTP caching headers

2. **Connection Management**
   - Connection pooling for databases
   - HTTP/2 support
   - Keep-alive connections

3. **Resource Management**
   - Efficient memory allocation
   - Async/await for non-blocking I/O
   - Thread pool management

## 📊 Monitoring & Observability

The web server integrates with OpenTelemetry for comprehensive observability:

1. **Distributed Tracing**
   - Request tracing across services
   - Span context propagation
   - Trace ID injection in logs

2. **Metrics Collection**
   - Request/response metrics
   - Database query metrics
   - Cache hit/miss ratios

3. **Structured Logging**
   - JSON-formatted logs
   - Log level configuration
   - Contextual log fields

## 🛠️ Customization

To customize the web server:

1. **Add New Routes**
   ```rust
   // In your handler module
   pub async fn custom_handler() -> Result<impl IntoResponse, AppError> {
       // Your implementation
   }
   
   // In your router setup
   .route("/api/v1/custom", get(custom_handler))
   ```

2. **Middleware Integration**
   ```rust
   // Add custom middleware
   .layer(custom_middleware())
   ```

3. **Service Extensions**
   ```rust
   // Extend the shared state
   app_state.extensions.insert("custom_service", custom_service);
   ```

## 📚 Related Documentation

- [API Reference](API-Reference.md) - Detailed API documentation
- [Authentication Guide](Authentication.md) - Authentication implementation details
- [Deployment Guide](Deployment.md) - Deployment strategies and best practices
- [Monitoring Guide](Monitoring.md) - Observability setup and configuration

## 🆘 Troubleshooting

Common issues and solutions:

1. **Port already in use**
   - Change `SERVER_PORT` in configuration
   - Kill existing process using the port

2. **TLS certificate errors**
   - Verify certificate paths in configuration
   - Check certificate validity and permissions

3. **CORS issues**
   - Configure allowed origins in settings
   - Check preflight request handling

For more troubleshooting information, see the [Troubleshooting Guide](Troubleshooting.md).