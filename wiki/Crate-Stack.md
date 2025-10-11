# Crate Stack

This document provides an overview of the Rust crates used in the Core Web project, organized by category and functionality.

## 🌐 Web Framework

### Axum Ecosystem
- **axum** - Ergonomic and modular web framework built with Tokio, Tower, and Hyper
- **tower** - Service abstraction and utilities
- **hyper** - HTTP implementation

### HTTP/2 and HTTP/3
- **h3** - HTTP/3 implementation
- **h3-quinn** - QUIC transport for HTTP/3
- **quinn** - QUIC transport implementation
- **rustls** - Rust TLS library

## 🔐 Security

### Authentication
- **jsonwebtoken** - JWT implementation
- **oauth2** - OAuth 2.0 client implementation

### Authorization
- **casbin** - Authorization library supporting ACL, RBAC, ABAC
- **cedar** - AWS Cedar policy language implementation

### TLS
- **rustls** - Rust TLS library
- **rustls-pemfile** - PEM file parser for rustls
- **tokio-rustls** - TLS support for Tokio

## 🗄️ Database

### SQL Database
- **sqlx** - Async SQL toolkit with compile-time query checking
  - MySQL support
  - PostgreSQL support (optional)
  - SQLite support (optional)

### NoSQL Databases
- **redis** - Redis client library
- **mongodb** - MongoDB driver

### Analytics Database
- **clickhouse** - ClickHouse client library

### Connection Pooling
- **sqlx** - Built-in connection pooling
- **redis** - Built-in connection pooling

## 📊 APIs

### REST API
- **utoipa** - OpenAPI documentation generator

### GraphQL
- **async-graphql** - GraphQL server implementation

### gRPC
- **tonic** - gRPC implementation
- **tonic-build** - Code generation for gRPC services
- **prost** - Protocol Buffers implementation

## 🔍 Observability

### Tracing
- **tracing** - Application-level tracing framework
- **tracing-subscriber** - Subscriber implementations for tracing
- **tracing-opentelemetry** - OpenTelemetry integration for tracing
- **opentelemetry** - OpenTelemetry implementation
- **opentelemetry-otlp** - OTLP exporter for OpenTelemetry
- **opentelemetry_sdk** - OpenTelemetry SDK

### Metrics
- **metrics** - Metrics collection facade
- **metrics-exporter-prometheus** - Prometheus exporter
- **metrics-util** - Metrics utilities

### Logging
- **tracing-subscriber** - Structured logging
- **serde_json** - JSON serialization for logs

## ⚡ Performance & Caching

### In-Memory Caching
- **moka** - High-performance concurrent caching library

### Distributed Caching
- **redis** - Redis client for distributed caching

### Concurrency
- **tokio** - Asynchronous runtime
- **futures** - Asynchronous programming utilities

### Profiling
- **pprof** - CPU and memory profiling
- **criterion** - Benchmarking framework

## 🛠️ Utilities

### Serialization
- **serde** - Serialization framework
- **serde_json** - JSON support for serde

### Configuration
- **config** - Configuration management

### Error Handling
- **anyhow** - Flexible error handling
- **thiserror** - Error definition utilities

### UUID
- **uuid** - UUID generation and parsing

### Date/Time
- **chrono** - Date and time library

### Command Line
- **clap** - Command line argument parsing

## 🧪 Testing

### Unit Testing
- **tokio-test** - Testing utilities for Tokio

### Integration Testing
- **testcontainers** - Test containers for integration testing
- **assert_cmd** - Command line testing
- **predicates** - Assertion predicates

### Property Testing
- **proptest** - Property-based testing

### Snapshot Testing
- **insta** - Snapshot testing

## 🦀 WebAssembly

### WASM Runtime
- **wasmtime** - WebAssembly runtime

### Web Framework
- **yew** - Web framework for WASM applications

## 📅 Scheduling

### Cron
- **cron** - Cron expression parser and scheduler

## 📈 Analytics & Machine Learning

### Machine Learning
- **linfa** - Machine learning framework
- **ndarray** - N-dimensional array library

## 📦 Development Tools

### Code Generation
- **tonic-build** - gRPC code generation
- **prost-build** - Protocol Buffers code generation

### Build System
- **cargo** - Rust package manager and build tool

## 📚 Documentation Generation

### API Documentation
- **utoipa** - OpenAPI documentation
- **async-graphql** - GraphQL schema generation

## 🧩 Plugin System

### WASM Plugins
- **wasmtime** - WebAssembly runtime for plugins

## 📋 Template Engine (Optional)

### HTML Templates
- **askama** - Type-safe compile-time templates (if used)
- **tera** - Template engine (if used)

## 🌍 Internationalization (Optional)

### i18n
- **fluent** - Localization framework (if used)
- **gettext** - GNU gettext implementation (if used)

## 📱 Mobile SDK Generation (Optional)

### Code Generation
- **bindgen** - Generate Rust bindings (if used for mobile)

## 📊 Data Processing

### Data Analysis
- **polars** - DataFrame library (if used)
- **arrow** - Apache Arrow implementation (if used)

## 🗺️ Geospatial (Optional)

### GIS
- **geo** - Geospatial primitives (if used)
- **proj** - Coordinate transformation (if used)

## 📧 Email (Optional)

### Email Sending
- **lettre** - Email sending library (if used)

## 📞 HTTP Client

### External API Calls
- **reqwest** - HTTP client (if used for external calls)

## 📦 Compression

### Data Compression
- **flate2** - DEFLATE compression (if used)
- **brotli** - Brotli compression (if used)

## 🔐 Cryptography

### Crypto Libraries
- **ring** - Safe, fast crypto using BoringSSL (if used)
- **rust-crypto** - Various cryptographic algorithms (if used)

## 📊 Charting & Visualization (Optional)

### Data Visualization
- **plotters** - Data visualization library (if used)
- **vega** - Vega visualization grammar implementation (if used)

## 🎨 UI Components (Optional)

### Component Libraries
- **dioxus** - Fullstack GUI library (if used)
- **egui** - Immediate mode GUI library (if used)

## 📱 Mobile Development (Optional)

### Mobile Frameworks
- **tauri** - Build smaller, faster, and more secure desktop applications (if used)
- **flutter_rust_bridge** - Bridge between Flutter and Rust (if used)

## 📚 Next Steps

To learn more about specific crates:

1. Check the [Cargo.toml](https://github.com/your-org/core-web/blob/main/Cargo.toml) files in the repository
2. Review the [Dependencies](https://crates.io/crates/core-web/dependencies) on crates.io
3. Explore the source code of individual crates
4. Check the [Documentation](https://docs.rs/core-web) for API details