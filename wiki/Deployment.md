# Deployment

This document provides comprehensive guidance on deploying Core Web to various environments, including development, staging, and production.

## 🎯 Deployment Options

Core Web supports multiple deployment options to suit different requirements:

1. **Containerized Deployment** - Docker containers with orchestration
2. **Binary Deployment** - Pre-compiled binaries
3. **Cloud Deployment** - Managed cloud services
4. **Kubernetes Deployment** - Container orchestration with K8s
5. **Serverless Deployment** - Function-as-a-Service platforms

## 📦 Containerized Deployment

### Docker Images

Core Web provides multi-stage Docker builds for optimized images:

```dockerfile
# Build stage
FROM rust:1.70 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

# Runtime stage
FROM gcr.io/distroless/cc-debian12
COPY --from=builder /app/target/release/core-web /core-web
CMD ["/core-web"]
```

### Building Docker Images

Build the Docker image:

```bash
docker build -t core-web:latest .
```

Build with specific features:

```bash
docker build --build-arg FEATURES="http3,otel" -t core-web:latest .
```

### Running with Docker

Run the main web server:

```bash
docker run -p 8080:8080 core-web:latest
```

Run with environment variables:

```bash
docker run -p 8080:8080 \
  -e DATABASE_URL=mysql://user:pass@host:3306/db \
  -e JWT_SECRET=my_secret \
  core-web:latest
```

### Docker Compose

Use Docker Compose for multi-service deployments:

```yaml
version: "3.8"
services:
  core-web:
    image: core-web:latest
    ports:
      - "8080:8080"
    environment:
      - DATABASE_URL=mysql://mysql:3306/appdb
      - REDIS_URL=redis://redis:6379
    depends_on:
      - mysql
      - redis

  mysql:
    image: mysql:8
    environment:
      MYSQL_ROOT_PASSWORD: pass
      MYSQL_DATABASE: appdb
      MYSQL_USER: user
      MYSQL_PASSWORD: pass

  redis:
    image: redis:7
```

Run with Docker Compose:

```bash
docker-compose up -d
```

## ☁️ Cloud Deployment

### AWS Deployment

Deploy to AWS using ECS or EKS:

#### ECS Task Definition
```json
{
  "family": "core-web",
  "containerDefinitions": [
    {
      "name": "core-web",
      "image": "core-web:latest",
      "portMappings": [
        {
          "containerPort": 8080,
          "hostPort": 8080
        }
      ],
      "environment": [
        {
          "name": "DATABASE_URL",
          "value": "mysql://user:pass@rds-endpoint:3306/appdb"
        }
      ]
    }
  ]
}
```

#### CloudFormation Template
```yaml
AWSTemplateFormatVersion: '2010-09-09'
Resources:
  CoreWebService:
    Type: AWS::ECS::Service
    Properties:
      TaskDefinition: !Ref CoreWebTaskDefinition
      Cluster: !Ref ECSCluster
      DesiredCount: 2
```

### Google Cloud Deployment

Deploy to Google Cloud Run:

```bash
gcloud run deploy core-web \
  --image gcr.io/your-project/core-web \
  --platform managed \
  --region us-central1 \
  --allow-unauthenticated
```

### Azure Deployment

Deploy to Azure Container Instances:

```bash
az container create \
  --resource-group core-web-rg \
  --name core-web \
  --image core-web:latest \
  --dns-name-label core-web \
  --ports 8080
```

## ☸️ Kubernetes Deployment

### Helm Charts

Core Web includes Helm charts for easy Kubernetes deployment:

```yaml
# values.yaml
replicaCount: 3

image:
  repository: core-web
  tag: latest
  pullPolicy: IfNotPresent

service:
  type: ClusterIP
  port: 8080

ingress:
  enabled: true
  hosts:
    - host: core-web.example.com
      paths: ["/"]
```

### Kubernetes Manifests

Deploy using the provided Kubernetes manifests:

```bash
kubectl apply -f k8s/base/
```

