# Architecture

This document provides a detailed overview of the Core Web architecture, including design patterns, components, and data flow.

## 🏗️ High-Level Architecture

Core Web follows a modular, service-oriented architecture designed for scalability and maintainability. The system is composed of several interconnected components:

```
┌─────────────────────────────────────────────────────────────┐
│                    Load Balancer/Proxy                      │
└─────────────────────┬───────────────────────────────────────┘
                      │
┌─────────────────────┴───────────────────────────────────────┐
│                    Core Web Server (8080)                   │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │   REST API  │  │  GraphQL    │  │       gRPC          │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
│  ┌─────────────────────────────────────────────────────────┐ │
│  │                 Authentication & AuthZ                  │ │
│  └─────────────────────────────────────────────────────────┘ │
└─────────────────────┬───────────────────────────────────────┘
                      │
        ┌─────────────┼─────────────┐            ┌────────────┐
        │             │             │            │            │
┌───────▼──┐   ┌──────▼──┐  ┌───────▼──┐  ┌──────▼──┐   ┌─────▼──────┐
│  MySQL   │   │  Redis  │  │ MongoDB  │  │ClickHouse│   │ WASM Host  │
│ (Primary)│   │(Caching)│  │(Documents)│  │(Analytics)│   │ (Plugins)  │
└──────────┘   └─────────┘  └──────────┘  └──────────┘   └────────────┘
        │             │             │            │            │
        └─────────────┼─────────────┘            │            │
                      │                          │            │
              ┌───────▼───────┐          ┌───────▼──────┐     │
              │ Job Workers   │          │   Events     │     │
              │ (Background)  │          │ (Streaming)  │     │
              └───────────────┘          └──────────────┘     │
                      │                          │            │
              ┌───────▼───────┐          ┌───────▼──────┐     │
              │ Outbox Pattern│          │ Redis Streams│     │
              │   Publisher   │          │  Consumer    │     │
              └───────────────┘          └──────────────┘     │
                                                             │
                                                     ┌───────▼───────┐
                                                     │ Admin Dashboard│
                                                     │   (Yew/WASM)  │
                                                     └───────────────┘
```

## 🧩 Core Components

### 1. Main Web Server

The main web server is the entry point for all client requests. It's built with:

- **Axum/Tower/Hyper** - For HTTP handling
- **Multiple Protocol Support** - REST, GraphQL, gRPC, WebSocket
- **Authentication & Authorization** - JWT, OIDC, RBAC/ABAC
- **Observability** - Tracing, metrics, logging

### 2. Data Layer

Core Web supports multiple databases for different use cases:

- **MySQL** - Primary transactional database with SQLx
- **Redis** - Caching, session storage, pub/sub messaging
- **MongoDB** - Document storage for flexible schemas
- **ClickHouse** - Analytics and time-series data warehouse

### 3. Background Processing

The job worker system handles background tasks:

- **Job Workers** - Dedicated background job processing
- **Scheduled Tasks** - Cron-like recurring task execution
- **Event Streaming** - Redis Streams with durable consumer groups
- **Outbox Pattern** - Reliable event publishing from MySQL to Redis and ClickHouse

### 4. WebAssembly Integration

Core Web includes a WASM plugin system:

- **WASM Plugins Host** - Wasmtime-based plugin system
- **Admin Dashboard** - Yew-based WASM administration interface
- **Feature Flags UI** - Toggle runtime features through web interface

## 🔁 Data Flow Patterns

### Request Processing Flow

1. **Incoming Request** - Client request arrives at the web server
2. **Authentication** - Request is authenticated using JWT/OIDC
3. **Authorization** - Access control checks are performed
4. **Business Logic** - Request is processed by the appropriate handler
5. **Data Access** - Data is retrieved/modified in the database
6. **Response** - Response is formatted and sent back to the client

### Outbox Pattern

For reliable event publishing:

1. **Transaction** - Business operation and outbox record are saved in the same transaction
2. **Polling** - Job worker polls the outbox table for new records
3. **Publishing** - Events are published to Redis and ClickHouse
4. **Cleanup** - Processed outbox records are cleaned up

### Read-Through Caching

For improved read performance:

1. **Cache Check** - Check if data exists in Redis cache
2. **Cache Hit** - Return cached data if available
3. **Cache Miss** - Retrieve data from MySQL/MongoDB
4. **Cache Update** - Store data in Redis with expiration

## 🛡️ Security Architecture

Core Web implements multiple layers of security:

### Authentication
- **JWT Tokens** - Secure token-based authentication
- **OIDC Integration** - Single sign-on support
- **API Keys** - Service-to-service authentication

### Authorization
- **RBAC** - Role-based access control
- **ABAC** - Attribute-based access control with Casbin/Cedar
- **Scope-based Access** - Fine-grained permission control

### Security Headers
- **HSTS** - HTTP Strict Transport Security
- **CSP** - Content Security Policy
- **CORS** - Cross-Origin Resource Sharing protection
- **CSRF** - Cross-Site Request Forgery protection

## 📈 Observability Architecture

Comprehensive observability is built into Core Web:

### Tracing
- **Distributed Tracing** with OpenTelemetry
- **Span Context Propagation** across services
- **Trace Sampling** for performance optimization

### Metrics
- **Application Metrics** - Custom business metrics
- **System Metrics** - Resource utilization metrics
- **Prometheus Integration** - Metrics collection and querying

### Logging
- **Structured Logging** - JSON-formatted logs
- **Log Levels** - Configurable logging levels
- **Log Aggregation** - Centralized log collection

## 🔄 Resilience Patterns

Core Web implements several resilience patterns:

### Retry Mechanisms
- **Exponential Backoff** - Increasing delays between retries
- **Jitter** - Randomization to prevent thundering herds
- **Circuit Breaker** - Fail-fast mechanism for failing services

### Resource Management
- **Bulkhead Pattern** - Resource isolation
- **Timeout Handling** - Prevent hanging requests
- **Rate Limiting** - Token bucket algorithm with Redis backend

## 📦 Deployment Architecture

Core Web is designed for modern deployment environments:

### Containerization
- **Multi-stage Docker Builds** - Optimized container images
- **Distroless Runtime** - Minimal attack surface
- **Health Checks** - Kubernetes-ready endpoints

### Orchestration
- **Kubernetes Support** - Deployment manifests included
- **Horizontal Scaling** - Stateless service design
- **Service Discovery** - Dynamic service registration

## 🧪 Testing Architecture

Core Web includes a comprehensive testing strategy:

### Unit Testing
- **Component-level Tests** - Individual function testing
- **Mock Dependencies** - Isolated test environments
- **Property-based Testing** - Proptest for complex scenarios

### Integration Testing
- **Database Integration** - Testcontainers for real database testing
- **Service Integration** - End-to-end service testing
- **Contract Testing** - API contract verification

### Performance Testing
- **Load Testing** - High-concurrency scenario testing
- **Benchmarking** - Performance regression detection
- **Profiling** - CPU and memory usage analysis

## 📚 Next Steps

To learn more about specific aspects of the architecture:

1. Review the [Crate Stack](Crate-Stack.md) documentation
2. Explore the [API Reference](API-Reference.md)
3. Check out the [Deployment](Deployment.md) guides
4. Learn about [Security](Security.md) implementation details