# Kubernetes Deployment

Core Web provides comprehensive Kubernetes support for scalable, production-ready deployments. The platform includes Helm charts, Kubernetes manifests, and best practices for running on Kubernetes clusters.

## ☸️ Architecture

### Microservices Deployment
Core Web services are deployed as separate Kubernetes resources:

- **Deployments**: For stateless services (core-web, jobs-worker, websocket-gateway)
- **StatefulSets**: For stateful services (databases, message queues)
- **Services**: For internal and external service discovery
- **Ingress**: For external HTTP/HTTPS routing
- **ConfigMaps**: For configuration management
- **Secrets**: For sensitive data management
- **PersistentVolumes**: For data persistence

### Namespace Organization
```yaml
# Recommended namespace structure
apiVersion: v1
kind: Namespace
metadata:
  name: coreweb-production
  labels:
    name: coreweb-production
    environment: production
---
apiVersion: v1
kind: Namespace
metadata:
  name: coreweb-staging
  labels:
    name: coreweb-staging
    environment: staging
```

## 📦 Helm Charts

### Installing with Helm
```bash
# Add the Core Web Helm repository
helm repo add coreweb https://coreweb.github.io/helm-charts
helm repo update

# Install Core Web
helm install coreweb coreweb/coreweb \
  --namespace coreweb-production \
  --create-namespace \
  --set replicaCount=3 \
  --set ingress.enabled=true
```

### Custom Values
```yaml
# values.yaml
# Core Web application configuration
replicaCount: 3

image:
  repository: coreweb/core-web
  tag: "latest"
  pullPolicy: IfNotPresent

service:
  type: ClusterIP
  port: 8080

ingress:
  enabled: true
  className: "nginx"
  hosts:
    - host: coreweb.example.com
      paths:
        - path: /
          pathType: Prefix
  tls:
    - secretName: coreweb-tls
      hosts:
        - coreweb.example.com

resources:
  limits:
    cpu: 500m
    memory: 512Mi
  requests:
    cpu: 250m
    memory: 256Mi

autoscaling:
  enabled: true
  minReplicas: 3
  maxReplicas: 10
  targetCPUUtilizationPercentage: 80

database:
  mysql:
    enabled: true
    auth:
      rootPassword: "secretpassword"
      database: "coreweb"
  redis:
    enabled: true
  mongodb:
    enabled: true
  clickhouse:
    enabled: true
```

## 🛠️ Kubernetes Manifests

### Deployment Manifest
```yaml
# deployment.yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: core-web
  labels:
    app: core-web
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
        image: coreweb/core-web:latest
        ports:
        - containerPort: 8080
          name: http
        - containerPort: 8081
          name: metrics
        env:
        - name: SERVER_PORT
          value: "8080"
        - name: DATABASE_URL
          valueFrom:
            secretKeyRef:
              name: coreweb-secrets
              key: database-url
        - name: REDIS_URL
          valueFrom:
            secretKeyRef:
              name: coreweb-secrets
              key: redis-url
        resources:
          requests:
            memory: "256Mi"
            cpu: "250m"
          limits:
            memory: "512Mi"
            cpu: "500m"
        livenessProbe:
          httpGet:
            path: /healthz
            port: 8080
          initialDelaySeconds: 30
          periodSeconds: 10
        readinessProbe:
          httpGet:
            path: /readyz
            port: 8080
          initialDelaySeconds: 5
          periodSeconds: 5
        securityContext:
          runAsNonRoot: true
          runAsUser: 1000
          runAsGroup: 1000
          readOnlyRootFilesystem: true
```

### Service Manifest
```yaml
# service.yaml
apiVersion: v1
kind: Service
metadata:
  name: core-web
  labels:
    app: core-web
spec:
  selector:
    app: core-web
  ports:
  - name: http
    port: 8080
    targetPort: 8080
  - name: metrics
    port: 8081
    targetPort: 8081
  type: ClusterIP
```