#### Deployment
```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: core-web
spec:
  replicas: 3
  selector:
    matchLabels:
      app: core-web
  template:
    metadata:
      labels:
        app: core-web
    spec:
      containers:
      - name: core-web
        image: core-web:latest
        ports:
        - containerPort: 8080
        env:
        - name: DATABASE_URL
          valueFrom:
            secretKeyRef:
              name: core-web-secrets
              key: database-url
```

#### Service
```yaml
apiVersion: v1
kind: Service
metadata:
  name: core-web
spec:
  selector:
    app: core-web
  ports:
    - protocol: TCP
      port: 80
      targetPort: 8080
```

#### Ingress
```yaml
apiVersion: networking.k8s.io/v1
kind: Ingress
metadata:
  name: core-web
spec:
  rules:
  - host: core-web.example.com
    http:
      paths:
      - path: /
        pathType: Prefix
        backend:
          service:
            name: core-web
            port:
              number: 80
```

### Scaling

Scale the deployment:

```bash
kubectl scale deployment core-web --replicas=5
```

### Rolling Updates

Perform rolling updates:

```bash
kubectl set image deployment/core-web core-web=core-web:v2.0.0
```

## 🖥️ Binary Deployment

### Building Binaries

Build optimized binaries for production:

```bash
cargo build --release
```

Build for specific targets:

```bash
# Linux
cargo build --release --target x86_64-unknown-linux-gnu

# Windows
cargo build --release --target x86_64-pc-windows-msvc

# macOS
cargo build --release --target x86_64-apple-darwin
```

### Cross-Compilation

Install cross-compilation tools:

```bash
cargo install cross
```

Cross-compile for different platforms:

```bash
cross build --release --target aarch64-unknown-linux-gnu
```

### Deployment Script

Create a deployment script:

```bash
#!/bin/bash
# deploy.sh

# Build the binary
cargo build --release

# Copy to deployment directory
cp target/release/core-web /opt/core-web/bin/

# Restart the service
systemctl restart core-web
```

## ⚙️ Configuration Management

### Environment Variables

Configure the application using environment variables:

```bash
# Database configuration
DATABASE_URL=mysql://user:pass@localhost:3306/appdb
REDIS_URL=redis://localhost:6379

# Security configuration
JWT_SECRET=your-jwt-secret-here
SERVER_PORT=8080

# Feature flags
FEATURE_HTTP3=true
FEATURE_OTEL=true
```

### Configuration Files

Use TOML configuration files:

```toml
# production.toml
[server]
bind = "0.0.0.0:8080"
protocols = ["http1", "http2", "http3"]

[database]
mysql = { url = "mysql://user:pass@mysql:3306/appdb" }
redis = { url = "redis://redis:6379" }

[observability]
enabled = true
endpoint = "http://otel-collector:4317"
```

### Secret Management

#### Kubernetes Secrets
```bash
kubectl create secret generic core-web-secrets \
  --from-literal=database-url=mysql://user:pass@mysql:3306/appdb \
  --from-literal=jwt-secret=your-secret-here
```

#### HashiCorp Vault
```bash
vault kv put secret/core-web \
  database_url=mysql://user:pass@mysql:3306/appdb \
  jwt_secret=your-secret-here
```

## 📊 Monitoring and Observability

### Health Checks

Configure health checks for your deployment platform:

#### Kubernetes Liveness Probe
```yaml
livenessProbe:
  httpGet:
    path: /healthz
    port: 8080
  initialDelaySeconds: 30
  periodSeconds: 10
```

#### Kubernetes Readiness Probe
```yaml
readinessProbe:
  httpGet:
    path: /readyz
    port: 8080
  initialDelaySeconds: 5
  periodSeconds: 5
```

### Metrics

Expose metrics for monitoring:

```bash
# Prometheus scrape configuration
- targets: ['core-web:8081']
  labels:
    job: 'core-web'
```

### Logging

Configure structured logging:

```bash
# Set log level
RUST_LOG=info cargo run

# JSON logging for production
RUST_LOG_FORMAT=json cargo run
```

## 🔒 Security Considerations

### TLS Configuration

Configure TLS for production:

```bash
# Environment variables
TLS_CERT_PATH=/etc/ssl/certs/cert.pem
TLS_KEY_PATH=/etc/ssl/private/key.pem
```

### Network Policies

Implement network policies in Kubernetes:

```yaml
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: core-web-policy
spec:
  podSelector:
    matchLabels:
      app: core-web
  ingress:
  - from:
    - podSelector:
        matchLabels:
          app: ingress-controller
    ports:
    - protocol: TCP
      port: 8080
```

### Resource Limits

Set resource limits in Kubernetes:

```yaml
resources:
  limits:
    cpu: "1"
    memory: "512Mi"
  requests:
    cpu: "500m"
    memory: "256Mi"
```

## 🚀 CI/CD Integration

### GitHub Actions

Example CI/CD pipeline:

```yaml
name: Deploy
on:
  push:
    branches: [main]

jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v3
    
    - name: Build Docker image
      run: docker build -t core-web:${{ github.sha }} .
      
    - name: Push to registry
      run: |
        docker tag core-web:${{ github.sha }} registry.example.com/core-web:${{ github.sha }}
        docker push registry.example.com/core-web:${{ github.sha }}
        
    - name: Deploy to Kubernetes
      run: |
        kubectl set image deployment/core-web core-web=registry.example.com/core-web:${{ github.sha }}
```

### GitLab CI

Example GitLab CI pipeline:

```yaml
stages:
  - build
  - deploy

build:
  stage: build
  script:
    - docker build -t core-web:$CI_COMMIT_SHA .
    - docker push registry.example.com/core-web:$CI_COMMIT_SHA

deploy:
  stage: deploy
  script:
    - kubectl set image deployment/core-web core-web=registry.example.com/core-web:$CI_COMMIT_SHA
```

## 📈 Performance Optimization

### Resource Allocation

Optimize resource allocation based on workload:

```yaml
# For high-traffic applications
resources:
  limits:
    cpu: "2"
    memory: "1Gi"
  requests:
    cpu: "1"
    memory: "512Mi"

# For low-traffic applications
resources:
  limits:
    cpu: "500m"
    memory: "256Mi"
  requests:
    cpu: "250m"
    memory: "128Mi"
```

### Horizontal Pod Autoscaler

Configure autoscaling in Kubernetes:

```yaml
apiVersion: autoscaling/v2
kind: HorizontalPodAutoscaler
metadata:
  name: core-web-hpa
spec:
  scaleTargetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: core-web
  minReplicas: 2
  maxReplicas: 10
  metrics:
  - type: Resource
    resource:
      name: cpu
      target:
        type: Utilization
        averageUtilization: 70
```

## 🆘 Troubleshooting

### Common Deployment Issues

#### Database Connection Failures
- Verify database credentials and connectivity
- Check firewall rules and network policies
- Ensure database is initialized and migrated

#### Port Conflicts
- Check for other services using the same ports
- Modify port mappings in deployment configuration
- Use service discovery mechanisms

#### Configuration Errors
- Validate environment variables and configuration files
- Check for missing required configuration values
- Verify secret mounting and access

### Debugging Deployments

#### Kubernetes Debugging
```bash
# Check pod status
kubectl get pods

# View pod logs
kubectl logs core-web-xyz

# Describe pod for detailed information
kubectl describe pod core-web-xyz

# Exec into pod for debugging
kubectl exec -it core-web-xyz -- /bin/sh
```

#### Docker Debugging
```bash
# View container logs
docker logs core-web-container

# Exec into container
docker exec -it core-web-container /bin/sh
```

## 📊 Monitoring and Alerts

### Health Monitoring

Monitor application health:

```bash
# Check health endpoint
curl -f http://core-web:8080/healthz

# Check readiness
curl -f http://core-web:8080/readyz
```

### Performance Monitoring

Monitor key performance metrics:

- Request latency
- Error rates
- Throughput
- Resource utilization

### Alerting

Set up alerts for critical issues:

- High error rates
- Slow response times
- Service unavailability
- Resource exhaustion

## 📚 Next Steps

To learn more about deployment:

1. Review the [Configuration](Configuration.md) documentation
2. Check the [Security](Security.md) guidelines
3. Explore the [Monitoring](Monitoring.md) setup
4. Learn about [Kubernetes](Kubernetes.md) deployment
5. Review the [Troubleshooting](Troubleshooting.md) guide