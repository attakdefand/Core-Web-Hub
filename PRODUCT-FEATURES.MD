# Product Features

## Core Web Server Features

### 1. Multi-Protocol API Support
- **REST API**: Built with Axum/Tower, featuring pagination, ETags, and OpenAPI specification
- **GraphQL**: Full GraphQL support with schema and resolvers
- **gRPC**: Protocol buffer-based RPC with service contracts
- **WebSocket/SSE**: Real-time communication protocols

### 2. Data Management
- **Multi-Database Support**:
  - MySQL: Primary transactional database with SQLx
  - Redis: Caching, session storage, and pub/sub messaging
  - MongoDB: Document storage for flexible schemas
  - ClickHouse: Analytics and time-series data warehouse
- **Data Patterns**:
  - Outbox pattern for reliable event publishing
  - Read-through caching with Redis
  - ETag-based conditional requests
  - Graceful degradation when analytics systems are down

### 3. Security & Authentication
- **Authentication**:
  - JWT (JSON Web Tokens) support
  - OIDC (OpenID Connect) integration
  - API key authentication
- **Authorization**:
  - RBAC (Role-Based Access Control)
  - ABAC (Attribute-Based Access Control) with Casbin/Cedar
- **Security Headers**:
  - HSTS (HTTP Strict Transport Security)
  - CSP (Content Security Policy)
  - CORS/CSRF protection

### 4. Performance & Resilience
- **Caching Layers**:
  - In-memory caching (Moka)
  - Distributed Redis caching
- **Resilience Patterns**:
  - Retry mechanisms with exponential backoff
  - Circuit breaker implementation
  - Bulkhead pattern for resource isolation
  - Timeout handling
- **Rate Limiting**: Token bucket algorithm with Redis backend
- **Idempotency**: Redis-backed POST idempotency

### 5. Observability
- **Tracing**: Distributed tracing with OpenTelemetry
- **Metrics**: Application and system metrics collection
- **Logging**: Structured logging with multiple output formats
- **Health Checks**: Kubernetes-ready /healthz and /readyz endpoints

### 6. Background Processing
- **Job Workers**: Dedicated background job processing
- **Scheduled Tasks**: Cron-like recurring task execution
- **Event Streaming**: Redis Streams with durable consumer groups
- **Outbox Pattern**: Reliable event publishing from MySQL to Redis and ClickHouse

### 7. WebAssembly Integration
- **WASM Plugins Host**: Wasmtime-based plugin system
- **Admin Dashboard**: Yew-based WASM administration interface
- **Feature Flags UI**: Toggle runtime features through web interface

### 8. Deployment & Operations
- **Containerization**: Multi-stage Docker builds with distroless runtime
- **Kubernetes Support**: Ready for K8s deployment with manifests
- **Configuration Management**: Layered configuration system
- **Migration Tools**: Database migration support

### 9. Developer Experience
- **Multiple Client SDKs**: Auto-generated REST and gRPC clients
- **Documentation**: Comprehensive API documentation (OpenAPI, GraphQL SDL)
- **Testing Infrastructure**: Test containers, fixtures, and assertions
- **Code Generation**: Automated code generation for protobufs and API clients