### Ingress Manifest
```yaml
# ingress.yaml
apiVersion: networking.k8s.io/v1
kind: Ingress
metadata:
  name: core-web
  annotations:
    nginx.ingress.kubernetes.io/rewrite-target: /
    cert-manager.io/cluster-issuer: "letsencrypt-prod"
spec:
  ingressClassName: nginx
  rules:
  - host: coreweb.example.com
    http:
      paths:
      - path: /
        pathType: Prefix
        backend:
          service:
            name: core-web
            port:
              number: 8080
  tls:
  - hosts:
    - coreweb.example.com
    secretName: coreweb-tls
```

## 🔧 Configuration Management

### ConfigMaps
```yaml
# configmap.yaml
apiVersion: v1
kind: ConfigMap
metadata:
  name: coreweb-config
data:
  SERVER_HOST: "0.0.0.0"
  SERVER_PORT: "8080"
  LOG_LEVEL: "info"
  METRICS_ENABLED: "true"
  SECURITY_CORS_ENABLED: "true"
  SECURITY_RATE_LIMIT: "100"
```

### Secrets
```yaml
# secret.yaml
apiVersion: v1
kind: Secret
metadata:
  name: coreweb-secrets
type: Opaque
data:
  # Base64 encoded values
  jwt-secret: c3VwZXIgc2VjcmV0IGtleQ==
  database-url: bXlzcWw6Ly91c2VyOnBhc3N3b3JkQG15c3FsOjMzMDYvY29yZXdlYg==
  redis-url: cmVkaXM6Ly9yZWRpczo2Mzc5
```

## ⚡ Autoscaling

### Horizontal Pod Autoscaler
```yaml
# hpa.yaml
apiVersion: autoscaling/v2
kind: HorizontalPodAutoscaler
metadata:
  name: core-web
spec:
  scaleTargetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: core-web
  minReplicas: 3
  maxReplicas: 10
  metrics:
  - type: Resource
    resource:
      name: cpu
      target:
        type: Utilization
        averageUtilization: 70
  - type: Resource
    resource:
      name: memory
      target:
        type: Utilization
        averageUtilization: 80
  behavior:
    scaleDown:
      stabilizationWindowSeconds: 300
      policies:
      - type: Percent
        value: 10
        periodSeconds: 60
    scaleUp:
      stabilizationWindowSeconds: 0
      policies:
      - type: Percent
        value: 100
        periodSeconds: 15
```

### Vertical Pod Autoscaler
```yaml
# vpa.yaml
apiVersion: autoscaling.k8s.io/v1
kind: VerticalPodAutoscaler
metadata:
  name: core-web
spec:
  targetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: core-web
  updatePolicy:
    updateMode: "Auto"
  resourcePolicy:
    containerPolicies:
    - containerName: core-web
      maxAllowed:
        cpu: 1
        memory: 1Gi
      minAllowed:
        cpu: 100m
        memory: 128Mi
```

## 🔒 Security Features

### Pod Security Standards
```yaml
# security.yaml
apiVersion: v1
kind: Pod
spec:
  securityContext:
    runAsNonRoot: true
    runAsUser: 1000
    runAsGroup: 1000
    fsGroup: 2000
  containers:
  - name: core-web
    securityContext:
      readOnlyRootFilesystem: true
      allowPrivilegeEscalation: false
      capabilities:
        drop:
        - ALL
```

### Network Policies
```yaml
# networkpolicy.yaml
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: core-web
spec:
  podSelector:
    matchLabels:
      app: core-web
  policyTypes:
  - Ingress
  - Egress
  ingress:
  - from:
    - namespaceSelector:
        matchLabels:
          name: ingress-nginx
    ports:
    - protocol: TCP
      port: 8080
  egress:
  - to:
    - podSelector:
        matchLabels:
          app: mysql
    ports:
    - protocol: TCP
      port: 3306
```

