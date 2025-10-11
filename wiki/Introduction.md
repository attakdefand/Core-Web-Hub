# Introduction to Core Web

Core Web is a comprehensive, production-ready web platform built with Rust that provides everything you need to build scalable, secure, and high-performance web applications. With support for multiple protocols, advanced security features, and enterprise-grade observability, Core Web is designed to handle the most demanding workloads.

## 🎯 Project Goals

Core Web was created with the following goals in mind:

1. **Performance**: Leverage Rust's zero-cost abstractions and memory safety to deliver exceptional performance
2. **Scalability**: Design for horizontal scaling and high concurrency
3. **Security**: Implement security best practices at every level
4. **Observability**: Provide comprehensive monitoring and debugging capabilities
5. **Developer Experience**: Offer excellent tooling and documentation
6. **Flexibility**: Support multiple protocols and deployment options

## ✨ Key Features

### 🌐 Multi-Protocol Support
- **REST API** with full CRUD operations, pagination, and ETags
- **GraphQL** with schema and resolvers
- **gRPC** with Protocol Buffer service contracts
- **WebSocket/SSE** for real-time communication

### 🗄️ Multi-Database Integration
- **MySQL** - Primary transactional database
- **Redis** - Caching, session storage, and pub/pub messaging
- **MongoDB** - Document storage for flexible schemas
- **ClickHouse** - Analytics and time-series data warehouse

### 🔒 Advanced Security
- **Authentication**: JWT, OIDC, and API key support
- **Authorization**: RBAC and ABAC with Casbin/Cedar
- **Security Headers**: HSTS, CSP, CORS/CSRF protection
- **Compliance**: Data protection regulation compliance

### 📈 Observability & Monitoring
- **Distributed Tracing** with OpenTelemetry
- **Metrics Collection** and dashboarding
- **Structured Logging** with multiple output formats
- **Health Checks** with Kubernetes-ready endpoints

### ⚡ Performance & Resilience
- **Caching Layers**: In-memory (Moka) and Redis distributed caching
- **Resilience Patterns**: Retry, Circuit Breaker, Bulkhead, Timeout
- **Rate Limiting**: Token bucket algorithm
- **Idempotency**: Redis-backed POST idempotency

## 🏗️ Architecture Overview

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

## 📦 Components

Core Web consists of several components working together:

1. **Main Web Server** - The primary application server handling HTTP requests
2. **Jobs Worker** - Background job processing service
3. **WebSocket Gateway** - Real-time communication gateway
4. **CLI Tool** - Command-line interface for managing the application
5. **WASM Plugin Host** - WebAssembly plugin system for extensibility

## 🚀 Why Core Web?

Core Web stands out from other web frameworks because:

- **Built with Rust**: Memory safety without garbage collection
- **Production Ready**: Enterprise-grade features out of the box
- **Multi-Protocol**: Support for REST, GraphQL, gRPC, and WebSockets
- **Observability First**: Comprehensive monitoring and tracing
- **Security Focused**: Multiple authentication and authorization methods
- **Highly Scalable**: Designed for horizontal scaling
- **Extensible**: Plugin system for custom functionality

## 📚 Next Steps

To get started with Core Web:

1. Check out the [Quick Start Guide](Quick-Start-Guide.md)
2. Review the [Architecture](Architecture.md) documentation
3. Explore the [API Reference](API-Reference.md)
4. Learn about [Deployment](Deployment.md) options

Join our community and start building amazing applications with Core Web today!