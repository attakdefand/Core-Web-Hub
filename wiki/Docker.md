# Docker Integration

Core Web provides comprehensive Docker support for containerized deployment, development, and testing. The platform includes multi-stage Dockerfiles, Docker Compose configurations, and optimized container images.

## 🐳 Container Architecture

### Multi-Service Architecture
Core Web uses a microservices architecture with separate containers for each service:

- **core-web**: Main web server (port 8080)
- **jobs-worker**: Background job processor
- **websocket-gateway**: Real-time communication gateway
- **cli-tool**: Command-line interface
- **databases**: MySQL, Redis, MongoDB, ClickHouse
- **observability**: OpenTelemetry collector, Jaeger, Prometheus

### Multi-Stage Builds
Dockerfiles use multi-stage builds for optimal image size and security:

```dockerfile
# Build stage
FROM rust:1.70 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

# Runtime stage
FROM debian:bullseye-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/core-web /usr/local/bin/core-web
USER 1000:1000
EXPOSE 8080
CMD ["core-web"]
```

## 📦 Docker Images

### Official Images
Pre-built images are available on Docker Hub:

```bash
# Pull the latest web server image
docker pull coreweb/core-web:latest

# Pull a specific version
docker pull coreweb/core-web:1.2.3
```

### Image Tags
- **latest**: Latest stable release
- **nightly**: Latest development build
- **X.Y.Z**: Specific version tags
- **alpine**: Smaller Alpine-based images

## 🛠️ Docker Compose

### Development Environment
```yaml
# docker-compose.yml
version: '3.8'

services:
  core-web:
    build: .
    ports:
      - "8080:8080"
      - "8081:8081"  # metrics
    environment:
      - DATABASE_URL=mysql://root:password@mysql:3306/coreweb
      - REDIS_URL=redis://redis:6379
    depends_on:
      - mysql
      - redis
      - mongodb
      - clickhouse
    volumes:
      - ./logs:/app/logs

  jobs-worker:
    build: .
    command: ["jobs-worker"]
    environment:
      - DATABASE_URL=mysql://root:password@mysql:3306/coreweb
      - REDIS_URL=redis://redis:6379
    depends_on:
      - mysql
      - redis

  websocket-gateway:
    build: .
    command: ["websocket-gateway"]
    ports:
      - "8082:8082"
    environment:
      - REDIS_URL=redis://redis:6379

  mysql:
    image: mysql:8.0
    environment:
      - MYSQL_ROOT_PASSWORD=password
      - MYSQL_DATABASE=coreweb
    volumes:
      - mysql_data:/var/lib/mysql
    ports:
      - "3306:3306"

  redis:
    image: redis:7-alpine
    ports:
      - "6379:6379"
    volumes:
      - redis_data:/data

  mongodb:
    image: mongo:6
    ports:
      - "27017:27017"
    volumes:
      - mongodb_data:/data/db

  clickhouse:
    image: clickhouse/clickhouse-server:23
    ports:
      - "8123:8123"
      - "9000:9000"
    volumes:
      - clickhouse_data:/var/lib/clickhouse

volumes:
  mysql_data:
  redis_data:
  mongodb_data:
  clickhouse_data:
```

### Production Environment
```yaml
# docker-compose.prod.yml
version: '3.8'

services:
  core-web:
    image: coreweb/core-web:latest
    ports:
      - "80:8080"
    environment:
      - ENVIRONMENT=production
      - LOG_LEVEL=info
    restart: unless-stopped
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:8080/healthz"]
      interval: 30s
      timeout: 10s
      retries: 3

  nginx:
    image: nginx:alpine
    ports:
      - "80:80"
      - "443:443"
    volumes:
      - ./nginx.conf:/etc/nginx/nginx.conf
      - ./certs:/etc/nginx/certs
    depends_on:
      - core-web

  # ... other services with production configurations
```

## 🔧 Configuration

### Environment Variables
Containers can be configured through environment variables:

```env
# Server Configuration
SERVER_HOST=0.0.0.0
SERVER_PORT=8080
SERVER_TLS_ENABLED=false

# Database Configuration
DATABASE_URL=mysql://user:pass@mysql:3306/coreweb
REDIS_URL=redis://redis:6379
MONGODB_URL=mongodb://mongodb:27017/coreweb
CLICKHOUSE_URL=http://clickhouse:8123

# Security Configuration
JWT_SECRET=supersecretkey
SECURITY_CORS_ENABLED=true
SECURITY_RATE_LIMIT=100

# Observability Configuration
OTEL_EXPORTER_OTLP_ENDPOINT=http://otel-collector:4317
LOG_LEVEL=info
METRICS_ENABLED=true
```

### Volume Mounts
Important volumes for persistence:

```yaml
volumes:
  # Application logs
  - ./logs:/app/logs
  
  # Database data
  - mysql_data:/var/lib/mysql
  - redis_data:/data
  - mongodb_data:/data/db
  - clickhouse_data:/var/lib/clickhouse
  
  # Configuration files
  - ./config:/app/config
  
  # SSL certificates
  - ./certs:/app/certs
```

## ⚡ Performance Optimization

### Resource Constraints
```yaml
services:
  core-web:
    # CPU and memory limits
    deploy:
      resources:
        limits:
          cpus: '0.5'
          memory: 512M
        reservations:
          cpus: '0.25'
          memory: 256M
    
    # Health checks for faster failure detection
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:8080/healthz"]
      interval: 30s
      timeout: 10s
      retries: 3
      start_period: 40s
```

### Network Optimization
```yaml
# Custom network for better performance
networks:
  coreweb-network:
    driver: bridge
    ipam:
      config:
        - subnet: 172.20.0.0/16

services:
  core-web:
    networks:
      - coreweb-network
```

### Image Optimization
```dockerfile
# Use distroless images for minimal attack surface
FROM gcr.io/distroless/cc-debian11
COPY core-web /core-web
USER nonroot:nonroot
ENTRYPOINT ["/core-web"]
```

## 🔒 Security Features

### User Permissions
```dockerfile
# Run as non-root user
RUN addgroup -g 1001 -S coreweb &&\
    adduser -u 1001 -S coreweb -G coreweb
USER coreweb:coreweb
```

### Security Scanning
```bash
# Scan images for vulnerabilities
docker scan coreweb/core-web:latest

# Use Dockle for best practices checking
dockle coreweb/core-web:latest
```

### Content Trust
```bash
# Enable Docker Content Trust
export DOCKER_CONTENT_TRUST=1
docker pull coreweb/core-web:latest
```

## 📊 Monitoring & Observability

### Container Metrics
```yaml
services:
  core-web:
    # Enable metrics collection
    labels:
      - "prometheus.io/scrape=true"
      - "prometheus.io/port=8081"
```

### Logging
```yaml
services:
  core-web:
    logging:
      driver: "json-file"
      options:
        max-size: "10m"
        max-file: "3"
```

### Health Checks
```dockerfile
# Built-in health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
  CMD curl -f http://localhost:8080/healthz || exit 1
```

## 🛠️ Development Workflow

### Building Images
```bash
# Build development image
docker build -t coreweb/core-web:dev .

# Build with specific target
docker build --target builder -t coreweb/core-web:builder .

# Build with build arguments
docker build --build-arg RUST_VERSION=1.70 -t coreweb/core-web:custom .
```

### Running Containers
```bash
# Run with environment variables
docker run -p 8080:8080 \
  -e DATABASE_URL=mysql://localhost:3306/coreweb \
  -e REDIS_URL=redis://localhost:6379 \
  coreweb/core-web:latest

# Run with volume mounts
docker run -p 8080:8080 \
  -v $(pwd)/logs:/app/logs \
  -v $(pwd)/config:/app/config \
  coreweb/core-web:latest
```

### Development with Volume Mounts
```yaml
services:
  core-web:
    build: .
    volumes:
      # Mount source code for development
      - .:/app
      # Mount logs directory
      - ./logs:/app/logs
    # Enable hot reloading
    command: ["cargo", "watch", "-x", "run"]
```

## 🚀 Deployment Strategies

### Blue-Green Deployment
```yaml
version: '3.8'

services:
  core-web-blue:
    # ... blue deployment configuration
    
  core-web-green:
    # ... green deployment configuration
    
  load-balancer:
    # Switch traffic between blue and green
```

### Rolling Updates
```yaml
services:
  core-web:
    deploy:
      replicas: 3
      update_config:
        parallelism: 1
        delay: 10s
        failure_action: rollback
      rollback_config:
        parallelism: 1
        delay: 10s
```

## 📚 Related Documentation

- [Deployment Guide](Deployment.md) - Deployment strategies
- [Configuration Guide](Configuration.md) - Configuration options
- [Monitoring Guide](Monitoring.md) - Observability setup
- [Security Guide](Security.md) - Security best practices

## 🆘 Troubleshooting

Common Docker issues and solutions:

1. **Container fails to start**
   - Check container logs: `docker logs <container>`
   - Verify environment variables
   - Check port conflicts

2. **Database connection issues**
   - Verify service dependencies
   - Check network connectivity between containers
   - Review database connection strings

3. **Performance problems**
   - Monitor container resource usage
   - Check Docker daemon performance
   - Review container resource limits

For more troubleshooting information, see the [Troubleshooting Guide](Troubleshooting.md).