### RBAC
```yaml
# rbac.yaml
apiVersion: rbac.authorization.k8s.io/v1
kind: Role
metadata:
  namespace: coreweb-production
  name: coreweb-role
rules:
- apiGroups: [""]
  resources: ["pods", "services", "configmaps", "secrets"]
  verbs: ["get", "list", "watch", "create", "update", "patch", "delete"]

---
apiVersion: rbac.authorization.k8s.io/v1
kind: RoleBinding
metadata:
  name: coreweb-rolebinding
  namespace: coreweb-production
subjects:
- kind: ServiceAccount
  name: coreweb-serviceaccount
  namespace: coreweb-production
roleRef:
  kind: Role
  name: coreweb-role
  apiGroup: rbac.authorization.k8s.io
```

## 📊 Monitoring & Observability

### Service Monitors (Prometheus)
```yaml
# servicemonitor.yaml
apiVersion: monitoring.coreos.com/v1
kind: ServiceMonitor
metadata:
  name: core-web
  labels:
    app: core-web
spec:
  selector:
    matchLabels:
      app: core-web
  endpoints:
  - port: metrics
    interval: 30s
    path: /metrics
```

### Pod Monitors (OpenTelemetry)
```yaml
# podmonitor.yaml
apiVersion: monitoring.coreos.com/v1
kind: PodMonitor
metadata:
  name: core-web
spec:
  selector:
    matchLabels:
      app: core-web
  podMetricsEndpoints:
  - port: metrics
    path: /metrics
```

## 🛠️ Deployment Workflow

### Deployment Commands
```bash
# Apply manifests
kubectl apply -f deployment.yaml
kubectl apply -f service.yaml
kubectl apply -f ingress.yaml

# Check deployment status
kubectl rollout status deployment/core-web

# View pod logs
kubectl logs -f deployment/core-web

# Scale deployment
kubectl scale deployment core-web --replicas=5

# Update deployment
kubectl set image deployment/core-web core-web=coreweb/core-web:v1.2.3
```

### Rolling Updates
```yaml
spec:
  strategy:
    type: RollingUpdate
    rollingUpdate:
      maxUnavailable: 1
      maxSurge: 1
```

### Blue-Green Deployment
```bash
# Deploy new version
kubectl apply -f core-web-green.yaml

# Test new version
kubectl port-forward service/core-web-green 8080:8080

# Switch traffic
kubectl patch service core-web -p '{"spec":{"selector":{"version":"green"}}}'

# Clean up old version
kubectl delete -f core-web-blue.yaml
```

## 🚀 Advanced Features

### Init Containers
```yaml
spec:
  initContainers:
  - name: migrate-database
    image: coreweb/core-web:latest
    command: ["core-cli", "db", "migrate"]
    envFrom:
    - secretRef:
        name: coreweb-secrets
```

### Sidecar Containers
```yaml
spec:
  containers:
  - name: core-web
    # ... main container
  - name: fluent-bit
    image: fluent/fluent-bit:latest
    volumeMounts:
    - name: varlog
      mountPath: /var/log
```

### Cron Jobs
```yaml
# cronjob.yaml
apiVersion: batch/v1
kind: CronJob
metadata:
  name: coreweb-daily-report
spec:
  schedule: "0 9 * * *"
  jobTemplate:
    spec:
      template:
        spec:
          containers:
          - name: report-generator
            image: coreweb/core-web:latest
            command: ["core-cli", "reports", "generate", "daily"]
          restartPolicy: OnFailure
```

## 📚 Related Documentation

- [Deployment Guide](Deployment.md) - General deployment strategies
- [Docker Guide](Docker.md) - Containerization with Docker
- [Monitoring Guide](Monitoring.md) - Observability setup
- [Security Guide](Security.md) - Security best practices

## 🆘 Troubleshooting

Common Kubernetes issues and solutions:

1. **Pods stuck in Pending state**
   - Check resource quotas
   - Verify node availability
   - Review PersistentVolumeClaims

2. **Service connectivity issues**
   - Check service selectors
   - Verify network policies
   - Review DNS resolution

3. **Performance problems**
   - Monitor resource usage with metrics
   - Check HorizontalPodAutoscaler configuration
   - Review container resource limits

For more troubleshooting information, see the [Troubleshooting Guide](Troubleshooting.md).