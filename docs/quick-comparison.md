# Core Web Quick Comparison

A quick side-by-side comparison of Core Web with other popular Rust web frameworks.

## Feature Comparison Matrix

| Feature | Core Web | Axum | Rocket | Actix Web |
|---------|----------|------|--------|-----------|
| **Foundation** | Axum-based | Axum | Rocket | Actix |
| **Multi-Protocol** | ✅ REST, GraphQL, gRPC, WebSocket | ❌ HTTP only | ❌ HTTP only | ❌ HTTP only |
| **Authentication** | ✅ JWT, OIDC, API Keys | ❌ Manual | ❌ Manual | ❌ Manual |
| **Authorization** | ✅ RBAC/ABAC | ❌ Manual | ❌ Manual | ❌ Manual |
| **Caching** | ✅ Moka + Redis | ❌ Manual | ❌ Manual | ❌ Manual |
| **Multi-Database** | ✅ MySQL, Redis, MongoDB, ClickHouse | ❌ Manual | ❌ Manual | ❌ Manual |
| **Observability** | ✅ OpenTelemetry (Tracing, Metrics, Logs) | ❌ Manual | ❌ Manual | ❌ Manual |
| **Resilience Patterns** | ✅ Retry, Circuit Breaker, Bulkhead | ❌ Manual | ❌ Manual | ❌ Manual |
| **Rate Limiting** | ✅ Token Bucket | ❌ Manual | ❌ Manual | ❌ Manual |
| **Security Headers** | ✅ HSTS, CSP, CORS/CSRF | ❌ Manual | ❌ Manual | ❌ Manual |
| **Health Checks** | ✅ Kubernetes-ready | ❌ Manual | ❌ Manual | ❌ Manual |
| **Testing Utilities** | ✅ Comprehensive | ✅ Good | ✅ Good | ✅ Good |
| **Async/Await** | ✅ Full support | ✅ Full support | ✅ Full support | ✅ Full support |
| **Production Ready** | ✅ Enterprise-grade | ⚠️ Requires setup | ⚠️ Requires setup | ⚠️ Requires setup |

## Key Differentiators

### What Makes Core Web Unique?

1. **Complete Platform**: Not just a framework, but a full web platform
2. **Multi-Protocol Support**: One codebase for REST, GraphQL, gRPC, and WebSocket
3. **Enterprise Security**: Built-in authentication, authorization, and compliance
4. **Observability First**: Comprehensive monitoring and tracing out of the box
5. **Multi-Database Integration**: Seamless support for multiple database systems
6. **Resilience Patterns**: Production-tested patterns for fault tolerance
7. **Kubernetes Ready**: Built for containerized, cloud-native deployments

## When to Choose Each

### Choose Core Web for:
- ✅ Enterprise applications
- ✅ Multi-protocol requirements
- ✅ Security and compliance needs
- ✅ Rapid development with pre-built components
- ✅ Observability and monitoring requirements
- ✅ Multi-database applications

### Choose Axum for:
- ✅ Maximum flexibility
- ✅ Lightweight applications
- ✅ Custom architecture requirements
- ✅ Learning Rust web development fundamentals

### Choose Rocket for:
- ✅ Developer experience focus
- ✅ Rapid prototyping
- ✅ Convention over configuration
- ✅ Expressive, readable code

### Choose Actix Web for:
- ✅ Maximum performance
- ✅ Actor model applications
- ✅ Mature ecosystem requirements
- ✅ Heavy WebSocket usage

## Getting Started Time

| Framework | Time to Production API |
|-----------|------------------------|
| **Core Web** | Minutes (pre-built components) |
| **Axum** | Hours/Days (manual setup) |
| **Rocket** | Hours (convention-based) |
| **Actix Web** | Hours/Days (manual setup) |

## Learning Curve

| Framework | Complexity |
|-----------|------------|
| **Core Web** | Moderate (comprehensive but well-documented) |
| **Axum** | Low-Moderate (minimal but requires additional setup) |
| **Rocket** | Low (convention-based, intuitive) |
| **Actix Web** | Moderate-High (actor model concepts) |

## Performance

All frameworks offer excellent performance for most use cases. Specific requirements should be benchmarked for your particular use case.

| Framework | Performance | Notes |
|-----------|-------------|-------|
| **Core Web** | Excellent | Slight overhead from enterprise features |
| **Axum** | Excellent | Minimal overhead |
| **Rocket** | Excellent | Compile-time overhead from macros |
| **Actix Web** | Excellent | Optimized for high throughput |

## Ecosystem Maturity

| Framework | Maturity | Community Size |
|-----------|----------|----------------|
| **Core Web** | Growing | Emerging |
| **Axum** | Mature | Large |
| **Rocket** | Mature | Large |
| **Actix Web** | Mature | Very Large |

## Summary

**Core Web** stands out by providing a complete, production-ready platform that includes what other frameworks require you to build yourself. While other frameworks excel in specific areas, Core Web offers a balanced approach for teams that want to focus on business logic rather than infrastructure concerns.

Choose Core Web when you want to:
- Reduce time-to-market
- Ensure enterprise-grade security
- Get comprehensive observability
- Support multiple protocols
- Integrate with multiple databases
- Deploy to Kubernetes